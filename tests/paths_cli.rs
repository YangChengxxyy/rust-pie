use std::process::Command;

#[test]
fn paths_json_uses_explicit_environment_directories() {
    let output = Command::new(env!("CARGO_BIN_EXE_rust-pie"))
        .args(["paths", "--json"])
        .env("RUST_PIE_CONFIG_DIR", "isolated-config")
        .env("RUST_PIE_CACHE_DIR", "isolated-cache")
        .output()
        .expect("run rust-pie");

    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    let json: serde_json::Value = serde_json::from_slice(&output.stdout).expect("JSON output");
    assert_eq!(json["config_dir"], "isolated-config");
    assert_eq!(json["cache_dir"], "isolated-cache");
}

#[test]
fn empty_directory_override_fails_closed() {
    let output = Command::new(env!("CARGO_BIN_EXE_rust-pie"))
        .args(["paths", "--json"])
        .env("RUST_PIE_CONFIG_DIR", "")
        .env("RUST_PIE_CACHE_DIR", "isolated-cache")
        .output()
        .expect("run rust-pie");

    assert!(!output.status.success());
    assert!(output.stdout.is_empty());
    let stderr = String::from_utf8(output.stderr).expect("UTF-8 error");
    assert!(
        stderr.contains("RUST_PIE_CONFIG_DIR must not be empty"),
        "{stderr}"
    );
}
