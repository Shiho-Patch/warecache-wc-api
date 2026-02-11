# Copyright 2024 Slant Tech
# SPDX-License-Identifier: GPL-3.0-only
"""Item wrapper — represents a BOM line-item (ipn + quantity + ptype)."""

from __future__ import annotations

from ._base import OpaquePointer
from ._ffi import lib
from ._memory import string_from_ffi


class Item(OpaquePointer):
    """Wraps a ``struct Item**`` returned by ``bom_version_get_item``."""

    def _free(self) -> None:
        lib.free_item(self._ptr)

    @property
    def ipn(self) -> int:
        self._check_alive()
        return int(lib.bom_item_get_ipn(self._ptr))

    @property
    def quantity(self) -> int:
        self._check_alive()
        return int(lib.bom_item_get_q(self._ptr))

    @property
    def ptype(self) -> str | None:
        self._check_alive()
        return string_from_ffi(lib.bom_item_get_ptype(self._ptr))

    def __repr__(self) -> str:
        if self._ptr is None:
            return "Item(<freed>)"
        return f"Item(ipn={self.ipn}, q={self.quantity}, ptype={self.ptype!r})"
