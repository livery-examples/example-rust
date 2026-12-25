"""Consumer-only Conan recipe linking example-cpp-codec into example-core-rs."""

from conan import ConanFile


class CoreRsDepsConan(ConanFile):
    """Declare C/C++ dependencies for example-core-rs via PkgConfigDeps."""

    settings = "os", "compiler", "build_type", "arch"
    generators = "PkgConfigDeps"
    requires = ("example-cpp-codec/[^0.1.0]",)
