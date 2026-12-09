# Copyright (c) 2026 Kevin J. Rice
"""Build the C library with cargo and put it in the platform wheel of pyrmathcheb."""

from __future__ import annotations

import os
import shutil
import subprocess
import sys
from pathlib import Path

from setuptools import Distribution, setup
from setuptools.command.build_py import build_py

try:
    from setuptools.command.bdist_wheel import bdist_wheel
except ImportError:  # setuptools before 70.1 keeps the command in the wheel package
    from wheel.bdist_wheel import bdist_wheel

HERE = Path(__file__).resolve().parent
ROOT = HERE.parent
BUILD = ROOT / "target" / "python-build"


def library_name() -> str:
    """Return the file name of the C library on this platform."""
    if sys.platform == "win32":
        return "ricemath_cheb_capi.dll"
    if sys.platform == "darwin":
        return "libricemath_cheb_capi.dylib"
    return "libricemath_cheb_capi.so"


class BuildWithLibrary(build_py):
    """Run cargo, then copy the C library into the build copy of `pyrmathcheb/_lib/`."""

    def run(self) -> None:
        """Build the Python files and the C library."""
        super().run()
        cargo = os.environ.get("CARGO", "cargo")
        command = [cargo, "build", "--release", "--locked", "-p", "ricemath-cheb-capi"]
        # Only the fixed cargo build runs. Each argument stays a separate list item.
        options = {"args": command, "cwd": ROOT}
        subprocess.run(check=True, **options)
        triple = os.environ.get("CARGO_BUILD_TARGET")
        target = ROOT / "target"
        release = target / triple / "release" if triple else target / "release"
        source = release / library_name()
        if not source.is_file():
            message = f"cargo did not make {source}"
            raise FileNotFoundError(message)
        folder = Path(self.build_lib) / "pyrmathcheb" / "_lib"
        folder.mkdir(parents=True, exist_ok=True)
        shutil.copy2(source, folder / library_name())


class PlatformWheel(bdist_wheel):
    """Tag the wheel `py3-none-<platform>`: ctypes needs no Python ABI."""

    def get_tag(self) -> tuple[str, str, str]:
        """Keep the platform tag; use `py3` and `none` for the Python and ABI tags."""
        _, _, platform = super().get_tag()
        return "py3", "none", platform


class PlatformDistribution(Distribution):
    """Mark the wheel as platform specific: `py3-none-<platform>`, never `-any`."""

    def has_ext_modules(self) -> bool:
        """Return True: the wheel holds a native library."""
        return True


setup(
    cmdclass={"build_py": BuildWithLibrary, "bdist_wheel": PlatformWheel},
    distclass=PlatformDistribution,
    options={
        "build": {"build_base": str(BUILD)},
        "egg_info": {"egg_base": str(BUILD)},
    },
)
