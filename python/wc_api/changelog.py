# Copyright 2024 Slant Tech
# SPDX-License-Identifier: GPL-3.0-only
"""ChangeLogEntry wrapper."""

from __future__ import annotations

from ._base import OpaquePointer
from ._ffi import lib
from ._memory import string_from_ffi


class ChangeLogEntry(OpaquePointer):
    """Wraps ``struct ChangeLogEntry**`` (read-only, returned by cache)."""

    def _free(self) -> None:
        lib.free_changelog_entry(self._ptr)

    @property
    def entity_type(self) -> int:
        """Entity type as i32 (0=Parts … 13=Distributorparts), -1 on null."""
        self._check_alive()
        return int(lib.changelog_entry_get_entity_type(self._ptr))

    @property
    def change_type(self) -> int:
        """Change type as i32 (0=Insert, 1=Update, 2=Delete), -1 on null."""
        self._check_alive()
        return int(lib.changelog_entry_get_change_type(self._ptr))

    @property
    def changed_at(self) -> int:
        """Unix epoch seconds of the change, 0 on null."""
        self._check_alive()
        return int(lib.changelog_entry_get_changed_at(self._ptr))

    @property
    def entity_data(self) -> str | None:
        """Entity data as a JSON string."""
        self._check_alive()
        return string_from_ffi(lib.changelog_entry_get_entity_data(self._ptr))

    def __repr__(self) -> str:
        if self._ptr is None:
            return "ChangeLogEntry(<freed>)"
        return f"ChangeLogEntry(entity={self.entity_type}, change={self.change_type})"
