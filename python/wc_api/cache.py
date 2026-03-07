# Copyright 2024 Slant Tech
# SPDX-License-Identifier: GPL-3.0-only
"""DataCache wrapper — the central API for interacting with warecache."""

from __future__ import annotations

from typing import Optional

from ._base import OpaquePointer
from ._ffi import ffi, lib
from ._memory import string_from_ffi, string_to_ffi, string_vec_from_ffi, u64_vec_from_ffi
from ._types import ConfigFfi, Lifecycle
from .bom import Bom
from .container import Container
from .exceptions import WarecacheAPIError, WarecacheAuthError, WarecacheNotFoundError
from .item import Item
from .part import Part
from .prj import Prj
from .distributor import Distributor, DiscoveryResult, FieldMap
from .production import OrderSource, ProducedProject, ProductionOrder
from .sensor import Sensor
from .api_token import ApiTokenRequest, ApiTokenResponse, ApiTokenInfo
from .stock_history import PartStockHistory


class DataCache(OpaquePointer):
    """Wraps ``struct DataCache**`` — the main entry point.

    Example::

        cfg = ConfigFfi(base_url="192.168.1.100", port=8118)
        with DataCache(config=cfg) as cache:
            cache.init()
            cache.login("admin", "password")
            cache.update_local()
            for name in cache.part_type_names():
                print(name)
    """

    def __init__(
        self,
        ptr: object = None,
        *,
        owned: bool = True,
        config: ConfigFfi | None = None,
        max_prjs: int = 128,
        max_boms: int = 128,
        max_ptypes: int = 128,
    ) -> None:
        if ptr is None:
            if config is None:
                config = ConfigFfi()
            # Keep both the dataclass (holds char[] refs) and the cffi struct alive
            self._cfg_obj = config
            self._cfg_ref = config.to_ffi()
            ptr = lib.new_cache(self._cfg_ref, max_prjs, max_boms, max_ptypes)
        super().__init__(ptr, owned=owned)

    def _free(self) -> None:
        lib.free_cache(self._ptr)

    # ========================================================================
    # Initialization & auth
    # ========================================================================

    def init(self) -> None:
        self._check_alive()
        if not lib.init_cache(self._ptr):
            raise WarecacheAPIError("Failed to initialize cache")

    def login(self, user: str, password: str) -> None:
        self._check_alive()
        if not lib.cache_login(self._ptr, string_to_ffi(user), string_to_ffi(password)):
            raise WarecacheAuthError("Login failed")

    def login_token(self, token: str) -> None:
        self._check_alive()
        if not lib.cache_login_token(self._ptr, string_to_ffi(token)):
            raise WarecacheAuthError("API token login failed")

    @property
    def is_token_expired(self) -> bool:
        self._check_alive()
        return bool(lib.cache_is_token_expired(self._ptr))

    @property
    def token_remaining_seconds(self) -> int:
        self._check_alive()
        return int(lib.cache_get_token_remaining_seconds(self._ptr))

    @property
    def last_updated(self) -> int:
        self._check_alive()
        return int(lib.cache_get_last_updated(self._ptr))

    @property
    def status(self) -> bool:
        self._check_alive()
        return bool(lib.cache_get_status(self._ptr))

    def update_config(self, config: ConfigFfi) -> None:
        self._check_alive()
        self._cfg_obj = config
        self._cfg_ref = config.to_ffi()
        if not lib.cache_update_cfg(self._ptr, self._cfg_ref):
            raise WarecacheAPIError("Failed to update config")

    def get_config(self) -> ConfigFfi | None:
        self._check_alive()
        ptr = lib.cache_get_config(self._ptr)
        return ConfigFfi.from_ffi(ptr)

    def clear(self) -> None:
        self._check_alive()
        if not lib.cache_clear(self._ptr):
            raise WarecacheAPIError("Failed to clear cache")

    def mark_clear(self) -> None:
        self._check_alive()
        if not lib.cache_mark_clear(self._ptr):
            raise WarecacheAPIError("Failed to mark cache for clearing")

    # ========================================================================
    # API Tokens
    # ========================================================================

    def create_api_token(self, request: ApiTokenRequest) -> ApiTokenResponse:
        self._check_alive()
        ptr = lib.cache_create_api_token(self._ptr, request.raw)
        if ptr == ffi.NULL:
            raise WarecacheAPIError("Failed to create API token")
        return ApiTokenResponse(ptr, owned=True)

    def list_api_tokens(self) -> list[ApiTokenInfo]:
        self._check_alive()
        out = ffi.new("struct ApiTokenInfo ****")
        length = lib.cache_list_api_tokens(self._ptr, out)
        if length == 0:
            return []
        result = []
        for i in range(length):
            result.append(ApiTokenInfo(out[0][i], owned=True))
        return result

    def revoke_api_token(self, label: str) -> None:
        self._check_alive()
        if not lib.cache_revoke_api_token(self._ptr, string_to_ffi(label)):
            raise WarecacheAPIError(f"Failed to revoke API token '{label}'")

    # ========================================================================
    # Part types
    # ========================================================================

    def part_type_names(self) -> list[str]:
        self._check_alive()
        out = ffi.new("char***")
        length = lib.cache_get_part_type_names(self._ptr, out)
        return string_vec_from_ffi(out, length)

    def add_part_type(self, name: str, max_parts: int = 1024, info_keys: list[str] | None = None) -> None:
        self._check_alive()
        if info_keys:
            c_keys = [string_to_ffi(k) for k in info_keys]
            arr = ffi.new("const char*[]", c_keys)
            ok = lib.cache_add_part_type(self._ptr, string_to_ffi(name), max_parts, arr, len(c_keys))
        else:
            ok = lib.cache_add_part_type(self._ptr, string_to_ffi(name), max_parts, ffi.NULL, 0)
        if not ok:
            raise WarecacheAPIError(f"Failed to add part type '{name}'")

    def remove_part_type(self, name: str) -> None:
        self._check_alive()
        if not lib.cache_rm_part_type(self._ptr, string_to_ffi(name)):
            raise WarecacheAPIError(f"Failed to remove part type '{name}'")

    @property
    def part_type_count(self) -> int:
        self._check_alive()
        return int(lib.cache_part_type_len(self._ptr))

    def part_type_parts_count(self, name: str) -> int:
        self._check_alive()
        return int(lib.cache_part_type_parts_len(self._ptr, string_to_ffi(name)))

    def part_type_info_keys(self, name: str) -> list[str]:
        self._check_alive()
        out = ffi.new("char***")
        length = lib.cache_get_part_type_info_keys(self._ptr, string_to_ffi(name), out)
        return string_vec_from_ffi(out, length)

    def part_type_id(self, name: str) -> int:
        self._check_alive()
        return int(lib.cache_get_part_type_id(self._ptr, string_to_ffi(name)))

    def part_type_parent_id(self, name: str) -> int:
        """Get the parent_id for a part type. Returns -1 if not found or no parent."""
        self._check_alive()
        return int(lib.cache_get_part_type_parent_id(self._ptr, string_to_ffi(name)))

    # ========================================================================
    # Parts CRUD
    # ========================================================================

    def get_part_ipns(self, ptype: str) -> list[int]:
        self._check_alive()
        ipns = ffi.new("uint64_t**")
        length = lib.cache_get_part_ipns(self._ptr, string_to_ffi(ptype), ipns)
        return u64_vec_from_ffi(ipns[0], length)

    def get_all_parts(self, ptype: str) -> list[Part]:
        self._check_alive()
        parts = ffi.new("struct Part****")
        length = lib.cache_ptype_get_all_parts(self._ptr, string_to_ffi(ptype), parts)
        if length == 0:
            return []
        result = []
        arr = parts[0]
        for i in range(length):
            result.append(Part(arr[i], owned=False))
        return result

    def get_part_mpns(self, ptype: str) -> list[str]:
        self._check_alive()
        out = ffi.new("char***")
        length = lib.cache_get_part_mpns(self._ptr, string_to_ffi(ptype), out)
        return string_vec_from_ffi(out, length)

    def add_part(self, ptype: str, part: Part) -> int:
        self._check_alive()
        ipn = int(lib.cache_add_part(self._ptr, string_to_ffi(ptype), part.raw))
        return ipn

    def remove_part(self, ptype: str, ipn: int) -> None:
        self._check_alive()
        if not lib.cache_rm_part(self._ptr, string_to_ffi(ptype), ipn):
            raise WarecacheNotFoundError(f"Part {ptype}/{ipn} not found")

    def get_part(self, ptype: str, ipn: int) -> Part:
        self._check_alive()
        ptr = lib.cache_get_part(self._ptr, string_to_ffi(ptype), ipn)
        if ptr == ffi.NULL:
            raise WarecacheNotFoundError(f"Part {ptype}/{ipn} not found")
        return Part(ptr, owned=False)

    def edit_part(self, ptype: str, part: Part) -> int:
        self._check_alive()
        return int(lib.cache_edit_part(self._ptr, string_to_ffi(ptype), part.raw))

    def get_part_from_mpn(self, ptype: str, mpn: str) -> Part:
        self._check_alive()
        ptr = lib.cache_get_part_from_mpn(self._ptr, string_to_ffi(ptype), string_to_ffi(mpn))
        if ptr == ffi.NULL:
            raise WarecacheNotFoundError(f"Part {ptype}/{mpn} not found")
        return Part(ptr, owned=False)

    # ========================================================================
    # BOMs CRUD
    # ========================================================================

    def get_bom_ipns(self) -> list[int]:
        self._check_alive()
        ipns = ffi.new("uint64_t**")
        length = lib.cache_get_bom_ipns(self._ptr, ipns)
        return u64_vec_from_ffi(ipns[0], length)

    def add_bom(self, bom: Bom) -> int:
        self._check_alive()
        return int(lib.cache_add_bom(self._ptr, bom.raw))

    def remove_bom(self, ipn: int) -> None:
        self._check_alive()
        if not lib.cache_rm_bom(self._ptr, ipn):
            raise WarecacheNotFoundError(f"Bom {ipn} not found")

    def get_bom(self, ipn: int) -> Bom:
        self._check_alive()
        ptr = lib.cache_get_bom(self._ptr, ipn)
        if ptr == ffi.NULL:
            raise WarecacheNotFoundError(f"Bom {ipn} not found")
        return Bom(ptr, owned=False)

    @property
    def bom_count(self) -> int:
        self._check_alive()
        return int(lib.cache_bom_len(self._ptr))

    # ========================================================================
    # Projects CRUD
    # ========================================================================

    def get_prj_ipns(self) -> list[int]:
        self._check_alive()
        ipns = ffi.new("uint64_t**")
        length = lib.cache_get_prj_ipns(self._ptr, ipns)
        return u64_vec_from_ffi(ipns[0], length)

    def get_all_prj_names(self) -> list[str]:
        self._check_alive()
        out = ffi.new("char***")
        length = lib.cache_get_all_prj_names(self._ptr, out)
        return string_vec_from_ffi(out, length)

    def get_inv_names(self) -> list[str]:
        self._check_alive()
        out = ffi.new("char***")
        length = lib.cache_get_inv_names(self._ptr, out)
        return string_vec_from_ffi(out, length)

    def add_prj(self, prj: Prj) -> None:
        self._check_alive()
        if not lib.cache_add_prj(self._ptr, prj.raw):
            raise WarecacheAPIError("Failed to add project")

    def edit_prj(self, prj: Prj) -> None:
        self._check_alive()
        if not lib.cache_edit_prj(self._ptr, prj.raw):
            raise WarecacheAPIError("Failed to edit project")

    def prj_add_version(self, prj: Prj, version: str) -> None:
        self._check_alive()
        if not lib.cache_prj_add_version(self._ptr, prj.raw, string_to_ffi(version)):
            raise WarecacheAPIError(f"Failed to add project version '{version}'")

    def get_all_toplevel_prj(self) -> list[Prj]:
        self._check_alive()
        prjs = ffi.new("struct Prj****")
        length = lib.cache_get_all_toplevel_prj(self._ptr, prjs)
        if length == 0:
            return []
        result = []
        for i in range(length):
            result.append(Prj(prjs[0][i], owned=False))
        # Don't free the vec — cache owns it
        return result

    def get_all_toplevel_prj_ipns(self) -> list[int]:
        self._check_alive()
        ipns = ffi.new("uint64_t**")
        length = lib.cache_get_all_toplevel_prj_ipns(self._ptr, ipns)
        if length == 0:
            return []
        arr = ipns[0]
        result = [int(arr[i]) for i in range(length)]
        lib.free_u64_vec(arr, length)
        return result

    def remove_prj(self, ipn: int) -> None:
        self._check_alive()
        if not lib.cache_rm_prj(self._ptr, ipn):
            raise WarecacheNotFoundError(f"Project {ipn} not found")

    def get_prj(self, ipn: int) -> Prj:
        self._check_alive()
        ptr = lib.cache_get_prj(self._ptr, ipn)
        if ptr == ffi.NULL:
            raise WarecacheNotFoundError(f"Project {ipn} not found")
        return Prj(ptr, owned=False)

    @property
    def prj_count(self) -> int:
        self._check_alive()
        return int(lib.cache_prj_len(self._ptr))

    # ========================================================================
    # Selection state
    # ========================================================================

    def unselect_all(self) -> None:
        self._check_alive()
        lib.cache_unselect_all(self._ptr)

    def select_part_type(self, ptype: str) -> None:
        self._check_alive()
        lib.cache_select_part_type(self._ptr, string_to_ffi(ptype))

    def unselect_part_type(self) -> None:
        self._check_alive()
        lib.cache_unselect_part_type(self._ptr)

    def select_part(self, ptype: str, ipn: int) -> None:
        self._check_alive()
        lib.cache_select_part(self._ptr, string_to_ffi(ptype), ipn)

    def unselect_part(self) -> None:
        self._check_alive()
        lib.cache_unselect_part(self._ptr)

    def is_selected_part_type(self, ptype: str) -> bool:
        self._check_alive()
        return bool(lib.cache_is_selected_part_type(self._ptr, string_to_ffi(ptype)))

    def is_selected_part(self, ptype: str, ipn: int) -> bool:
        self._check_alive()
        return bool(lib.cache_is_selected_part(self._ptr, string_to_ffi(ptype), ipn))

    def get_selected_part(self) -> Part | None:
        self._check_alive()
        ptr = lib.cache_get_selected_part(self._ptr)
        if ptr == ffi.NULL:
            return None
        return Part(ptr, owned=False)

    def get_selected_part_type(self) -> str | None:
        self._check_alive()
        return string_from_ffi(lib.cache_get_selected_part_type(self._ptr))

    def select_bom(self, ipn: int) -> None:
        self._check_alive()
        lib.cache_select_bom(self._ptr, ipn)

    def unselect_bom(self) -> None:
        self._check_alive()
        lib.cache_unselect_bom(self._ptr)

    def is_selected_bom(self, ipn: int) -> bool:
        self._check_alive()
        return bool(lib.cache_is_selected_bom(self._ptr, ipn))

    def get_selected_bom(self) -> Bom | None:
        self._check_alive()
        ptr = lib.cache_get_selected_bom(self._ptr)
        if ptr == ffi.NULL:
            return None
        return Bom(ptr, owned=False)

    def select_prj(self, ipn: int) -> None:
        self._check_alive()
        lib.cache_select_prj(self._ptr, ipn)

    def unselect_prj(self) -> None:
        self._check_alive()
        lib.cache_unselect_prj(self._ptr)

    def is_selected_prj(self, ipn: int) -> bool:
        self._check_alive()
        return bool(lib.cache_is_selected_prj(self._ptr, ipn))

    def get_selected_prj(self) -> Prj | None:
        self._check_alive()
        ptr = lib.cache_get_selected_prj(self._ptr)
        if ptr == ffi.NULL:
            return None
        return Prj(ptr, owned=False)

    # ========================================================================
    # Search
    # ========================================================================

    def search_part_mpn(self, ptype: str, query: str) -> list[Part]:
        self._check_alive()
        parts = ffi.new("struct Part****")
        length = lib.cache_search_ptype_part_mpn(self._ptr, string_to_ffi(ptype), string_to_ffi(query), parts)
        if length == 0:
            return []
        return [Part(parts[0][i], owned=False) for i in range(length)]

    def search_all_part_mpn(self, query: str) -> list[Part]:
        """Search for parts by MPN across all part types."""
        self._check_alive()
        parts = ffi.new("struct Part****")
        length = lib.cache_search_all_part_mpn(self._ptr, string_to_ffi(query), parts)
        if length == 0:
            return []
        return [Part(parts[0][i], owned=False) for i in range(length)]

    def search_parts_by_mpn(self, mpn: str) -> list[Part]:
        """Search parts by MPN via the server search endpoint."""
        self._check_alive()
        parts = ffi.new("struct Part****")
        length = lib.cache_search_parts_by_mpn(self._ptr, string_to_ffi(mpn), parts)
        if length == 0:
            return []
        return [Part(parts[0][i], owned=True) for i in range(length)]

    def search_ptype(self, query: str) -> list[str]:
        self._check_alive()
        out = ffi.new("char***")
        length = lib.cache_search_ptype(self._ptr, string_to_ffi(query), out)
        return string_vec_from_ffi(out, length)

    def search_project_name(self, query: str) -> list[str]:
        self._check_alive()
        out = ffi.new("char***")
        length = lib.cache_search_project_name(self._ptr, string_to_ffi(query), out)
        return string_vec_from_ffi(out, length)

    def search_project_pn(self, query: str) -> list[str]:
        self._check_alive()
        out = ffi.new("char***")
        length = lib.cache_search_project_pn(self._ptr, string_to_ffi(query), out)
        return string_vec_from_ffi(out, length)

    def get_prj_ipn_from_name(self, name: str) -> int:
        self._check_alive()
        return int(lib.cache_get_prj_ipn_from_name(self._ptr, string_to_ffi(name)))

    def search_bom_name(self, query: str) -> list[str]:
        self._check_alive()
        out = ffi.new("char***")
        length = lib.cache_search_bom_name(self._ptr, string_to_ffi(query), out)
        return string_vec_from_ffi(out, length)

    # ========================================================================
    # BOM ↔ Project helpers
    # ========================================================================

    def get_boms_from_prj_version(self, ipn: int, version: str) -> list[Bom]:
        self._check_alive()
        boms = ffi.new("struct Bom****")
        ver = ffi.new("char[]", version.encode("utf-8"))
        length = lib.cache_get_boms_from_prjver(self._ptr, ipn, ver, boms)
        if length == 0:
            return []
        return [Bom(boms[0][i], owned=False) for i in range(length)]

    def get_bom_names_for_prj_version(self, ipn: int, version: str) -> list[str]:
        self._check_alive()
        out = ffi.new("char***")
        ver = ffi.new("char[]", version.encode("utf-8"))
        length = lib.cache_get_bom_names_for_prj_version(self._ptr, ipn, ver, out)
        return string_vec_from_ffi(out, length)

    def get_bom_from_prj_version(self, ipn: int, version: str, name: str) -> Bom:
        self._check_alive()
        ver = ffi.new("char[]", version.encode("utf-8"))
        ptr = lib.cache_get_bom_from_prj_version(self._ptr, ipn, ver, string_to_ffi(name))
        if ptr == ffi.NULL:
            raise WarecacheNotFoundError(f"Bom '{name}' not found for prj {ipn} version {version}")
        return Bom(ptr, owned=False)

    def get_parts_from_bom_version(self, ipn: int, version: str) -> list[Part]:
        self._check_alive()
        parts = ffi.new("struct Part****")
        length = lib.cache_get_parts_from_bom_version(self._ptr, ipn, string_to_ffi(version), parts)
        if length == 0:
            return []
        return [Part(parts[0][i], owned=False) for i in range(length)]

    def bom_line_to_part(self, item: Item) -> Part:
        self._check_alive()
        ptr = lib.cache_bom_line_to_part(self._ptr, item.raw)
        if ptr == ffi.NULL:
            raise WarecacheNotFoundError("Could not resolve BOM line item to part")
        return Part(ptr, owned=False)

    # ========================================================================
    # Sync / update
    # ========================================================================

    def update_local(self) -> None:
        self._check_alive()
        lib.cache_update_local(self._ptr)

    def update_inv(self) -> None:
        self._check_alive()
        lib.cache_update_inv(self._ptr)

    def update_parts(self) -> None:
        self._check_alive()
        lib.cache_update_parts(self._ptr)

    def update_prjs(self) -> None:
        self._check_alive()
        lib.cache_update_prjs(self._ptr)

    def check_sync_needed(self) -> bool:
        self._check_alive()
        return bool(lib.cache_check_sync_needed(self._ptr))

    def sync_incremental(self) -> bool:
        self._check_alive()
        return bool(lib.cache_sync_incremental(self._ptr))

    @property
    def last_sync_time(self) -> int:
        self._check_alive()
        return int(lib.cache_get_last_sync_time(self._ptr))

    # ========================================================================
    # Stock history
    # ========================================================================

    def get_stock_history(self, ptype: str, ipn: int) -> PartStockHistory:
        """Fetch stock history for a part from the server."""
        self._check_alive()
        ptr = lib.cache_get_stock_history(self._ptr, string_to_ffi(ptype), ipn)
        if ptr == ffi.NULL:
            raise WarecacheNotFoundError(f"Stock history for {ptype}/{ipn} not found")
        return PartStockHistory(ptr, owned=True)

    # ========================================================================
    # Containers
    # ========================================================================

    def get_container(self, ipn: int) -> Container:
        self._check_alive()
        ptr = lib.cache_get_container(self._ptr, ipn)
        if ptr == ffi.NULL:
            raise WarecacheNotFoundError(f"Container {ipn} not found")
        return Container(ptr, owned=False)

    def get_container_ipns(self) -> list[int]:
        self._check_alive()
        ipns = ffi.new("uint64_t**")
        length = lib.cache_get_container_ipns(self._ptr, ipns)
        return u64_vec_from_ffi(ipns[0], length)

    def get_container_serials(self) -> list[str]:
        self._check_alive()
        out = ffi.new("char***")
        length = lib.cache_get_container_serials(self._ptr, out)
        return string_vec_from_ffi(out, length)

    def get_all_containers(self) -> list[Container]:
        self._check_alive()
        out = ffi.new("struct Container****")
        length = lib.cache_get_all_containers(self._ptr, out)
        if length == 0:
            return []
        return [Container(out[0][i], owned=False) for i in range(length)]

    @property
    def container_count(self) -> int:
        self._check_alive()
        return int(lib.cache_get_num_container(self._ptr))

    def select_container(self, ipn: int) -> None:
        self._check_alive()
        lib.cache_select_container(self._ptr, ipn)

    def unselect_container(self) -> None:
        self._check_alive()
        lib.cache_unselect_container(self._ptr)

    def get_selected_container(self) -> Container | None:
        self._check_alive()
        ptr = lib.cache_get_selected_container(self._ptr)
        if ptr == ffi.NULL:
            return None
        return Container(ptr, owned=False)

    def is_selected_container(self, ipn: int) -> bool:
        self._check_alive()
        return bool(lib.cache_is_selected_container(self._ptr, ipn))

    # ========================================================================
    # Sensors
    # ========================================================================

    def get_all_sensors(self) -> list[Sensor]:
        self._check_alive()
        out = ffi.new("struct Sensor****")
        length = lib.cache_get_all_sensors(self._ptr, out)
        if length == 0:
            return []
        return [Sensor(out[0][i], owned=False) for i in range(length)]

    @property
    def sensor_count(self) -> int:
        self._check_alive()
        return int(lib.cache_get_num_sensor(self._ptr))

    def container_get_sensor(self, container_ipn: int, x: int, y: int) -> Sensor:
        self._check_alive()
        ptr = lib.cache_container_get_sensor(self._ptr, container_ipn, x, y)
        if ptr == ffi.NULL:
            raise WarecacheNotFoundError(f"Sensor at ({x},{y}) in container {container_ipn} not found")
        return Sensor(ptr, owned=False)

    def container_get_all_sensors(self, container_ipn: int) -> list[Sensor]:
        self._check_alive()
        out = ffi.new("struct Sensor****")
        length = lib.cache_container_get_all_sensors(self._ptr, container_ipn, out)
        if length == 0:
            return []
        return [Sensor(out[0][i], owned=False) for i in range(length)]

    def get_sensor(self, serial: str) -> Sensor:
        self._check_alive()
        sn = ffi.new("char[]", serial.encode("utf-8"))
        ptr = lib.cache_get_sensor(self._ptr, sn)
        if ptr == ffi.NULL:
            raise WarecacheNotFoundError(f"Sensor '{serial}' not found")
        return Sensor(ptr, owned=False)

    def select_sensor(self, serial: str) -> None:
        self._check_alive()
        sn = ffi.new("char[]", serial.encode("utf-8"))
        lib.cache_select_sensor(self._ptr, sn)

    def unselect_sensor(self) -> None:
        self._check_alive()
        lib.cache_unselect_sensor(self._ptr)

    def get_selected_sensor(self) -> Sensor | None:
        self._check_alive()
        ptr = lib.cache_get_selected_sensor(self._ptr)
        if ptr == ffi.NULL:
            return None
        return Sensor(ptr, owned=False)

    def is_selected_sensor(self, ipn: int) -> bool:
        self._check_alive()
        return bool(lib.cache_is_selected_sensor(self._ptr, ipn))

    def sensor_register_part(self, serial: str, ptype: str, part_ipn: int, quantity: int) -> None:
        self._check_alive()
        sn = ffi.new("char[]", serial.encode("utf-8"))
        if not lib.cache_sensor_register_part(self._ptr, sn, string_to_ffi(ptype), part_ipn, quantity):
            raise WarecacheAPIError(f"Failed to register part on sensor '{serial}'")

    def sensor_unregister_part(self, serial: str) -> None:
        self._check_alive()
        sn = ffi.new("char[]", serial.encode("utf-8"))
        if not lib.cache_sensor_unregister_part(self._ptr, sn):
            raise WarecacheAPIError(f"Failed to unregister part from sensor '{serial}'")

    def sensor_reset(self, serial: str) -> None:
        self._check_alive()
        sn = ffi.new("char[]", serial.encode("utf-8"))
        if not lib.cache_sensor_reset(self._ptr, sn):
            raise WarecacheAPIError(f"Failed to reset sensor '{serial}'")

    def sensor_get_part(self, serial: str) -> Part | None:
        self._check_alive()
        sn = ffi.new("char*[]", [ffi.new("char[]", serial.encode("utf-8"))])
        ptr = lib.cache_sensor_get_part(self._ptr, sn)
        if ptr == ffi.NULL:
            return None
        return Part(ptr, owned=False)

    def part_get_all_sensors(self, ptype: str, ipn: int) -> list[Sensor]:
        self._check_alive()
        out = ffi.new("struct Sensor****")
        pt = ffi.new("char[]", ptype.encode("utf-8"))
        length = lib.cache_part_get_all_sensor(self._ptr, pt, ipn, out)
        if length == 0:
            return []
        return [Sensor(out[0][i], owned=False) for i in range(length)]

    def part_get_all_sensor_quantity(self, ptype: str, ipn: int) -> int:
        self._check_alive()
        q = ffi.new("uint64_t*")
        pt = ffi.new("char[]", ptype.encode("utf-8"))
        if not lib.cache_get_part_all_sensor_quantity(self._ptr, pt, ipn, q):
            raise WarecacheAPIError("Failed to get sensor quantity for part")
        return int(q[0])

    def container_new_cert(self, container: Container) -> tuple[str | None, str | None]:
        """Generate a new certificate for a container. Returns (cert, privkey)."""
        self._check_alive()
        cert = ffi.new("char**")
        privkey = ffi.new("char**")
        if not lib.container_new_cert(self._ptr, container.raw, cert, privkey):
            raise WarecacheAPIError("Failed to create container certificate")
        return string_from_ffi(cert, outparam=True), string_from_ffi(privkey, outparam=True)

    def delete_container(self, sn: str) -> None:
        self._check_alive()
        if not lib.cache_delete_container(self._ptr, string_to_ffi(sn)):
            raise WarecacheAPIError(f"Failed to delete container '{sn}'")

    def edit_container(self, sn: str, location: str | None = None) -> Container:
        self._check_alive()
        loc = ffi.NULL if location is None else string_to_ffi(location)
        ptr = lib.cache_edit_container(self._ptr, string_to_ffi(sn), loc)
        if ptr == ffi.NULL:
            raise WarecacheAPIError(f"Failed to edit container '{sn}'")
        return Container(ptr, owned=True)

    # ========================================================================
    # Persistence
    # ========================================================================

    def dump_to_file(self, filepath: str) -> None:
        self._check_alive()
        if not lib.cache_dump_to_file(self._ptr, string_to_ffi(filepath)):
            raise WarecacheAPIError(f"Failed to dump cache to '{filepath}'")

    def load_from_file(self, filepath: str) -> None:
        self._check_alive()
        if not lib.cache_load_from_file(self._ptr, string_to_ffi(filepath)):
            raise WarecacheAPIError(f"Failed to load cache from '{filepath}'")

    # ========================================================================
    # Import
    # ========================================================================

    def import_part_csv(self, ptype: str, filepath: str) -> None:
        self._check_alive()
        pt = ffi.new("char[]", ptype.encode("utf-8"))
        f = ffi.new("char[]", filepath.encode("utf-8"))
        if not lib.import_part_csv(self._ptr, pt, f):
            raise WarecacheAPIError(f"Failed to import part CSV '{filepath}'")

    def import_bom_csv(self, name: str, version: str, filepath: str, project_ipn: int = -1) -> int:
        """Import a BOM from CSV. Returns the BOM IPN on success, 0 on failure.

        Raises :class:`WarecacheAPIError` if the Rust side reports an error string.
        """
        self._check_alive()
        n = ffi.new("char[]", name.encode("utf-8"))
        v = ffi.new("char[]", version.encode("utf-8"))
        f = ffi.new("char[]", filepath.encode("utf-8"))
        err_out = ffi.new("char**")
        result = int(lib.import_bom_csv(self._ptr, n, v, f, project_ipn, err_out))
        if err_out[0] != ffi.NULL:
            from ._memory import string_from_ffi
            msg = string_from_ffi(err_out, outparam=True)
            raise WarecacheAPIError(f"Failed to import BOM CSV: {msg}")
        return result

    # ========================================================================
    # Analytics
    # ========================================================================

    def get_all_parts_for_prj_version(self, prj: Prj, version: str) -> list[Item]:
        self._check_alive()
        items = ffi.new("struct Item****")
        length = lib.get_all_parts_for_prjver(self._ptr, prj.raw, string_to_ffi(version), items)
        if length == 0:
            return []
        return [Item(items[0][i], owned=False) for i in range(length)]

    def get_composite_bom(self, prj: Prj, version: str) -> Bom:
        """Return a composite Bom flattening all subproject BOMs into one."""
        self._check_alive()
        ptr = lib.get_composite_bom_for_prjver(self._ptr, prj.raw, string_to_ffi(version))
        if ptr == ffi.NULL:
            raise WarecacheAPIError("Failed to build composite BOM")
        return Bom(ptr, owned=True)

    def prj_get_optimal_cost(self, prj: Prj, version: str, quantity: int) -> float:
        self._check_alive()
        return float(lib.cache_prj_get_optimal_cost(self._ptr, prj.raw, string_to_ffi(version), quantity))

    def prj_get_optimal_unit_cost(self, prj: Prj, version: str, quantity: int) -> float:
        self._check_alive()
        return float(lib.cache_prj_get_optimal_unit_cost(self._ptr, prj.raw, string_to_ffi(version), quantity))

    def prj_get_cost(self, prj: Prj, version: str, quantity: int) -> float:
        self._check_alive()
        return float(lib.cache_prj_get_cost(self._ptr, prj.raw, string_to_ffi(version), quantity))

    def prj_get_unit_cost(self, prj: Prj, version: str, quantity: int) -> float:
        self._check_alive()
        return float(lib.cache_prj_get_unit_cost(self._ptr, prj.raw, string_to_ffi(version), quantity))

    def get_prj_insufficient_stock(self, prj: Prj, version: str, quantity: int) -> list[tuple[Part, int]]:
        """Return list of (Part, needed_quantity) for parts with insufficient stock."""
        self._check_alive()
        pq_ptr = ffi.new("struct PartQuantity**")
        count = lib.get_prj_insufficient_stock(self._ptr, prj.raw, string_to_ffi(version), quantity, pq_ptr)
        if count <= 0:
            return []
        result = []
        for i in range(count):
            pq = pq_ptr[0][i]
            part = Part(pq.part, owned=False)
            result.append((part, int(pq.quantity)))
        lib.free_vec_partquantity(pq_ptr[0], count)
        return result

    def get_ptype_parts_by_lifecycle(self, ptype: str, status: Lifecycle) -> list[Part]:
        self._check_alive()
        parts = ffi.new("struct Part****")
        length = lib.get_ptype_parts_lifecycle(self._ptr, string_to_ffi(ptype), parts, int(status))
        if length == 0:
            return []
        return [Part(parts[0][i], owned=False) for i in range(length)]

    def get_prj_parts_by_lifecycle(self, prj: Prj, version: str, status: Lifecycle) -> list[Part]:
        self._check_alive()
        parts = ffi.new("struct Part****")
        count = lib.cache_get_prj_part_for_lifecycle(
            self._ptr, prj.raw, string_to_ffi(version), parts, int(status)
        )
        if count <= 0:
            return []
        return [Part(parts[0][i], owned=False) for i in range(count)]

    def get_all_prj_for_part(self, part: Part) -> list[Prj]:
        self._check_alive()
        prjs = ffi.new("struct Prj****")
        length = lib.get_all_prj_for_part(self._ptr, part.raw, prjs)
        if length == 0:
            return []
        return [Prj(prjs[0][i], owned=False) for i in range(length)]

    # ========================================================================
    # Production — Order Sources
    # ========================================================================

    def get_all_order_sources(self) -> list[OrderSource]:
        self._check_alive()
        out = ffi.new("struct OrderSource ****")
        length = lib.cache_get_all_order_sources(self._ptr, out)
        if length == 0:
            return []
        result = []
        for i in range(length):
            result.append(OrderSource(out[0][i], owned=True))
        return result

    def get_order_source(self, name: str) -> OrderSource:
        self._check_alive()
        ptr = lib.cache_get_order_source(self._ptr, string_to_ffi(name))
        if ptr == ffi.NULL:
            raise WarecacheNotFoundError(f"Order source '{name}' not found")
        return OrderSource(ptr, owned=True)

    def create_order_source(self, name: str, contact_info: str | None = None) -> None:
        self._check_alive()
        ci = ffi.NULL if contact_info is None else string_to_ffi(contact_info)
        if not lib.cache_create_order_source(self._ptr, string_to_ffi(name), ci):
            raise WarecacheAPIError(f"Failed to create order source '{name}'")

    def delete_order_source(self, name: str) -> None:
        self._check_alive()
        if not lib.cache_delete_order_source(self._ptr, string_to_ffi(name)):
            raise WarecacheAPIError(f"Failed to delete order source '{name}'")

    def edit_order_source(self, name: str, new_name: str, contact_info: str | None = None) -> OrderSource:
        self._check_alive()
        ci = ffi.NULL if contact_info is None else string_to_ffi(contact_info)
        ptr = lib.cache_edit_order_source(
            self._ptr, string_to_ffi(name), string_to_ffi(new_name), ci,
        )
        if ptr == ffi.NULL:
            raise WarecacheAPIError(f"Failed to edit order source '{name}'")
        return OrderSource(ptr, owned=True)

    # ========================================================================
    # Distributors
    # ========================================================================

    def get_all_distributors(self) -> list[Distributor]:
        self._check_alive()
        out = ffi.new("struct Distributor ****")
        length = lib.cache_get_all_distributors(self._ptr, out)
        if length == 0:
            return []
        result = []
        for i in range(length):
            result.append(Distributor(out[0][i], owned=True))
        return result

    def get_distributor(self, name: str) -> Distributor:
        self._check_alive()
        ptr = lib.cache_get_distributor(self._ptr, string_to_ffi(name))
        if ptr == ffi.NULL:
            raise WarecacheNotFoundError(f"Distributor '{name}' not found")
        return Distributor(ptr, owned=True)

    def add_distributor(self, name: str, plugin: str) -> None:
        self._check_alive()
        if not lib.cache_add_distributor(self._ptr, string_to_ffi(name), string_to_ffi(plugin)):
            raise WarecacheAPIError(f"Failed to add distributor '{name}'")

    def remove_distributor(self, name: str) -> None:
        self._check_alive()
        if not lib.cache_rm_distributor(self._ptr, string_to_ffi(name)):
            raise WarecacheAPIError(f"Failed to remove distributor '{name}'")

    def edit_distributor(
        self,
        name: str,
        part_types: list[str] | None = None,
        plugin: str | None = None,
        plugin_enabled: bool | None = None,
    ) -> Distributor:
        self._check_alive()
        if part_types is not None:
            n = len(part_types)
            _refs = [string_to_ffi(pt) for pt in part_types]
            ptypes_arr = ffi.new("const char*[]", _refs)
        else:
            ptypes_arr = ffi.NULL
            n = 0
        pl = ffi.NULL if plugin is None else string_to_ffi(plugin)
        pe = -1 if plugin_enabled is None else (1 if plugin_enabled else 0)
        ptr = lib.cache_edit_distributor(
            self._ptr, string_to_ffi(name), ptypes_arr, n, pl, pe,
        )
        if ptr == ffi.NULL:
            raise WarecacheAPIError(f"Failed to edit distributor '{name}'")
        return Distributor(ptr, owned=True)

    def get_field_mappings(self, dist_name: str) -> list[FieldMap]:
        self._check_alive()
        out = ffi.new("struct FieldMap ****")
        length = lib.cache_get_field_mappings(self._ptr, string_to_ffi(dist_name), out)
        if length == 0:
            return []
        result = []
        for i in range(length):
            result.append(FieldMap(out[0][i], owned=True))
        return result

    def get_field_mappings_by_ptype(self, dist_name: str, ptype_id: int) -> list[FieldMap]:
        self._check_alive()
        out = ffi.new("struct FieldMap ****")
        length = lib.cache_get_field_mappings_by_ptype(self._ptr, string_to_ffi(dist_name), ptype_id, out)
        if length == 0:
            return []
        result = []
        for i in range(length):
            result.append(FieldMap(out[0][i], owned=True))
        return result

    def create_field_mapping(self, dist_name: str, ptype: str, dist_field: str, wc_field: str) -> None:
        self._check_alive()
        if not lib.cache_create_field_mapping(
            self._ptr,
            string_to_ffi(dist_name),
            string_to_ffi(ptype),
            string_to_ffi(dist_field),
            string_to_ffi(wc_field),
        ):
            raise WarecacheAPIError(f"Failed to create field mapping for '{dist_name}'")

    def create_field_mappings(self, dist_name: str, mappings: list[tuple[str, str, str]]) -> list[FieldMap]:
        """Create multiple field mappings. Each mapping is (ptype, dist_field, wc_field)."""
        self._check_alive()
        n = len(mappings)
        if n == 0:
            return []
        _refs: list[object] = []
        ptypes_arr = ffi.new("const char*[]", n)
        dist_fields_arr = ffi.new("const char*[]", n)
        wc_fields_arr = ffi.new("const char*[]", n)
        for i, (ptype, df, wf) in enumerate(mappings):
            p = string_to_ffi(ptype); _refs.append(p); ptypes_arr[i] = p
            d = string_to_ffi(df); _refs.append(d); dist_fields_arr[i] = d
            w = string_to_ffi(wf); _refs.append(w); wc_fields_arr[i] = w
        out = ffi.new("struct FieldMap ****")
        length = lib.cache_create_field_mappings(
            self._ptr, string_to_ffi(dist_name),
            ptypes_arr, dist_fields_arr, wc_fields_arr, n, out,
        )
        if length == 0:
            return []
        result = []
        for i in range(length):
            result.append(FieldMap(out[0][i], owned=True))
        return result

    def delete_field_mapping(self, dist_name: str, ptype: str, dist_field: str) -> None:
        self._check_alive()
        if not lib.cache_delete_field_mapping(
            self._ptr,
            string_to_ffi(dist_name),
            string_to_ffi(ptype),
            string_to_ffi(dist_field),
        ):
            raise WarecacheAPIError(f"Failed to delete field mapping for '{dist_name}'")

    def edit_field_mapping(self, dist_name: str, ptype: str, dist_field: str, wc_field: str) -> FieldMap:
        self._check_alive()
        ptr = lib.cache_edit_field_mapping(
            self._ptr,
            string_to_ffi(dist_name),
            string_to_ffi(ptype),
            string_to_ffi(dist_field),
            string_to_ffi(wc_field),
        )
        if ptr == ffi.NULL:
            raise WarecacheAPIError(f"Failed to edit field mapping for '{dist_name}'")
        return FieldMap(ptr, owned=True)

    def discover_fields(self, dist_name: str) -> list[DiscoveryResult]:
        self._check_alive()
        out = ffi.new("struct DiscoveryResult ****")
        length = lib.cache_discover_fields(self._ptr, string_to_ffi(dist_name), out)
        if length == 0:
            return []
        result = []
        for i in range(length):
            result.append(DiscoveryResult(out[0][i], owned=True))
        return result

    def trigger_sync(self, dist_name: str) -> bool:
        self._check_alive()
        return bool(lib.cache_trigger_sync(self._ptr, string_to_ffi(dist_name)))

    # ========================================================================
    # Production — Orders
    # ========================================================================

    def get_all_orders(self) -> list[ProductionOrder]:
        self._check_alive()
        out = ffi.new("struct ProductionOrder ****")
        length = lib.cache_get_all_orders(self._ptr, out)
        if length == 0:
            return []
        result = []
        for i in range(length):
            result.append(ProductionOrder(out[0][i], owned=True))
        return result

    def get_order(self, order_id: int) -> ProductionOrder:
        self._check_alive()
        ptr = lib.cache_get_order(self._ptr, order_id)
        if ptr == ffi.NULL:
            raise WarecacheNotFoundError(f"Order {order_id} not found")
        return ProductionOrder(ptr, owned=True)

    def create_order(
        self,
        requestor: str,
        lines: list[tuple[str, str, int]],
    ) -> None:
        """Create a production order.

        ``lines`` is a list of (project_mpn, project_version, quantity) tuples.
        """
        self._check_alive()
        nlines = len(lines)
        mpns = ffi.new("char*[]", [string_to_ffi(l[0]) for l in lines])
        versions = ffi.new("char*[]", [string_to_ffi(l[1]) for l in lines])
        quantities = ffi.new("int32_t[]", [l[2] for l in lines])
        if not lib.cache_create_order(
            self._ptr, string_to_ffi(requestor), mpns, versions, quantities, nlines
        ):
            raise WarecacheAPIError("Failed to create production order")

    def update_order_status(self, order_id: int, status: int) -> None:
        self._check_alive()
        if not lib.cache_update_order_status(self._ptr, order_id, status):
            raise WarecacheAPIError(f"Failed to update order {order_id} status")

    def delete_order(self, order_id: int) -> None:
        self._check_alive()
        if not lib.cache_delete_order(self._ptr, order_id):
            raise WarecacheAPIError(f"Failed to delete order {order_id}")

    def get_order_status(self, order_id: int) -> int:
        """Get the status of a production order (0=Draft..5=Cancelled, -1 on error)."""
        self._check_alive()
        return int(lib.cache_get_order_status(self._ptr, order_id))

    def update_order_lines(self, order_id: int, lines_json: str) -> None:
        """Update production order lines (Draft orders only). Accepts JSON string."""
        self._check_alive()
        if not lib.cache_update_order_lines(self._ptr, order_id, string_to_ffi(lines_json)):
            raise WarecacheAPIError(f"Failed to update order {order_id} lines")

    # ========================================================================
    # Production — Produced Projects
    # ========================================================================

    def get_all_produced(self) -> list[ProducedProject]:
        self._check_alive()
        out = ffi.new("struct ProducedProject ****")
        length = lib.cache_get_all_produced(self._ptr, out)
        if length == 0:
            return []
        result = []
        for i in range(length):
            result.append(ProducedProject(out[0][i], owned=True))
        return result

    def get_produced_for_project(self, project_mpn: str, project_version: str) -> list[ProducedProject]:
        self._check_alive()
        out = ffi.new("struct ProducedProject ****")
        length = lib.cache_get_produced_for_project(
            self._ptr, string_to_ffi(project_mpn), string_to_ffi(project_version), out
        )
        if length == 0:
            return []
        result = []
        for i in range(length):
            result.append(ProducedProject(out[0][i], owned=True))
        return result

    def create_produced(self, project_mpn: str, project_version: str, order_id: int) -> None:
        self._check_alive()
        if not lib.cache_create_produced(
            self._ptr, string_to_ffi(project_mpn), string_to_ffi(project_version), order_id
        ):
            raise WarecacheAPIError("Failed to record produced project")

    def get_orphaned_produced(self) -> list[ProducedProject]:
        """Get orphaned produced projects (completed items on cancelled orders)."""
        self._check_alive()
        out = ffi.new("struct ProducedProject ****")
        length = lib.cache_get_orphaned_produced(self._ptr, out)
        if length == 0:
            return []
        result = []
        for i in range(length):
            result.append(ProducedProject(out[0][i], owned=True))
        return result

    def reassign_produced(self, produced_id: int, new_order_id: int) -> None:
        """Reassign a completed produced project to a different order."""
        self._check_alive()
        if not lib.cache_reassign_produced(self._ptr, produced_id, new_order_id):
            raise WarecacheAPIError(f"Failed to reassign produced {produced_id}")

    # ========================================================================
    # Batch "get many"
    # ========================================================================

    def get_many_parts(self, ids: list[tuple[str, int]]) -> tuple[list[Part], list[tuple[str, int]]]:
        """Batch-fetch parts by (ptype, ipn) pairs.

        Returns ``(found, missing)`` where *found* is a list of :class:`Part`
        and *missing* is a list of ``(ptype, ipn)`` tuples not found.
        """
        self._check_alive()
        n = len(ids)
        if n == 0:
            return [], []
        ffi_ids = ffi.new("struct PartIdFfi[]", n)
        # Keep refs alive so cffi doesn't GC the char[] buffers
        _refs = []
        for i, (ptype, ipn) in enumerate(ids):
            buf = ffi.new("char[]", ptype.encode("utf-8"))
            _refs.append(buf)
            ffi_ids[i].ptype = buf
            ffi_ids[i].ipn = ipn
        found_out = ffi.new("struct Part ****")
        missing_out = ffi.new("struct PartIdFfi **")
        missing_len = ffi.new("uintptr_t *")
        found_count = lib.cache_get_many_parts(self._ptr, ffi_ids, n, found_out, missing_out, missing_len)
        found = []
        for i in range(found_count):
            found.append(Part(found_out[0][i], owned=True))
        missing = []
        m_len = int(missing_len[0])
        for i in range(m_len):
            pt = ffi.string(missing_out[0][i].ptype).decode("utf-8")
            missing.append((pt, int(missing_out[0][i].ipn)))
        if m_len > 0:
            lib.free_part_id_vec(missing_out[0], m_len)
        return found, missing

    def get_many_prjs(self, ipns: list[int]) -> tuple[list[Prj], list[int]]:
        """Batch-fetch projects by IPN.

        Returns ``(found, missing)``.
        """
        self._check_alive()
        n = len(ipns)
        if n == 0:
            return [], []
        ffi_ipns = ffi.new("int32_t[]", ipns)
        found_out = ffi.new("struct Prj ****")
        missing_out = ffi.new("int32_t **")
        missing_len = ffi.new("uintptr_t *")
        found_count = lib.cache_get_many_prjs(self._ptr, ffi_ipns, n, found_out, missing_out, missing_len)
        found = []
        for i in range(found_count):
            found.append(Prj(found_out[0][i], owned=True))
        m_len = int(missing_len[0])
        missing = [int(missing_out[0][i]) for i in range(m_len)]
        if m_len > 0:
            lib.free_i32_vec(missing_out[0], m_len)
        return found, missing

    def get_many_boms(self, ipns: list[int]) -> tuple[list[Bom], list[int]]:
        """Batch-fetch BOMs by IPN.

        Returns ``(found, missing)``.
        """
        self._check_alive()
        n = len(ipns)
        if n == 0:
            return [], []
        ffi_ipns = ffi.new("int32_t[]", ipns)
        found_out = ffi.new("struct Bom ****")
        missing_out = ffi.new("int32_t **")
        missing_len = ffi.new("uintptr_t *")
        found_count = lib.cache_get_many_boms(self._ptr, ffi_ipns, n, found_out, missing_out, missing_len)
        found = []
        for i in range(found_count):
            found.append(Bom(found_out[0][i], owned=True))
        m_len = int(missing_len[0])
        missing = [int(missing_out[0][i]) for i in range(m_len)]
        if m_len > 0:
            lib.free_i32_vec(missing_out[0], m_len)
        return found, missing

    def get_many_containers(self, serials: list[str]) -> tuple[list[Container], list[str]]:
        """Batch-fetch containers by serial number.

        Returns ``(found, missing)``.
        """
        self._check_alive()
        n = len(serials)
        if n == 0:
            return [], []
        _refs = []
        ffi_sns = ffi.new("char*[]", n)
        for i, s in enumerate(serials):
            buf = ffi.new("char[]", s.encode("utf-8"))
            _refs.append(buf)
            ffi_sns[i] = buf
        found_out = ffi.new("struct Container ****")
        missing_out = ffi.new("char ***")
        missing_len = ffi.new("uintptr_t *")
        found_count = lib.cache_get_many_containers(self._ptr, ffi_sns, n, found_out, missing_out, missing_len)
        found = []
        for i in range(found_count):
            found.append(Container(found_out[0][i], owned=True))
        m_len = int(missing_len[0])
        missing = []
        for i in range(m_len):
            missing.append(ffi.string(missing_out[0][i]).decode("utf-8"))
        if m_len > 0:
            lib.free_string_vec(missing_out[0], m_len)
        return found, missing

    def get_many_sensors(self, serials: list[str]) -> tuple[list[Sensor], list[str]]:
        """Batch-fetch sensors by serial number.

        Returns ``(found, missing)``.
        """
        self._check_alive()
        n = len(serials)
        if n == 0:
            return [], []
        _refs = []
        ffi_sns = ffi.new("char*[]", n)
        for i, s in enumerate(serials):
            buf = ffi.new("char[]", s.encode("utf-8"))
            _refs.append(buf)
            ffi_sns[i] = buf
        found_out = ffi.new("struct Sensor ****")
        missing_out = ffi.new("char ***")
        missing_len = ffi.new("uintptr_t *")
        found_count = lib.cache_get_many_sensors(self._ptr, ffi_sns, n, found_out, missing_out, missing_len)
        found = []
        for i in range(found_count):
            found.append(Sensor(found_out[0][i], owned=True))
        m_len = int(missing_len[0])
        missing = []
        for i in range(m_len):
            missing.append(ffi.string(missing_out[0][i]).decode("utf-8"))
        if m_len > 0:
            lib.free_string_vec(missing_out[0], m_len)
        return found, missing

    def get_many_production_orders(self, ids: list[int]) -> tuple[list[ProductionOrder], list[int]]:
        """Batch-fetch production orders by ID.

        Returns ``(found, missing)``.
        """
        self._check_alive()
        n = len(ids)
        if n == 0:
            return [], []
        ffi_ids = ffi.new("int32_t[]", ids)
        found_out = ffi.new("struct ProductionOrder ****")
        missing_out = ffi.new("int32_t **")
        missing_len = ffi.new("uintptr_t *")
        found_count = lib.cache_get_many_production_orders(self._ptr, ffi_ids, n, found_out, missing_out, missing_len)
        found = []
        for i in range(found_count):
            found.append(ProductionOrder(found_out[0][i], owned=True))
        m_len = int(missing_len[0])
        missing = [int(missing_out[0][i]) for i in range(m_len)]
        if m_len > 0:
            lib.free_i32_vec(missing_out[0], m_len)
        return found, missing

    def get_many_production_sources(self, names: list[str]) -> tuple[list[OrderSource], list[str]]:
        """Batch-fetch production sources by name.

        Returns ``(found, missing)``.
        """
        self._check_alive()
        n = len(names)
        if n == 0:
            return [], []
        _refs = []
        ffi_names = ffi.new("char*[]", n)
        for i, s in enumerate(names):
            buf = ffi.new("char[]", s.encode("utf-8"))
            _refs.append(buf)
            ffi_names[i] = buf
        found_out = ffi.new("struct OrderSource ****")
        missing_out = ffi.new("char ***")
        missing_len = ffi.new("uintptr_t *")
        found_count = lib.cache_get_many_production_sources(self._ptr, ffi_names, n, found_out, missing_out, missing_len)
        found = []
        for i in range(found_count):
            found.append(OrderSource(found_out[0][i], owned=True))
        m_len = int(missing_len[0])
        missing = []
        for i in range(m_len):
            missing.append(ffi.string(missing_out[0][i]).decode("utf-8"))
        if m_len > 0:
            lib.free_string_vec(missing_out[0], m_len)
        return found, missing

    # ========================================================================
    # Progress tracking
    # ========================================================================

    @property
    def progress_phase(self) -> int:
        """Current init phase as a u8 discriminant (0=Idle … 9=Done)."""
        self._check_alive()
        return int(lib.cache_get_progress_phase(self._ptr))

    @property
    def progress_current(self) -> int:
        """Current item index within the active phase (0-based)."""
        self._check_alive()
        return int(lib.cache_get_progress_current(self._ptr))

    @property
    def progress_phase_total(self) -> int:
        """Total items in the active phase."""
        self._check_alive()
        return int(lib.cache_get_progress_phase_total(self._ptr))

    @property
    def progress_total(self) -> int:
        """Total items across all phases."""
        self._check_alive()
        return int(lib.cache_get_progress_total(self._ptr))

    @property
    def progress_completed(self) -> int:
        """Items completed across all phases."""
        self._check_alive()
        return int(lib.cache_get_progress_completed(self._ptr))

    # ========================================================================
    # Server health
    # ========================================================================

    @staticmethod
    def check_server(config: ConfigFfi) -> bool:
        cfg = config.to_ffi()
        return bool(lib.api_check_server(cfg))

    @staticmethod
    def check_server_static(config: ConfigFfi) -> bool:
        cfg = config.to_ffi()
        return bool(lib.api_check_server_static(cfg))

    def __repr__(self) -> str:
        if self._ptr is None:
            return "DataCache(<freed>)"
        return f"DataCache(ptypes={self.part_type_count}, prjs={self.prj_count}, boms={self.bom_count})"
