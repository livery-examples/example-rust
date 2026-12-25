# example-rust

Polyglot Rust, C++, and Python monorepo demonstrating bidirectional
Rust/C++ Conan linkage, free-threaded PyO3 bindings, combined coverage
reporting, and forge-agnostic Cargo, Conan, and Python publishing.

## Architecture

See [Architecture](architecture.md) for the six-package dependency graph
spanning `cpp-codec`, `core-rs`, `cli-rs`, `ffi-rs`, `cpp-consumer`, and
`py-rs`.

The rendered site lists each package's pages, API reference (`rustdoc` and
`mkdocstrings`), coverage reports, and changelog derived from receipt tags.
