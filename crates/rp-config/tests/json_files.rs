//! What a consumer of `rp-config` can rely on: the bytes on disk, and which
//! failure it gets for which broken file.

use std::collections::BTreeMap;
use std::fs;
use std::io::ErrorKind;

use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use tempfile::tempdir;

use rp_config::{ConfigError, read_json, write_json};

#[derive(Debug, PartialEq, Serialize, Deserialize)]
struct Provider {
    id: String,
    weight: u32,
}

#[test]
fn write_is_pretty_ends_with_one_newline_and_reads_back() {
    let dir = tempdir().expect("tempdir");
    let path = dir.path().join("providers.json");
    let provider = Provider {
        id: "acme".to_owned(),
        weight: 3,
    };

    write_json(&path, &provider).expect("write");

    let text = fs::read_to_string(&path).expect("read text");
    assert_eq!(
        text, "{\n  \"id\": \"acme\",\n  \"weight\": 3\n}\n",
        "pretty JSON, one trailing newline"
    );
    assert_eq!(read_json::<Provider>(&path).expect("read"), provider);
}

#[test]
fn malformed_json_is_a_parse_error_that_names_the_file() {
    let dir = tempdir().expect("tempdir");
    let path = dir.path().join("providers.json");
    fs::write(&path, "{\"id\": \"acme\", \"weight\": ").expect("fixture");

    let error = read_json::<Provider>(&path).expect_err("truncated JSON must fail");

    assert!(matches!(error, ConfigError::Parse { .. }), "{error}");
    assert_eq!(error.path(), path);
    assert!(!error.is_missing());
    assert!(
        error.to_string().contains("providers.json"),
        "the message names the file: {error}"
    );
    // A value type that accepts anything is no escape either: the bytes are
    // still not JSON, so nothing is returned in place of a configuration.
    assert!(matches!(
        read_json::<Value>(&path),
        Err(ConfigError::Parse { .. })
    ));
}

#[test]
fn an_empty_file_is_a_parse_error_not_an_empty_config() {
    let dir = tempdir().expect("tempdir");
    let path = dir.path().join("settings.json");
    fs::write(&path, "").expect("fixture");

    let error = read_json::<Value>(&path).expect_err("an empty file is not JSON");

    assert!(matches!(error, ConfigError::Parse { .. }), "{error}");
    assert_eq!(error.path(), path);
}

#[test]
fn a_missing_file_is_a_read_error_and_only_that() {
    let dir = tempdir().expect("tempdir");
    let path = dir.path().join("settings.json");

    let error = read_json::<Value>(&path).expect_err("a missing file must fail");

    assert!(matches!(error, ConfigError::Read { .. }), "{error}");
    assert!(error.is_missing());
    assert_eq!(error.path(), path);
    match error {
        ConfigError::Read { error, .. } => assert_eq!(error.kind(), ErrorKind::NotFound),
        other => panic!("{other}"),
    }
}

#[test]
fn a_path_that_is_not_a_file_is_a_read_error_that_is_not_missing() {
    let dir = tempdir().expect("tempdir");
    let path = dir.path().join("settings.json");
    fs::create_dir(&path).expect("fixture");

    let error = read_json::<Value>(&path).expect_err("a directory must not be read as config");

    assert!(matches!(error, ConfigError::Read { .. }), "{error}");
    assert!(!error.is_missing(), "it is there; it just is not a file");
    assert_eq!(error.path(), path);
}

#[test]
fn fields_this_build_does_not_know_survive_a_value_round_trip() {
    let dir = tempdir().expect("tempdir");
    let path = dir.path().join("providers.json");
    fs::write(
        &path,
        "{\"id\":\"acme\",\"weight\":3,\"future_flag\":{\"nested\":[1,2]},\"plugin/acme\":\"kept\"}",
    )
    .expect("fixture");

    let kept: Value = read_json(&path).expect("read as a value");
    let copy = dir.path().join("providers.copy.json");
    write_json(&copy, &kept).expect("write back");

    let reread: Value = read_json(&copy).expect("read the copy");
    assert_eq!(reread, kept);
    assert_eq!(reread["future_flag"]["nested"], json!([1, 2]));
    assert_eq!(reread["plugin/acme"], json!("kept"));
    // The known shape still reads out of the same file.
    assert_eq!(
        read_json::<Provider>(&copy).expect("read as a provider"),
        Provider {
            id: "acme".to_owned(),
            weight: 3,
        }
    );
}

#[test]
fn a_failed_write_keeps_what_was_there() {
    let dir = tempdir().expect("tempdir");
    let path = dir.path().join("providers.json");
    fs::write(&path, "{\"id\":\"acme\"}\n").expect("fixture");
    // A directory in the way of the destination cannot be replaced by a file.
    let blocked = dir.path().join("blocked");
    fs::create_dir(&blocked).expect("fixture");
    fs::write(blocked.join("keep"), "x").expect("fixture");

    let error = write_json(&blocked, &json!({"id": "acme"})).expect_err("must fail");

    assert!(matches!(error, ConfigError::Write { .. }), "{error}");
    assert_eq!(error.path(), blocked);
    assert_eq!(
        fs::read_to_string(&path).expect("previous file"),
        "{\"id\":\"acme\"}\n"
    );
    assert!(
        fs::read_dir(dir.path())
            .expect("list dir")
            .all(|entry| !entry
                .expect("entry")
                .file_name()
                .to_string_lossy()
                .ends_with(".tmp")),
        "no temporary file may be left behind"
    );
}

#[test]
fn a_value_that_cannot_be_encoded_leaves_the_file_alone() {
    let dir = tempdir().expect("tempdir");
    let path = dir.path().join("settings.json");
    fs::write(&path, "{\"port\":3426}\n").expect("fixture");
    // JSON object keys are strings; a map keyed by anything else cannot be
    // encoded, and the failure must come before the file is touched.
    let unencodable: BTreeMap<[u8; 2], u8> = BTreeMap::from([(*b"po", 1)]);

    let error = write_json(&path, &unencodable).expect_err("must fail");

    assert!(matches!(error, ConfigError::Encode { .. }), "{error}");
    assert_eq!(error.path(), path);
    assert_eq!(
        fs::read_to_string(&path).expect("previous file"),
        "{\"port\":3426}\n"
    );
}
