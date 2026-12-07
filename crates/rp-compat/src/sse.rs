//! An incremental decoder for Server-Sent Events.
//!
//! The decoder follows the WHATWG event-stream rules: lines end at CRLF, LF or
//! a lone CR; a line beginning with `:` is a comment; a field is a name, an
//! optional `:`, and a value with at most one leading space removed; an empty
//! line dispatches the block; `data` lines are joined with `\n` and the last
//! `\n` is dropped; a block with no `data` line is not dispatched; `event`
//! names the event, defaulting to `message`; `id` sets the last event ID,
//! which persists across events; `retry` sets the reconnection time. A byte
//! order mark at the very start of the stream is dropped.

/// The reconnection time in milliseconds a `retry` value sets, or `None`
/// when the spec says to ignore the field: the value must be ASCII digits
/// only, and they must fit a `u64`.
fn parse_retry(value: &[u8]) -> Option<u64> {
    if value.is_empty() || !value.iter().all(|byte| byte.is_ascii_digit()) {
        return None;
    }
    std::str::from_utf8(value).ok()?.parse().ok()
}

/// A dispatched event.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SseEvent {
    /// The event type: the block's last `event` field, or `message` when it
    /// had none.
    pub event: String,
    /// The block's `data` fields joined by `\n`, with the trailing newline
    /// removed. Empty when the block's only `data` field had an empty value.
    pub data: String,
    /// The last event ID set by an `id` field so far, empty when none was.
    /// It persists across events until another `id` field replaces it.
    pub last_event_id: String,
}

/// What [`SseDecoder::finish`] dropped: a block that ended without the empty
/// line that dispatches it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DiscardedTail {
    /// The block's last `event` field, empty when it had none.
    pub event: String,
    /// The block's `data` fields as they would have been dispatched.
    pub data: String,
}

const BOM: [u8; 3] = [0xEF, 0xBB, 0xBF];

/// An incremental Server-Sent Events decoder.
///
/// Feed it bytes as they arrive with [`push`](Self::push) or
/// [`push_into`](Self::push_into); it holds the incomplete line across calls,
/// so no chunk boundary can change the events it dispatches. When the stream
/// ends, call [`finish`](Self::finish): the spec discards a block that never
/// reached its dispatching empty line, and `finish` reports what it dropped.
///
/// ```
/// # use rp_compat::SseDecoder;
/// let mut decoder = SseDecoder::new();
/// decoder.push(b"id: 7\ndata: one\n\ndata: tw");
/// decoder.push(b"o\n");
/// assert_eq!(decoder.finish().unwrap().data, "two");
/// ```
#[derive(Debug, Default)]
pub struct SseDecoder {
    line: Vec<u8>,
    /// The previous byte was a CR: an LF right after it ends the same line.
    pending_cr: bool,
    /// How many leading bytes of `BOM` have matched while the stream start
    /// is still undecided.
    bom_matched: usize,
    bom_done: bool,
    data: String,
    event_type: String,
    last_event_id: String,
    reconnection_time: Option<u64>,
}

impl SseDecoder {
    /// A decoder for a stream that has not started yet.
    pub fn new() -> Self {
        Self::default()
    }

    /// Feeds one chunk and returns the events it completed, in order.
    pub fn push(&mut self, chunk: &[u8]) -> Vec<SseEvent> {
        let mut events = Vec::new();
        self.push_into(chunk, &mut events);
        events
    }

    /// Feeds one chunk, appending the events it completed to `out`.
    pub fn push_into(&mut self, chunk: &[u8], out: &mut Vec<SseEvent>) {
        let mut rest = chunk;
        if !self.bom_done {
            let mut taken = 0;
            while taken < rest.len()
                && self.bom_matched < BOM.len()
                && rest[taken] == BOM[self.bom_matched]
            {
                self.bom_matched += 1;
                taken += 1;
            }
            rest = &rest[taken..];
            if self.bom_matched == BOM.len() {
                self.bom_done = true;
                self.bom_matched = 0;
            } else if rest.is_empty() {
                // Still a prefix of the mark, and nothing else to read yet.
                return;
            } else {
                // Not a mark after all: the bytes matched so far are content.
                self.bom_done = true;
                let matched = self.bom_matched;
                self.bom_matched = 0;
                self.feed(&BOM[..matched], out);
            }
        }
        self.feed(rest, out);
    }

