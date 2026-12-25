use std::process::Command;

#[test]
fn cli_prints_crc32_digest() {
    let output = Command::new(env!("CARGO_BIN_EXE_example-cli-rs"))
        .arg("123456789")
        .output()
        .expect("failed to execute example-cli-rs");
    assert!(output.status.success());
    let stdout = String::from_utf8(output.stdout).expect("utf-8 stdout");
    assert_eq!(stdout.trim(), "cbf43926 3421780262");
}
