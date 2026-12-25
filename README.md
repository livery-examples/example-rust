# example-rust

Polyglot Rust, C++, and Python monorepo exercising `rust`, `rustfmt`,
`clippy`, `nextest`, `maturin`, `conan`, `cmake`, `clang-format`,
`clang-tidy`, `coverage`, `docs`, `mkdocstrings`, `pages`, `ssh`,
`changelog`, `queue`, and `workflow`.

## Packages

| Package | Preset | Contract | Role |
| --- | --- | --- | --- |
| `packages/cpp-codec` | `cpp-package` | contractless | C++ Conan library providing CRC32 frame checksums via a C ABI |
| `packages/core-rs` | `rust-library` | contractless | Publishable Rust library linking `cpp-codec` via Conan `PkgConfigDeps` |
| `packages/cli-rs` | `rust-binary` | contractless | Publishable Rust CLI binary depending on `core-rs` |
| `packages/ffi-rs` | `rust-c-library` | contractless | Rust `extern "C"` crate exporting `cbindgen` headers and Conan artifacts |
| `packages/cpp-consumer` | `cpp-package` | contractless | C++ Conan library calling `ffi-rs` and verified through `ctest` |
| `packages/py-rs` | `maturin-module` | `workshop.toml` (wheel policy) | Free-threaded PyO3 mixed-ABI binding (`example.py_rs`) |

## Development

`fm check` runs the whole local gate; CI runs the same command.
`fm sync` brings the checkout, delivered content, and environment current.
A fresh machine enters with `source setup.sh`.
