# Architecture

`example-rust` keeps one forge-agnostic `workshop.toml` across GitHub,
GitLab, self-hosted Gitea, and local lodges. Five of the six packages are
contractless; only `packages/py-rs/workshop.toml` carries wheel-platform
and mixed-ABI policy.

## Package graph

```text
packages/cpp-codec (C++ / Conan)
  -> packages/core-rs (Rust library, Cargo publish = true, Conan PkgConfigDeps consumer)
       -> packages/cli-rs (Rust binary, Cargo publish = true)

packages/ffi-rs (Rust C-ABI library, cbindgen, Conan, Cargo publish = false)
  -> packages/cpp-consumer (C++ / Conan consumer tested via ctest)

packages/py-rs (PyO3 / maturin mixed-ABI wheel, PEP 420 example.py_rs)
```

Every package maintains 100% test coverage across `nextest`, `ctest`, and
`pytest`.
