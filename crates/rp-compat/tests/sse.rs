//! The incremental SSE decoder, driven the way a network reader drives it.

use rp_compat::{DiscardedTail, SseDecoder, SseEvent};

fn event(event: &str, data: &str, last_event_id: &str) -> SseEvent {
    SseEvent {
        event: event.to_string(),
        data: data.to_string(),
        last_event_id: last_event_id.to_string(),
    }
}

fn message(data: &str) -> SseEvent {
    event("message", data, "")
}

/// Decodes one whole stream and ends it.
fn decode(input: &[u8]) -> Vec<SseEvent> {
    decode_chunks(&[input])
}

/// Decodes a stream delivered in the given chunks, then ends it.
fn decode_chunks(chunks: &[&[u8]]) -> Vec<SseEvent> {
    let mut decoder = SseDecoder::new();
    let mut events = Vec::new();
    for chunk in chunks {
        events.extend(decoder.push(chunk));
    }
    decoder.finish();
    events
}

/// Cuts `input` into chunks of 1 to 7 bytes, chosen by a fixed sequence so
/// the split is the same on every run.
fn split(input: &[u8], seed: u64) -> Vec<Vec<u8>> {
    let mut state = seed.wrapping_mul(6_364_136_223_846_793_005).wrapping_add(1);
    let mut chunks = Vec::new();
    let mut rest = input;
    while !rest.is_empty() {
        state = state
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1_442_695_040_888_963_407);
        let len = ((state >> 33) as usize % 7 + 1).min(rest.len());
        chunks.push(rest[..len].to_vec());
        rest = &rest[len..];
    }
    chunks
}

fn decode_split(input: &[u8], seed: u64) -> Vec<SseEvent> {
    let chunks = split(input, seed);
    let borrowed: Vec<&[u8]> = chunks.iter().map(Vec::as_slice).collect();
    decode_chunks(&borrowed)
}

/// A stream with every feature: a byte order mark, a comment, named events,
/// an id, a retry, multi-line data, CRLF and LF lines, a block with no data,
/// an empty data field, and a tail that is never dispatched.
const FIXTURE: &[u8] = b"\xEF\xBB\xBF: keepalive\r\nevent: delta\r\nid: 42\r\nretry: 250\r\n\
data: {\"a\":1}\r\ndata: {\"b\":2}\r\n\r\n\
data: plain\n\n\
: comment\n\n\
event: done\ndata:\n\n\
data: tail\n";

#[test]
fn one_data_line_is_one_message() {
    assert_eq!(decode(b"data: hello\n\n"), vec![message("hello")]);
}

#[test]
fn data_lines_are_joined_with_newlines_and_the_last_one_is_dropped() {
    assert_eq!(
        decode(b"data: a\ndata: b\ndata: c\n\n"),
        vec![message("a\nb\nc")]
    );
    // An empty trailing data line leaves one newline in the data.
    assert_eq!(decode(b"data: a\ndata:\n\n"), vec![message("a\n")]);
    // An empty leading data line leaves one too.
    assert_eq!(decode(b"data:\ndata: a\n\n"), vec![message("\na")]);
    // The data itself may end with a newline; only the joiner's is dropped.
    assert_eq!(
        decode(b"data: a\n\ndata: \n\n"),
        vec![message("a"), message("")]
    );
}

#[test]
fn only_one_space_after_the_colon_is_removed() {
    assert_eq!(decode(b"data:hello\n\n"), vec![message("hello")]);
    assert_eq!(decode(b"data:  hello\n\n"), vec![message(" hello")]);
    assert_eq!(decode(b"data: hello \n\n"), vec![message("hello ")]);
    // A field with no colon at all has an empty value.
    assert_eq!(decode(b"data\n\n"), vec![message("")]);
}

#[test]
fn a_block_without_data_is_not_dispatched() {
    assert!(decode(b"\n\n").is_empty());
    assert!(decode(b"event: ping\n\n").is_empty());
    assert!(decode(b": comment\n\n").is_empty());
    assert!(decode(b"id: 7\nretry: 100\n\n").is_empty());
    // The block's event name does not leak into the next block.
    assert_eq!(
        decode(b"event: ping\n\ndata: real\n\n"),
        vec![message("real")]
    );
}

#[test]
fn an_empty_data_field_dispatches_an_event_with_empty_data() {
    assert_eq!(decode(b"data:\n\n"), vec![message("")]);
    assert_eq!(decode(b"data: \n\n"), vec![message("")]);
}

#[test]
fn the_event_name_defaults_to_message_and_resets_after_a_dispatch() {
    assert_eq!(
        decode(b"event: delta\ndata: a\n\ndata: b\n\n"),
        vec![event("delta", "a", ""), message("b")]
    );
    // The last event field of a block wins.
    assert_eq!(
        decode(b"event: one\nevent: two\ndata: a\n\n"),
        vec![event("two", "a", "")]
    );
    // An empty event field names the default.
    assert_eq!(decode(b"event:\ndata: a\n\n"), vec![message("a")]);
}

