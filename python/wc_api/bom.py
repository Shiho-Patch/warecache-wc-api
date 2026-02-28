# Copyright 2024 Slant Tech
# SPDX-License-Identifier: GPL-3.0-only
"""Bom wrapper — bill-of-materials with versioned items."""

from __future__ import annotations

from typing import Optional

from ._base import OpaquePointer
from ._ffi import ffi, lib
from ._memory import string_from_ffi, string_to_ffi, string_to_ffi_owned, string_vec_from_ffi
from .exceptions import WarecacheAPIError
from .item import Item


class Bom(OpaquePointer):
    """Wraps ``struct Bom**``."""

    def __init__(self, ptr: object = None, *, owned: bool = True, name: str = "", prj_ipn: int = -1) -> None:
        if ptr is None:
            ptr = lib.new_bom(string_to_ffi(name), prj_ipn)
        super().__init__(ptr, owned=owned)

    def _free(self) -> None:
        lib.free_bom(self._ptr)

    # -- scalar getters --------------------------------------------------------

    @property
    def name(self) -> str | None:
        self._check_alive()
        out = ffi.new("char**")
        lib.bom_get_name(self._ptr, out)
        return string_from_ffi(out, outparam=True)

    @property
    def ipn(self) -> int:
        self._check_alive()
        return int(lib.bom_get_ipn(self._ptr))

    @property
    def time_created(self) -> int:
        self._check_alive()
        return int(lib.bom_get_time_created(self._ptr))

    @property
    def time_modified(self) -> int:
        self._check_alive()
        return int(lib.bom_get_time_mod(self._ptr))

    # -- versions --------------------------------------------------------------

    def add_version(self, version: str) -> None:
        self._check_alive()
        if not lib.bom_new_version(self._ptr, string_to_ffi(version)):
            raise WarecacheAPIError(f"Failed to add BOM version '{version}'")

    def remove_version(self, version: str) -> None:
        self._check_alive()
        if not lib.bom_rm_version(self._ptr, string_to_ffi(version)):
            raise WarecacheAPIError(f"Failed to remove BOM version '{version}'")

    @property
    def latest_version(self) -> str | None:
        self._check_alive()
        out = ffi.new("char**")
        lib.bom_get_latest_version_name(self._ptr, out)
        return string_from_ffi(out, outparam=True)

    @property
    def version_count(self) -> int:
        self._check_alive()
        return int(lib.bom_get_version_len(self._ptr))

    def version_names(self) -> list[str]:
        self._check_alive()
        out = ffi.new("char***")
        length = lib.bom_get_version_names(self._ptr, out)
        return string_vec_from_ffi(out, length)

    def version_time_created(self, version: str) -> int:
        self._check_alive()
        return int(lib.bom_get_version_time_created(self._ptr, string_to_ffi(version)))

    # -- items -----------------------------------------------------------------

    def version_item_count(self, version: str) -> int:
        self._check_alive()
        return int(lib.bom_version_item_len(self._ptr, string_to_ffi(version)))

    def add_item(self, version: str, ptype: str, ipn: int, quantity: int) -> None:
        self._check_alive()
        if not lib.bom_version_add_item(self._ptr, string_to_ffi(version), string_to_ffi(ptype), ipn, quantity):
            raise WarecacheAPIError("Failed to add BOM item")

    def edit_item(self, version: str, ptype: str, ipn: int, quantity: int) -> None:
        self._check_alive()
        if not lib.bom_version_edit_item(self._ptr, string_to_ffi(version), string_to_ffi(ptype), ipn, quantity):
            raise WarecacheAPIError("Failed to edit BOM item")

    def get_item(self, version: str, index: int) -> Item:
        self._check_alive()
        ptr = lib.bom_version_get_item(self._ptr, string_to_ffi(version), index)
        return Item(ptr, owned=False)

    def remove_item(self, version: str, ptype: str, ipn: int) -> None:
        self._check_alive()
        if not lib.bom_version_rm_item(self._ptr, string_to_ffi(version), string_to_ffi(ptype), ipn):
            raise WarecacheAPIError("Failed to remove BOM item")

    # -- JSON ------------------------------------------------------------------

    def to_json(self) -> str:
        self._check_alive()
        s = ffi.new("char**")
        length = lib.bom_to_json(self._ptr, s)
        if length == 0:
            raise WarecacheAPIError("Failed to serialize Bom to JSON")
        val = ffi.string(s[0]).decode("utf-8")
        lib.free_cstring(s[0])
        return val

    @classmethod
    def from_json(cls, json_str: str) -> Bom:
        ptr = lib.bom_from_json(string_to_ffi_owned(json_str))
        return cls(ptr, owned=True)

    def __repr__(self) -> str:
        if self._ptr is None:
            return "Bom(<freed>)"
        return f"Bom(ipn={self.ipn}, name={self.name!r})"
