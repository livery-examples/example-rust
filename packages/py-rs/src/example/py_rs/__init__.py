"""Free-threaded PyO3 mixed-ABI binding package (``example.py_rs``)."""

from importlib.metadata import version

from example.py_rs._native import native_add

__version__ = version("example-py-rs")

__all__ = ["__version__", "native_add"]