    /// Ends the stream.
    ///
    /// A block that never reached its dispatching empty line is dropped, as
    /// the spec requires, and returned when it carried data, so a test can
    /// see what was lost; a final line without a terminator is not a line, so
    /// its fields were never applied and it is not part of the tail. The
    /// decoder is left ready for a new stream.
    pub fn finish(&mut self) -> Option<DiscardedTail> {
        if !self.bom_done {
            self.line.extend_from_slice(&BOM[..self.bom_matched]);
            self.bom_done = true;
            self.bom_matched = 0;
        }
        let tail = if self.data.is_empty() {
            None
        } else {
            if self.data.ends_with('\n') {
                self.data.pop();
            }
            Some(DiscardedTail {
                event: std::mem::take(&mut self.event_type),
                data: std::mem::take(&mut self.data),
            })
        };
        self.data.clear();
        self.event_type.clear();
        self.line.clear();
        self.pending_cr = false;
        tail
    }

    /// The last event ID set by an `id` field, empty when none was.
    pub fn last_event_id(&self) -> &str {
        &self.last_event_id
    }

    /// The reconnection time in milliseconds set by a `retry` field, or
    /// `None` when no valid one has been seen. It is a stream setting, not
    /// part of an event, and it changes as soon as the field is read.
    pub fn reconnection_time(&self) -> Option<u64> {
        self.reconnection_time
    }

    fn feed(&mut self, bytes: &[u8], out: &mut Vec<SseEvent>) {
        for &byte in bytes {
            if self.pending_cr {
                self.pending_cr = false;
                if byte == b'\n' {
                    continue;
                }
            }
            match byte {
                b'\n' => self.end_line(out),
                b'\r' => {
                    self.end_line(out);
                    self.pending_cr = true;
                }
                _ => self.line.push(byte),
            }
        }
    }

    fn end_line(&mut self, out: &mut Vec<SseEvent>) {
        let mut line = std::mem::take(&mut self.line);
        if line.is_empty() {
            self.dispatch(out);
        } else if line[0] != b':' {
            self.field(&line);
        }
        line.clear();
        self.line = line;
    }

    fn field(&mut self, line: &[u8]) {
        let (name, mut value) = match line.iter().position(|&byte| byte == b':') {
            Some(colon) => (&line[..colon], &line[colon + 1..]),
            None => (line, &[][..]),
        };
        if value.first() == Some(&b' ') {
            value = &value[1..];
        }
        match name {
            b"data" => {
                self.data.push_str(&String::from_utf8_lossy(value));
                self.data.push('\n');
            }
            b"event" => self.event_type = String::from_utf8_lossy(value).into_owned(),
            b"id" => {
                let value = String::from_utf8_lossy(value);
                if !value.contains('\0') {
                    self.last_event_id.clear();
                    self.last_event_id.push_str(&value);
                }
            }
            b"retry" => {
                if let Some(milliseconds) = parse_retry(value) {
                    self.reconnection_time = Some(milliseconds);
                }
            }
            _ => {}
        }
    }

    fn dispatch(&mut self, out: &mut Vec<SseEvent>) {
        if self.data.is_empty() {
            self.event_type.clear();
            return;
        }
        if self.data.ends_with('\n') {
            self.data.pop();
        }
        let event = if self.event_type.is_empty() {
            "message".to_string()
        } else {
            std::mem::take(&mut self.event_type)
        };
        out.push(SseEvent {
            event,
            data: std::mem::take(&mut self.data),
            last_event_id: self.last_event_id.clone(),
        });
    }
}
