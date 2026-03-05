# Copyright 2024 Slant Tech
# SPDX-License-Identifier: GPL-3.0-only
"""Prj wrapper — project with versioned BOMs and sub-projects."""

from __future__ import annotations

from typing import Optional

from ._base import OpaquePointer
from ._ffi import ffi, lib
from ._memory import string_from_ffi, string_to_ffi, string_to_ffi_owned, string_vec_from_ffi, u64_vec_from_ffi
from .exceptions import WarecacheAPIError


class Prj(OpaquePointer):
    """Wraps ``struct Prj**``."""

    def __init__(self, ptr: object = None, *, owned: bool = True, name: str = "", pn: str = "") -> None:
        if ptr is None:
            ptr = lib.new_prj(string_to_ffi(name), string_to_ffi(pn))
        super().__init__(ptr, owned=owned)

    def _free(self) -> None:
        lib.free_prj(self._ptr)

    # -- scalar getters --------------------------------------------------------

    @property
    def name(self) -> str | None:
        self._check_alive()
        out = ffi.new("char**")
        lib.prj_get_name(self._ptr, out)
        return string_from_ffi(out, outparam=True)

    @property
    def pn(self) -> str | None:
        self._check_alive()
        out = ffi.new("char**")
        lib.prj_get_pn(self._ptr, out)
        return string_from_ffi(out, outparam=True)

    @property
    def output_ptype(self) -> str | None:
        self._check_alive()
        out = ffi.new("char**")
        if lib.prj_get_output_ptype(self._ptr, out) == 0:
            return None
        return string_from_ffi(out, outparam=True)

    @output_ptype.setter
    def output_ptype(self, value: str | None) -> None:
        self._check_alive()
        if value is None:
            lib.prj_set_output_ptype(self._ptr, ffi.NULL)
        else:
            lib.prj_set_output_ptype(self._ptr, value.encode("utf-8"))

    @property
    def ipn(self) -> int:
        self._check_alive()
        return int(lib.prj_get_ipn(self._ptr))

    @property
    def time_created(self) -> int:
        self._check_alive()
        return int(lib.prj_get_time_created(self._ptr))

    @property
    def time_modified(self) -> int:
        self._check_alive()
        return int(lib.prj_get_time_mod(self._ptr))

    # -- versions --------------------------------------------------------------

    def add_version(self, version: str, author: str) -> None:
        self._check_alive()
        if not lib.prj_add_version(self._ptr, string_to_ffi(version), string_to_ffi(author)):
            raise WarecacheAPIError(f"Failed to add version '{version}'")

    def remove_version(self, version: str) -> None:
        self._check_alive()
        if not lib.prj_rm_version(self._ptr, string_to_ffi(version)):
            raise WarecacheAPIError(f"Failed to remove version '{version}'")

    @property
    def latest_version(self) -> str | None:
        self._check_alive()
        out = ffi.new("char**")
        lib.prj_get_latest_version_name(self._ptr, out)
        return string_from_ffi(out, outparam=True)

    @property
    def version_count(self) -> int:
        self._check_alive()
        return int(lib.prj_get_version_len(self._ptr))

    def version_names(self) -> list[str]:
        self._check_alive()
        out = ffi.new("char***")
        length = lib.prj_get_version_names(self._ptr, out)
        return string_vec_from_ffi(out, length)

    def get_version_author(self, version: str) -> str | None:
        self._check_alive()
        out = ffi.new("char**")
        lib.prj_get_version_author(self._ptr, string_to_ffi(version), out)
        return string_from_ffi(out, outparam=True)

    # -- subprojects -----------------------------------------------------------

    def subproject_count(self, version: str) -> int:
        self._check_alive()
        return int(lib.prj_get_version_subprjs_len(self._ptr, string_to_ffi(version)))

    def subproject_ipns(self, version: str) -> list[int]:
        self._check_alive()
        ipns = ffi.new("uint64_t**")
        length = lib.prj_get_version_subprjs_ipns(self._ptr, string_to_ffi(version), ipns)
        return u64_vec_from_ffi(ipns[0], length)

    def subproject_versions(self, version: str) -> list[str]:
        """Return the version strings for each subproject in a project version."""
        self._check_alive()
        out = ffi.new("char***")
        length = lib.prj_get_version_subprjs_versions(self._ptr, string_to_ffi(version), out)
        return string_vec_from_ffi(out, length)

    def subproject_quantities(self, version: str) -> list[int]:
        """Return the quantities for each subproject in a project version."""
        self._check_alive()
        qtys = ffi.new("uint64_t**")
        length = lib.prj_get_version_subprjs_quantities(self._ptr, string_to_ffi(version), qtys)
        return u64_vec_from_ffi(qtys[0], length)

    def add_subproject(self, prj_version: str, sub_version: str, ipn: int, quantity: int) -> None:
        self._check_alive()
        if not lib.prj_version_add_subprj(
            self._ptr, string_to_ffi(prj_version), string_to_ffi(sub_version), ipn, quantity
        ):
            raise WarecacheAPIError("Failed to add subproject")

    def edit_subproject(self, prj_version: str, sub_version: str, ipn: int, quantity: int) -> None:
        self._check_alive()
        if not lib.prj_version_edit_subprj(
            self._ptr, string_to_ffi(prj_version), string_to_ffi(sub_version), ipn, quantity
        ):
            raise WarecacheAPIError("Failed to edit subproject")

    def remove_subproject(self, prj_version: str, sub_version: str, ipn: int) -> None:
        self._check_alive()
        if not lib.prj_version_rm_subprj(
            self._ptr, string_to_ffi(prj_version), string_to_ffi(sub_version), ipn
        ):
            raise WarecacheAPIError("Failed to remove subproject")

    # -- BOMs ------------------------------------------------------------------

    def add_bom(self, prj_version: str, bom_version: str, ipn: int) -> None:
        self._check_alive()
        if not lib.prj_version_add_bom(
            self._ptr, string_to_ffi(prj_version), string_to_ffi(bom_version), ipn
        ):
            raise WarecacheAPIError("Failed to add BOM to project version")

    def remove_bom(self, prj_version: str, bom_version: str, ipn: int) -> None:
        self._check_alive()
        if not lib.prj_version_rm_bom(
            self._ptr, string_to_ffi(prj_version), string_to_ffi(bom_version), ipn
        ):
            raise WarecacheAPIError("Failed to remove BOM from project version")

    def edit_bom(self, prj_version: str, bom_version: str, ipn: int) -> None:
        self._check_alive()
        if not lib.prj_version_edit_bom(
            self._ptr, string_to_ffi(prj_version), string_to_ffi(bom_version), ipn
        ):
            raise WarecacheAPIError("Failed to edit BOM in project version")

    def bom_count(self, version: str) -> int:
        self._check_alive()
        return int(lib.prj_get_version_boms_len(self._ptr, string_to_ffi(version)))

    def bom_ipns(self, version: str) -> list[int]:
        self._check_alive()
        ipns = ffi.new("uint64_t**")
        length = lib.prj_get_version_boms(self._ptr, string_to_ffi(version), ipns)
        return u64_vec_from_ffi(ipns[0], length)

    # -- JSON ------------------------------------------------------------------

    def to_json(self) -> str:
        self._check_alive()
        s = ffi.new("char**")
        length = lib.prj_to_json(self._ptr, s)
        if length == 0:
            raise WarecacheAPIError("Failed to serialize Prj to JSON")
        val = ffi.string(s[0]).decode("utf-8")
        lib.free_cstring(s[0])
        return val

    @classmethod
    def from_json(cls, json_str: str) -> Prj:
        ptr = lib.prj_from_json(string_to_ffi_owned(json_str))
        return cls(ptr, owned=True)

    def __repr__(self) -> str:
        if self._ptr is None:
            return "Prj(<freed>)"
        return f"Prj(ipn={self.ipn}, name={self.name!r}, pn={self.pn!r})"
