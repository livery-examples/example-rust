use super::{crc32_checksum, format_checksum, format_hex};

#[test]
fn crc32_matches_known_vectors() {
    assert_eq!(crc32_checksum(b""), 0);
    assert_eq!(crc32_checksum(b"123456789"), 0xCBF4_3926);
}

#[test]
fn formats_decimal_and_hex() {
    assert_eq!(format_checksum("123456789"), "3421780262");
    assert_eq!(format_hex(b"123456789"), "cbf43926");
}
