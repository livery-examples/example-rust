"""Conan recipe for example-cpp-consumer."""

from typing import ClassVar

from conan import ConanFile
from conan.tools.cmake import CMake, CMakeDeps, CMakeToolchain, cmake_layout


class CppConsumerConan(ConanFile):
    """Build, test, and package the C++ consumer calling example-ffi-rs."""

    name = "example-cpp-consumer"
    version = "0.1.0"
    package_type = "library"
    settings = "os", "compiler", "build_type", "arch"
    options: ClassVar = {"shared": [True, False], "fPIC": [True, False]}
    default_options: ClassVar = {"shared": False, "fPIC": True}
    requires = ("example-ffi-rs/[^0.1.0]",)
    exports_sources = "CMakeLists.txt", "src/*", "tests/*"

    def config_options(self):
        """Drop fPIC on Windows, where the option has no meaning."""
        if self.settings.os == "Windows":
            del self.options.fPIC

    def configure(self):
        """A shared library is position-independent by construction."""
        if self.options.shared:
            self.options.rm_safe("fPIC")

    def layout(self):
        """Use Conan's standard CMake layout under build/; headers live in src/."""
        cmake_layout(self)
        self.cpp.source.includedirs = ["src"]

    def generate(self):
        """Write CMake toolchain and dependency files for the active profile."""
        CMakeToolchain(self).generate()
        CMakeDeps(self).generate()

    def build(self):
        """Configure and build with CMake."""
        cmake = CMake(self)
        cmake.configure()
        cmake.build()

    def package(self):
        """Install built targets and headers into the Conan package."""
        CMake(self).install()

    def package_info(self):
        """Expose the built library name to consumers."""
        self.cpp_info.libs = ["cpp_consumer"]