#[test]
fn comments_are_ignored_wherever_they_stand() {
    assert_eq!(
        decode(b": keepalive\ndata: a\n: inside\ndata: b\n\n: after\n"),
        vec![message("a\nb")]
    );
    // A comment that looks like a field changes nothing.
    assert!(decode(b":data: a\n\n").is_empty());
    assert!(decode(b"::\n\n").is_empty());
}

#[test]
fn unknown_fields_are_ignored() {
    assert_eq!(
        decode(b"foo: bar\ndata: a\nDATA: ignored\ndata: b\n\n"),
        vec![message("a\nb")]
    );
}

#[test]
fn lines_end_at_lf_cr_and_crlf() {
    assert_eq!(decode(b"data: a\n\n"), vec![message("a")]);
    assert_eq!(decode(b"data: a\r\r"), vec![message("a")]);
    assert_eq!(decode(b"data: a\r\n\r\n"), vec![message("a")]);
    assert_eq!(
        decode(b"event: e\r\ndata: a\r\ndata: b\r\n\r\n"),
        vec![event("e", "a\nb", "")]
    );
    // Mixed terminators in one stream.
    assert_eq!(
        decode(b"data: a\r\ndata: b\ndata: c\r\r"),
        vec![message("a\nb\nc")]
    );
}

#[test]
fn a_crlf_pair_split_across_chunks_ends_one_line() {
    // The CR ends the line; the LF in the next chunk must not end another.
    assert_eq!(
        decode_chunks(&[b"data: a\r", b"\n\r", b"\n"]),
        vec![message("a")]
    );

    let mut decoder = SseDecoder::new();
    assert!(decoder.push(b"data: a\r").is_empty());
    assert!(decoder.push(b"\n").is_empty());
    assert_eq!(decoder.push(b"\r\n"), vec![message("a")]);
    assert!(decoder.finish().is_none());
}

#[test]
fn chunk_boundaries_never_change_the_events() {
    let whole = decode(FIXTURE);
    assert_eq!(
        whole,
        vec![
            event("delta", "{\"a\":1}\n{\"b\":2}", "42"),
            event("message", "plain", "42"),
            event("done", "", "42"),
        ]
    );

    // One byte at a time.
    let bytes: Vec<&[u8]> = FIXTURE.chunks(1).collect();
    assert_eq!(decode_chunks(&bytes), whole);

    // Every other fixed size.
    for size in [2, 3, 5, 8, 13, 64] {
        let chunks: Vec<&[u8]> = FIXTURE.chunks(size).collect();
        assert_eq!(decode_chunks(&chunks), whole, "chunk size {size}");
    }

    // Twenty deterministic uneven splits.
    for seed in 0..20 {
        assert_eq!(decode_split(FIXTURE, seed), whole, "seed {seed}");
    }
}

#[test]
fn a_field_name_or_value_may_be_split_anywhere() {
    assert_eq!(
        decode_chunks(&[b"da", b"ta: he", b"llo", b"\n", b"\n"]),
        vec![message("hello")]
    );
    assert_eq!(
        decode_chunks(&[b"event: del", b"ta\nid: 4", b"2\ndata: x\n\n"]),
        vec![event("delta", "x", "42")]
    );
}

#[test]
fn the_last_event_id_persists_until_another_id_field_replaces_it() {
    let events = decode(b"data: a\n\nid: 7\ndata: b\n\ndata: c\n\nid:\ndata: d\n\n");
    assert_eq!(
        events,
        vec![
            message("a"),
            event("message", "b", "7"),
            event("message", "c", "7"),
            message("d"),
        ]
    );
}

#[test]
fn an_id_field_holding_a_nul_is_ignored() {
    let events = decode(b"id: 7\ndata: a\n\nid: bad\0id\ndata: b\n\n");
    assert_eq!(
        events,
        vec![event("message", "a", "7"), event("message", "b", "7")]
    );

    let mut decoder = SseDecoder::new();
    decoder.push(b"id: bad\0id\n");
    assert_eq!(decoder.last_event_id(), "");
}

#[test]
fn retry_sets_the_reconnection_time_and_ignores_anything_else() {
    let mut decoder = SseDecoder::new();
    assert_eq!(decoder.reconnection_time(), None);
    assert!(decoder.push(b"retry: 250\n").is_empty());
    assert_eq!(decoder.reconnection_time(), Some(250));

    // The setting is the stream's, not the event's, and it survives a dispatch.
    assert_eq!(decoder.push(b"data: a\n\n"), vec![message("a")]);
    assert_eq!(decoder.reconnection_time(), Some(250));

    assert!(decoder.push(b"retry: 007\n").is_empty());
    assert_eq!(decoder.reconnection_time(), Some(7));

    let ignored: [&[u8]; 8] = [
        b"retry: abc\n",
        b"retry: -5\n",
        b"retry: 12x\n",
        b"retry: 1 2\n",
        b"retry:\n",
        b"retry: 1.5\n",
        b"retry: +5\n",
        b"retry: 99999999999999999999999\n",
    ];
    for field in ignored {
        decoder.push(field);
        assert_eq!(decoder.reconnection_time(), Some(7), "{field:?}");
    }
}

