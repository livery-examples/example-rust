//! PyO3 native extension module for `example-py-rs`.

use pyo3::prelude::*;

/// Add two 64-bit signed integers in Rust.
#[pyfunction]
fn native_add(a: i64, b: i64) -> i64 {
    a + b
}

/// Bind `example.py_rs._native` without re-enabling the GIL on free-threaded builds.
#[pymodule(name = "_native", gil_used = false)]
fn _native(m: &Bound<'_, PyModule>) -> PyResult<()> {
    m.add_function(wrap_pyfunction!(native_add, m)?)?;
    Ok(())
}
