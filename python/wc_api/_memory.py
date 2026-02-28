# Copyright 2024 Slant Tech
# SPDX-License-Identifier: GPL-3.0-only
"""Memory conversion utilities for FFI string / vector types."""

from __future__ import annotations

from typing import Optional

from ._ffi import ffi, lib, _libc_ffi, libc


# ---------------------------------------------------------------------------
# Strings
# ---------------------------------------------------------------------------

def string_from_ffi(char_pp: object, *, free: bool = True, outparam: bool = False) -> Optional[str]:
    """Convert a ``char**`` returned by Rust into a Python ``str``.

    If *free* is True the Rust-allocated string is freed.
    When *outparam* is True, only the inner ``char*`` is Rust-allocated
    (the outer ``char**`` is caller-owned), so ``free_cstring`` is used.
    When False (default), both levels are Rust-allocated, so ``free_string`` is used.
    Returns ``None`` when the pointer is NULL.
    """
    if char_pp == ffi.NULL or char_pp is None:
        return None
    cstr = char_pp[0]
    if cstr == ffi.NULL:
        if free and not outparam:
            lib.free_string(char_pp)
        return None
    val = ffi.string(cstr).decode("utf-8")
    if free:
        if outparam:
            lib.free_cstring(cstr)
        else:
            lib.free_string(char_pp)
    return val


def string_from_ffi_boxed(char_pp: object) -> Optional[str]:
    """Like :func:`string_from_ffi` but uses ``free_string_boxed``."""
    if char_pp == ffi.NULL or char_pp is None:
        return None
    cstr = char_pp[0]
    if cstr == ffi.NULL:
        lib.free_string_boxed(char_pp)
        return None
    val = ffi.string(cstr).decode("utf-8")
    lib.free_string_boxed(char_pp)
    return val


def string_to_ffi(s: str) -> object:
    """Encode a Python ``str`` as a cffi ``char*`` (``ffi.new("char[]", …)``).

    Safe for FFI functions that take ``const char*`` (read-only).
    Do **not** use for functions that take ownership via ``CString::from_raw``
    — use :func:`string_to_ffi_owned` instead.
    """
    return ffi.new("char[]", s.encode("utf-8"))


def string_to_ffi_owned(s: str) -> object:
    """Create a ``char**`` whose inner ``char*`` is ``malloc``-allocated.

    Used for FFI functions that take ownership of the inner string via
    ``CString::from_raw`` (e.g. setters like ``part_set_ptype`` and all
    ``from_json`` functions).

    The outer ``char*[]`` is cffi-managed; the inner ``char*`` is from
    ``malloc`` so Rust can safely ``free()`` it.
    """
    data = s.encode("utf-8") + b"\0"
    n = len(data)
    raw = libc.malloc(n)
    if raw == _libc_ffi.NULL:
        raise MemoryError("malloc failed")
    src = _libc_ffi.new("char[]", data)
    libc.memcpy(raw, src, n)
    # Bridge the two cffi instances via integer address
    addr = int(_libc_ffi.cast("uintptr_t", raw))
    char_pp = ffi.new("char*[]", [ffi.cast("char*", addr)])
    return char_pp


# ---------------------------------------------------------------------------
# String vectors
# ---------------------------------------------------------------------------

def string_vec_from_ffi(char_ppp: object, length: int, *, free: bool = True) -> list[str]:
    """Convert a ``char***`` + length into a Python ``list[str]``.

    Frees the entire vector (via ``free_string_vec``) unless *free* is False.
    """
    if char_ppp == ffi.NULL or char_ppp is None or length == 0:
        return []
    arr = char_ppp[0]  # char** — the Rust-allocated Vec data pointer
    result: list[str] = []
    for i in range(length):
        cstr = arr[i]
        if cstr != ffi.NULL:
            result.append(ffi.string(cstr).decode("utf-8"))
        else:
            result.append("")
    if free:
        lib.free_string_vec(arr, length)
    return result


# ---------------------------------------------------------------------------
# u64 vectors
# ---------------------------------------------------------------------------

def u64_vec_from_ffi(ptr: object, length: int, *, free: bool = True) -> list[int]:
    """Convert a ``uint64_t*`` + length into a Python ``list[int]``.

    Frees the Rust allocation via ``free_u64_vec`` unless *free* is False.
    """
    if ptr == ffi.NULL or ptr is None or length == 0:
        return []
    result = [int(ptr[i]) for i in range(length)]
    if free:
        lib.free_u64_vec(ptr, length)
    return result
