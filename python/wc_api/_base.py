# Copyright 2024 Slant Tech
# SPDX-License-Identifier: GPL-3.0-only
"""OpaquePointer — base class for all double-pointer FFI wrapper types."""

from __future__ import annotations

from abc import ABC, abstractmethod
from typing import Any

from ._ffi import ffi


class OpaquePointer(ABC):
    """Base for opaque Rust objects exposed through the C FFI.

    The Rust FFI uses ``Type**`` (double-pointer) handles everywhere.  Objects
    created directly in Python own their memory (``_owned=True``) and call
    ``_free()`` on cleanup.  Objects returned by the cache set
    ``_owned=False`` — the cache manages their lifetime.
    """

    __slots__ = ("_ptr", "_owned")

    def __init__(self, ptr: Any, *, owned: bool = True) -> None:
        if ptr == ffi.NULL or ptr is None:
            from .exceptions import WarecacheAPIError
            raise WarecacheAPIError(f"Failed to create {type(self).__name__}: NULL pointer")
        self._ptr = ptr
        self._owned = owned

    # -- context manager -------------------------------------------------------
    def __enter__(self) -> OpaquePointer:
        return self

    def __exit__(self, *_exc: object) -> None:
        self.close()

    # -- cleanup ---------------------------------------------------------------
    def close(self) -> None:
        """Explicitly release the underlying Rust allocation (if owned)."""
        if getattr(self, "_owned", False) and self._ptr is not None and self._ptr != ffi.NULL:
            self._free()
        self._ptr = None

    def __del__(self) -> None:
        self.close()

    # -- subclass contract -----------------------------------------------------
    @abstractmethod
    def _free(self) -> None:
        """Call the appropriate ``free_*`` FFI function."""

    # -- helpers ---------------------------------------------------------------
    @property
    def raw(self) -> Any:
        """Return the raw ``cffi`` pointer (for passing to FFI calls)."""
        return self._ptr

    def _check_alive(self) -> None:
        if self._ptr is None or self._ptr == ffi.NULL:
            from .exceptions import WarecacheAPIError
            raise WarecacheAPIError(f"{type(self).__name__} has been freed")
