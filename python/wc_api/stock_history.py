# Copyright 2024 Slant Tech
# SPDX-License-Identifier: GPL-3.0-only
"""PartStockHistory and PartStockHistoryEntry wrappers."""

from __future__ import annotations

from ._base import OpaquePointer
from ._ffi import ffi, lib
from ._memory import string_from_ffi


class PartStockHistoryEntry(OpaquePointer):
    """Wraps ``struct PartStockHistoryEntry**``.

    Each entry represents one stock change event for a part.
    """

    def _free(self) -> None:
        lib.free_stock_history_entry(self._ptr)

    @property
    def sensor_sn(self) -> str | None:
        self._check_alive()
        return string_from_ffi(lib.stock_history_entry_get_sensor_sn(self._ptr))

    @property
    def quantity(self) -> int:
        self._check_alive()
        return int(lib.stock_history_entry_get_quantity(self._ptr))

    @property
    def timestamp(self) -> int:
        self._check_alive()
        return int(lib.stock_history_entry_get_timestamp(self._ptr))

    @property
    def part_type(self) -> str | None:
        self._check_alive()
        return string_from_ffi(lib.stock_history_entry_get_part_type(self._ptr))

    @property
    def part_ipn(self) -> int:
        self._check_alive()
        return int(lib.stock_history_entry_get_part_ipn(self._ptr))

    def __repr__(self) -> str:
        if self._ptr is None:
            return "PartStockHistoryEntry(<freed>)"
        return f"PartStockHistoryEntry(sensor={self.sensor_sn!r}, q={self.quantity}, ts={self.timestamp})"


class PartStockHistory(OpaquePointer):
    """Wraps ``struct PartStockHistory**``.

    Returned by :meth:`DataCache.get_stock_history`. Contains the part
    and a sequence of stock change entries.
    """

    def _free(self) -> None:
        lib.free_stock_history(self._ptr)

    def get_part(self):
        """Return the Part associated with this history.

        The returned :class:`Part` is a new allocation (``owned=True``).
        """
        from .part import Part

        self._check_alive()
        ptr = lib.stock_history_get_part(self._ptr)
        if ptr == ffi.NULL:
            return None
        return Part(ptr, owned=True)

    @property
    def entry_count(self) -> int:
        self._check_alive()
        return int(lib.stock_history_get_entry_count(self._ptr))

    def get_entry(self, index: int) -> PartStockHistoryEntry:
        """Get a stock history entry by index.

        The returned entry is a new allocation (``owned=True``).
        """
        self._check_alive()
        ptr = lib.stock_history_get_entry(self._ptr, index)
        return PartStockHistoryEntry(ptr, owned=True)

    def entries(self) -> list[PartStockHistoryEntry]:
        """Return all entries as a list."""
        return [self.get_entry(i) for i in range(self.entry_count)]

    def __repr__(self) -> str:
        if self._ptr is None:
            return "PartStockHistory(<freed>)"
        return f"PartStockHistory(entries={self.entry_count})"
