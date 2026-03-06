# Copyright 2024 Slant Tech
# SPDX-License-Identifier: GPL-3.0-only
"""Distributor types: Distributor, FieldMap, DiscoveryResult."""

from __future__ import annotations

from ._base import OpaquePointer
from ._ffi import ffi, lib
from ._memory import string_from_ffi, string_to_ffi, string_vec_from_ffi


class Distributor(OpaquePointer):
    """Wraps ``struct Distributor**``."""

    def _free(self) -> None:
        lib.free_distributor(self._ptr)

    @property
    def id(self) -> int:
        self._check_alive()
        return int(lib.distributor_get_id(self._ptr))

    @property
    def name(self) -> str | None:
        self._check_alive()
        return string_from_ffi(lib.distributor_get_name(self._ptr))

    @property
    def plugin(self) -> str | None:
        self._check_alive()
        return string_from_ffi(lib.distributor_get_plugin(self._ptr))

    @property
    def plugin_enabled(self) -> bool:
        self._check_alive()
        return bool(lib.distributor_get_plugin_enabled(self._ptr))

    @property
    def last_synced(self) -> str | None:
        self._check_alive()
        return string_from_ffi(lib.distributor_get_last_synced(self._ptr))

    @property
    def part_types(self) -> list[str]:
        self._check_alive()
        out = ffi.new("char***")
        length = lib.distributor_get_part_types(self._ptr, out)
        return string_vec_from_ffi(out, length)

    def __repr__(self) -> str:
        if self._ptr is None:
            return "Distributor(<freed>)"
        return f"Distributor(id={self.id}, name={self.name!r})"


class FieldMap(OpaquePointer):
    """Wraps ``struct FieldMap**``."""

    def _free(self) -> None:
        lib.free_field_map(self._ptr)

    @property
    def dist_id(self) -> int:
        self._check_alive()
        return int(lib.field_map_get_dist_id(self._ptr))

    @property
    def dist_name(self) -> str | None:
        self._check_alive()
        return string_from_ffi(lib.field_map_get_dist_name(self._ptr))

    @property
    def ptype_id(self) -> int:
        self._check_alive()
        return int(lib.field_map_get_ptype_id(self._ptr))

    @property
    def ptype_name(self) -> str | None:
        self._check_alive()
        return string_from_ffi(lib.field_map_get_ptype_name(self._ptr))

    @property
    def dist_field_name(self) -> str | None:
        self._check_alive()
        return string_from_ffi(lib.field_map_get_dist_field_name(self._ptr))

    @property
    def wc_field_name(self) -> str | None:
        self._check_alive()
        return string_from_ffi(lib.field_map_get_wc_field_name(self._ptr))

    def __repr__(self) -> str:
        if self._ptr is None:
            return "FieldMap(<freed>)"
        return f"FieldMap(dist={self.dist_name!r}, ptype={self.ptype_name!r}, {self.dist_field_name!r}->{self.wc_field_name!r})"


class DiscoveryResult(OpaquePointer):
    """Wraps ``struct DiscoveryResult**``."""

    def _free(self) -> None:
        lib.free_discovery_result(self._ptr)

    @property
    def ptype_name(self) -> str | None:
        self._check_alive()
        return string_from_ffi(lib.discovery_result_get_ptype_name(self._ptr))

    @property
    def ptype_id(self) -> int:
        self._check_alive()
        return int(lib.discovery_result_get_ptype_id(self._ptr))

    def dist_fields(self) -> list[str]:
        self._check_alive()
        out = ffi.new("char***")
        length = lib.discovery_result_get_dist_fields(self._ptr, out)
        return string_vec_from_ffi(out, length)

    def wc_fields(self) -> list[str]:
        self._check_alive()
        out = ffi.new("char***")
        length = lib.discovery_result_get_wc_fields(self._ptr, out)
        return string_vec_from_ffi(out, length)

    def get_mapping(self, dist_field: str) -> str | None:
        self._check_alive()
        return string_from_ffi(lib.discovery_result_get_mapping(self._ptr, string_to_ffi(dist_field)))

    @property
    def mapping_count(self) -> int:
        self._check_alive()
        return int(lib.discovery_result_get_mapping_count(self._ptr))

    def __repr__(self) -> str:
        if self._ptr is None:
            return "DiscoveryResult(<freed>)"
        return f"DiscoveryResult(ptype={self.ptype_name!r}, mappings={self.mapping_count})"
