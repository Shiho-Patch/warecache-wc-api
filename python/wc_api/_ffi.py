# Copyright 2024 Slant Tech
# SPDX-License-Identifier: GPL-3.0-only
"""cffi setup — load the native library via ABI mode (dlopen)."""

from __future__ import annotations

import os
import platform
import sys
from pathlib import Path

import cffi

from ._cdef import CDEF

ffi = cffi.FFI()
ffi.cdef(CDEF)

# ---------------------------------------------------------------------------
# Library discovery
# ---------------------------------------------------------------------------

def _platform_key() -> tuple[str, str]:
    """Return (lib_name, subdir) based on OS and CPU architecture."""
    system = platform.system()
    machine = platform.machine().lower()

    if system == "Linux":
        name = "libwc_api.so"
        if machine in ("aarch64", "arm64"):
            subdir = "linux-arm64"
        else:
            subdir = "linux-x86_64"
    elif system == "Darwin":
        name = "libwc_api.dylib"
        subdir = "macos-arm64"
    elif system == "Windows":
        name = "wc_api.dll"
        subdir = "windows-amd64"
    else:
        name = "libwc_api.so"
        subdir = "linux-x86_64"

    return name, subdir


def _lib_search_paths() -> list[Path]:
    """Return candidate paths for the shared library, most-specific first."""
    pkg_dir = Path(__file__).resolve().parent
    name, subdir = _platform_key()

    paths = [
        # Bundled inside the wheel (arch-specific)
        pkg_dir / "lib" / subdir / name,
        pkg_dir / "lib" / name,
        # Development: Rust target directory relative to repo root
        pkg_dir.parents[1] / "target" / "release" / name,
        pkg_dir.parents[1] / "target" / "debug" / name,
    ]

    # Honour an explicit env var override
    env = os.environ.get("WC_API_LIB")
    if env:
        paths.insert(0, Path(env))

    return paths


def _load_lib() -> cffi.FFI:
    """Attempt to dlopen the native library from known locations."""
    errors: list[str] = []
    for path in _lib_search_paths():
        if path.exists():
            try:
                return ffi.dlopen(str(path))
            except OSError as exc:
                errors.append(f"  {path}: {exc}")
    # Last resort: let the OS linker find it (e.g. LD_LIBRARY_PATH)
    try:
        return ffi.dlopen("libwc_api.so" if platform.system() != "Windows" else "wc_api.dll")
    except OSError as exc:
        errors.append(f"  system linker: {exc}")

    msg = "Could not load libwc_api. Searched:\n" + "\n".join(errors)
    raise OSError(msg)


lib = _load_lib()

# ---------------------------------------------------------------------------
# libc access — needed for malloc-allocated strings that Rust can free
# ---------------------------------------------------------------------------
_libc_ffi = cffi.FFI()
_libc_ffi.cdef("""
    void *malloc(size_t size);
    void *memcpy(void *dest, const void *src, size_t n);
""")
libc = _libc_ffi.dlopen(None)
