//! `example-core-rs`: safe Rust CRC32 wrapper over `example-cpp-codec`.

unsafe extern "C" {
    fn example_cpp_codec_crc32(data: *const u8, len: usize) -> u32;
}

/// Compute the IEEE 802.3 CRC32 checksum of `data` using `example-cpp-codec`.
///
/// # Examples
///
/// ```
/// assert_eq!(example_core_rs::crc32_checksum(b"123456789"), 0xCBF4_3926);
/// ```
#[must_use]
pub fn crc32_checksum(data: &[u8]) -> u32 {
    // SAFETY: `data.as_ptr()` is valid for reads of `data.len()` bytes.
    unsafe { example_cpp_codec_crc32(data.as_ptr(), data.len()) }
}

/// Compute and format the decimal CRC32 checksum for any byte-slice input.
///
/// Uses `itoa` so `[release] prove` verifies both `floor` and `latest`
/// resolution against crates.io.
#[must_use]
pub fn format_checksum<T: AsRef<[u8]>>(input: T) -> String {
    let mut buf = itoa::Buffer::new();
    buf.format(crc32_checksum(input.as_ref())).to_owned()
}

/// Format a checksum digest as an eight-digit lowercase hexadecimal string.
#[must_use]
pub fn format_hex<T: AsRef<[u8]>>(input: T) -> String {
    format!("{:08x}", crc32_checksum(input.as_ref()))
}

#[cfg(test)]
mod tests;
