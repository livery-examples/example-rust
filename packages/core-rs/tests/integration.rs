use example_core_rs::{crc32_checksum, format_checksum, format_hex};

#[test]
fn integration_roundtrip() {
    let payload = b"livery-polyglot";
    let digest = crc32_checksum(payload);
    assert_eq!(format_checksum(payload), digest.to_string());
    assert_eq!(format_hex(payload), format!("{digest:08x}"));
}
