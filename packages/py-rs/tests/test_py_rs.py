"""Tests for the ``example.py_rs`` PyO3 binding package."""

from __future__ import annotations

from example.py_rs import __version__, native_add


def test_native_add_and_version() -> None:
    """Verify the compiled extension computes sums and exposes package version."""
    assert native_add(20, 22) == 42
    assert __version__