#[test]
fn a_byte_order_mark_at_the_start_is_dropped() {
    assert_eq!(decode(b"\xEF\xBB\xBFdata: a\n\n"), vec![message("a")]);
    assert_eq!(
        decode("\u{feff}event: e\r\ndata: a\r\n\r\n".as_bytes()),
        vec![event("e", "a", "")]
    );
}

#[test]
fn a_byte_order_mark_split_across_chunks_is_dropped() {
    assert_eq!(
        decode_chunks(&[b"\xEF", b"\xBB", b"\xBFdata", b": a\n\n"]),
        vec![message("a")]
    );
    assert_eq!(
        decode_chunks(&[b"\xEF\xBB", b"\xBFdata: a\n\n"]),
        vec![message("a")]
    );
}

#[test]
fn a_mark_anywhere_else_is_content() {
    // Inside a value it is kept.
    assert_eq!(
        decode(b"data: \xEF\xBB\xBFx\n\n"),
        vec![message("\u{feff}x")]
    );
    // At the start of a later line it joins the field name, which no longer
    // names `data`, so that line adds nothing.
    assert_eq!(
        decode(b"data: a\n\xEF\xBB\xBFdata: b\n\n"),
        vec![message("a")]
    );
    // Bytes that only look like the start of a mark are content as well.
    assert!(decode(b"\xEF\xBBdata: a\n\n").is_empty());
    assert!(decode(b"\xEFdata: a\n\n").is_empty());
}

#[test]
fn an_undispatched_tail_is_dropped_and_reported() {
    let mut decoder = SseDecoder::new();
    assert_eq!(decoder.push(b"data: a\n\n"), vec![message("a")]);
    assert!(decoder.push(b"event: last\ndata: b\n").is_empty());
    assert_eq!(
        decoder.finish(),
        Some(DiscardedTail {
            event: "last".to_string(),
            data: "b".to_string(),
        })
    );
    // Nothing is left for the next stream.
    assert!(decoder.finish().is_none());
    assert_eq!(decoder.push(b"data: c\n\n"), vec![message("c")]);
}

#[test]
fn a_final_line_without_a_terminator_is_not_a_line() {
    let mut decoder = SseDecoder::new();
    assert_eq!(decoder.push(b"data: a\n\ndata: b"), vec![message("a")]);
    assert_eq!(decoder.finish(), None);

    // The held bytes were dropped, not replayed into the next event.
    let mut decoder = SseDecoder::new();
    decoder.push(b"data: b");
    decoder.finish();
    assert_eq!(decoder.push(b"data: c\n\n"), vec![message("c")]);
}

#[test]
fn a_tail_that_carried_no_data_is_not_reported() {
    let mut decoder = SseDecoder::new();
    decoder.push(b"data: a\n\n");
    decoder.push(b"event: only\n");
    assert_eq!(decoder.finish(), None);

    let mut decoder = SseDecoder::new();
    decoder.push(b"id: 5\nretry: 100\n");
    assert_eq!(decoder.finish(), None);
    // Fields are applied as their lines arrive, dispatch or not.
    assert_eq!(decoder.last_event_id(), "5");
    assert_eq!(decoder.reconnection_time(), Some(100));
}

#[test]
fn a_multi_line_tail_keeps_its_join() {
    let mut decoder = SseDecoder::new();
    decoder.push(b"data: a\ndata: b\n");
    assert_eq!(
        decoder.finish(),
        Some(DiscardedTail {
            event: String::new(),
            data: "a\nb".to_string(),
        })
    );
}

#[test]
fn invalid_utf8_decodes_lossily_and_may_span_chunks() {
    assert_eq!(decode(b"data: \xff\n\n"), vec![message("\u{fffd}")]);
    // A character split across two chunks is still one character.
    assert_eq!(
        decode_chunks(&[b"data: \xE4\xB8", b"\xAD\n\n"]),
        vec![message("中")]
    );
}

#[test]
fn push_into_appends_to_the_callers_buffer() {
    let mut decoder = SseDecoder::new();
    let mut out = vec![message("before")];
    decoder.push_into(b"data: a\n\ndata: b", &mut out);
    assert_eq!(out, vec![message("before"), message("a")]);
    decoder.push_into(b"\n\n", &mut out);
    assert_eq!(out, vec![message("before"), message("a"), message("b")]);
    assert_eq!(decoder.push(b""), Vec::new());
}

#[test]
fn an_empty_stream_dispatches_nothing() {
    assert!(decode(b"").is_empty());
    assert!(decode(b"\n").is_empty());
    assert!(decode(b"\r\n").is_empty());
    assert!(decode(b":").is_empty());
    assert!(decode_chunks(&[b"", b"", b""]).is_empty());
}
