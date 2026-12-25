//! `example-cli-rs`: command-line CRC32 formatter over `example-core-rs`.

use example_core_rs::{format_checksum, format_hex};

/// Format the decimal and hexadecimal CRC32 digest for the joined arguments.
fn render_output<I, S>(args: I) -> String
where
    I: IntoIterator<Item = S>,
    S: AsRef<str>,
{
    let joined = args
        .into_iter()
        .map(|item| item.as_ref().to_owned())
        .collect::<Vec<_>>()
        .join(" ");
    format!("{} {}", format_hex(&joined), format_checksum(&joined))
}

fn main() {
    let args = std::env::args().skip(1);
    println!("{}", render_output(args));
}

#[cfg(test)]
mod tests;
