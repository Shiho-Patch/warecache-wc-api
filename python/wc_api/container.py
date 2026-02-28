# Copyright 2024 Slant Tech
# SPDX-License-Identifier: GPL-3.0-only
"""Container wrapper."""

from __future__ import annotations

from ._base import OpaquePointer
from ._ffi import ffi, lib
from ._memory import string_from_ffi, string_to_ffi


class Container(OpaquePointer):
    """Wraps ``struct Container**``."""

    def __init__(
        self, ptr: object = None, *, owned: bool = True, serial: str = "", xmax: int = 0, ymax: int = 0
    ) -> None:
        if ptr is None:
            ptr = lib.new_container(string_to_ffi(serial), xmax, ymax)
        super().__init__(ptr, owned=owned)

    def _free(self) -> None:
        lib.free_container(self._ptr)

    @property
    def dimension_x(self) -> int:
        self._check_alive()
        return int(lib.container_get_dimension_x(self._ptr))

    @property
    def dimension_y(self) -> int:
        self._check_alive()
        return int(lib.container_get_dimension_y(self._ptr))

    @property
    def serial(self) -> str | None:
        self._check_alive()
        out = ffi.new("char**")
        lib.container_get_serial(self._ptr, out)
        return string_from_ffi(out, outparam=True)

    @property
    def ipn(self) -> int:
        self._check_alive()
        return int(lib.container_get_ipn(self._ptr))

    @property
    def location(self) -> str | None:
        self._check_alive()
        return string_from_ffi(lib.container_get_location(self._ptr))

    @property
    def container_type(self) -> str | None:
        self._check_alive()
        return string_from_ffi(lib.container_get_container_type(self._ptr))

    def __repr__(self) -> str:
        if self._ptr is None:
            return "Container(<freed>)"
        return f"Container(ipn={self.ipn}, serial={self.serial!r})"
