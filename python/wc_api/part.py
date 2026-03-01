# Copyright 2024 Slant Tech
# SPDX-License-Identifier: GPL-3.0-only
"""Part wrapper — full access to the Part FFI surface."""

from __future__ import annotations

from typing import Optional

from ._base import OpaquePointer
from ._ffi import ffi, lib
from ._memory import string_from_ffi, string_to_ffi, string_to_ffi_owned, string_vec_from_ffi, u64_vec_from_ffi
from ._types import Lifecycle
from .exceptions import WarecacheAPIError


class PartValidationResult:
    """Wraps a ``struct PartValidationResult**`` — validation errors for a part's info fields.

    Created by :meth:`Part.validate_info`. Should not be instantiated directly.
    """

    __slots__ = ("_ptr",)

    def __init__(self, ptr: object) -> None:
        self._ptr = ptr

    def close(self) -> None:
        if self._ptr is not None and self._ptr != ffi.NULL:
            lib.free_validation_result(self._ptr)
        self._ptr = None

    def __del__(self) -> None:
        self.close()

    def __enter__(self) -> "PartValidationResult":
        return self

    def __exit__(self, *_exc: object) -> None:
        self.close()

    def get_field_error(self, field: str) -> Optional[str]:
        """Return the error message for *field*, or ``None`` if no error."""
        if self._ptr is None:
            return None
        err = lib.validation_result_get_field_error(self._ptr, string_to_ffi(field))
        return string_from_ffi(err)

    @property
    def error_count(self) -> int:
        if self._ptr is None:
            return 0
        return int(lib.validation_result_error_count(self._ptr))

    @property
    def error_fields(self) -> list[str]:
        if self._ptr is None:
            return []
        fields = ffi.new("char***")
        count = lib.validation_result_get_error_fields(self._ptr, fields)
        return string_vec_from_ffi(fields, count)

    def __repr__(self) -> str:
        if self._ptr is None:
            return "PartValidationResult(<freed>)"
        return f"PartValidationResult(errors={self.error_count})"


class Part(OpaquePointer):
    """Wraps a ``struct Part**``.

    Create standalone::

        p = Part(q=10, ptype="resistor", mpn="RC0402", mfg="Yageo")

    Or receive from the cache (``owned=False``)::

        p = cache.get_part("resistor", ipn)  # cache manages lifetime
    """

    def __init__(
        self,
        ptr: object = None,
        *,
        owned: bool = True,
        q: int = 0,
        status: Lifecycle | int = Lifecycle.Unknown,
        mpn: str = "",
        mfg: str = "",
        ptype: str = "",
    ) -> None:
        if ptr is None:
            ptr = lib.new_part(q, int(status), string_to_ffi(mpn), string_to_ffi(mfg), string_to_ffi(ptype))
        super().__init__(ptr, owned=owned)

    def _free(self) -> None:
        lib.free_part(self._ptr)

    # -- scalar getters/setters ------------------------------------------------

    @property
    def ipn(self) -> int:
        self._check_alive()
        return int(lib.part_get_ipn(self._ptr))

    @ipn.setter
    def ipn(self, value: int) -> None:
        self._check_alive()
        if not lib.part_set_ipn(self._ptr, value):
            raise WarecacheAPIError("Failed to set ipn")

    @property
    def status(self) -> Lifecycle:
        self._check_alive()
        return Lifecycle(lib.part_get_status(self._ptr))

    @status.setter
    def status(self, value: Lifecycle | int) -> None:
        self._check_alive()
        if not lib.part_set_status(self._ptr, int(value)):
            raise WarecacheAPIError("Failed to set status")

    @property
    def ptype(self) -> str | None:
        self._check_alive()
        return string_from_ffi(lib.part_get_ptype(self._ptr))

    @ptype.setter
    def ptype(self, value: str) -> None:
        self._check_alive()
        if not lib.part_set_ptype(self._ptr, string_to_ffi_owned(value)):
            raise WarecacheAPIError("Failed to set ptype")

    @property
    def mfg(self) -> str | None:
        self._check_alive()
        return string_from_ffi(lib.part_get_mfg(self._ptr))

    @mfg.setter
    def mfg(self, value: str) -> None:
        self._check_alive()
        if not lib.part_set_mfg(self._ptr, string_to_ffi_owned(value)):
            raise WarecacheAPIError("Failed to set mfg")

    @property
    def mpn(self) -> str | None:
        self._check_alive()
        return string_from_ffi(lib.part_get_mpn(self._ptr))

    @mpn.setter
    def mpn(self, value: str) -> None:
        self._check_alive()
        if not lib.part_set_mpn(self._ptr, string_to_ffi_owned(value)):
            raise WarecacheAPIError("Failed to set mpn")

    @property
    def quantity(self) -> int:
        self._check_alive()
        return int(lib.part_get_q(self._ptr))

    @property
    def time_created(self) -> int:
        self._check_alive()
        return int(lib.part_get_time_created(self._ptr))

    @property
    def time_modified(self) -> int:
        self._check_alive()
        return int(lib.part_get_time_modified(self._ptr))

    @property
    def prj_version(self) -> str | None:
        self._check_alive()
        return string_from_ffi(lib.part_get_prj_version(self._ptr))

    @property
    def prj_ipn(self) -> int:
        self._check_alive()
        return int(lib.part_get_prj_ipn(self._ptr))

    @property
    def lifecycle(self) -> int:
        self._check_alive()
        return int(lib.part_get_lifecycle(self._ptr))

    # -- info fields -----------------------------------------------------------

    def add_info(self, key: str, value: str) -> None:
        self._check_alive()
        if not lib.part_add_info(self._ptr, string_to_ffi(key), string_to_ffi(value)):
            raise WarecacheAPIError(f"Failed to add info '{key}'")

    def remove_info(self, key: str) -> None:
        self._check_alive()
        if not lib.part_rm_info(self._ptr, string_to_ffi(key)):
            raise WarecacheAPIError(f"Failed to remove info '{key}'")

    def get_info(self, key: str) -> str | None:
        self._check_alive()
        return string_from_ffi(lib.part_get_info_val(self._ptr, string_to_ffi(key)))

    def info_keys(self) -> list[str]:
        self._check_alive()
        keys = ffi.new("char***")
        length = lib.part_get_info_keys(self._ptr, keys)
        return string_vec_from_ffi(keys, length)

    @property
    def info_len(self) -> int:
        self._check_alive()
        return int(lib.part_info_get_len(self._ptr))

    # -- distributors ----------------------------------------------------------

    def add_distributor(self, name: str, part_number: str) -> None:
        self._check_alive()
        if not lib.part_add_dist(self._ptr, string_to_ffi(name), string_to_ffi(part_number)):
            raise WarecacheAPIError(f"Failed to add distributor '{name}'")

    def remove_distributor(self, name: str) -> None:
        self._check_alive()
        if not lib.part_rm_dist(self._ptr, string_to_ffi(name)):
            raise WarecacheAPIError(f"Failed to remove distributor '{name}'")

    def add_price_break(self, dist_name: str, price: float, quantity: int) -> None:
        self._check_alive()
        if not lib.part_dist_add_pb(self._ptr, string_to_ffi(dist_name), price, quantity):
            raise WarecacheAPIError(f"Failed to add price break for '{dist_name}'")

    def remove_price_break(self, dist_name: str, quantity: int) -> None:
        self._check_alive()
        if not lib.part_dist_rm_pb(self._ptr, string_to_ffi(dist_name), quantity):
            raise WarecacheAPIError(f"Failed to remove price break for '{dist_name}'")

    def get_price_break(self, dist_name: str, quantity: int) -> float:
        self._check_alive()
        return float(lib.part_dist_get_pb(self._ptr, string_to_ffi(dist_name), quantity))

    @property
    def distributor_count(self) -> int:
        self._check_alive()
        return int(lib.part_dist_get_len(self._ptr))

    def distributor_names(self) -> list[str]:
        """Return all distributor names as a list.

        ``part_dist_get_names`` returns ``char**`` (a ``Vec<*mut c_char>``
        data pointer from ``string_vec_to_cchar_ptr``).  This is an array
        of ``char*`` with length ``distributor_count``, freed via
        ``free_string_vec``.
        """
        self._check_alive()
        count = int(lib.part_dist_get_len(self._ptr))
        if count == 0:
            return []
        arr = lib.part_dist_get_names(self._ptr)
        if arr == ffi.NULL:
            return []
        result: list[str] = []
        for i in range(count):
            cstr = arr[i]
            if cstr != ffi.NULL:
                result.append(ffi.string(cstr).decode("utf-8"))
        lib.free_string_vec(arr, count)
        return result

    def get_distributor_pn(self, dist_name: str) -> str | None:
        self._check_alive()
        return string_from_ffi(lib.part_get_dist_pn(self._ptr, string_to_ffi(dist_name)))

    def get_price_break_len(self, dist_name: str) -> int:
        self._check_alive()
        return int(lib.part_get_dist_pb_len(self._ptr, string_to_ffi(dist_name)))

    def get_price_break_quantities(self, dist_name: str) -> list[int]:
        self._check_alive()
        q_ptr = ffi.new("uint64_t**")
        length = lib.part_dist_get_pb_quantities(self._ptr, string_to_ffi(dist_name), q_ptr)
        if length == 0:
            return []
        result = [int(q_ptr[0][i]) for i in range(length)]
        lib.free_u64_vec(q_ptr[0], length)
        return result

    def get_moq(self, dist_name: str) -> int:
        self._check_alive()
        return int(lib.part_dist_get_moq(self._ptr, string_to_ffi(dist_name)))

    def get_overall_moq(self) -> tuple[int, str | None]:
        """Return (quantity, distributor_name) for the overall MOQ."""
        self._check_alive()
        dist = ffi.new("char**")
        q = int(lib.part_get_moq(self._ptr, dist))
        name = string_from_ffi(dist, outparam=True)
        return q, name

    # -- validation ------------------------------------------------------------

    def validate_info(self, expected_keys: list[str]) -> Optional[PartValidationResult]:
        """Validate this part's info fields against *expected_keys*.

        Returns ``None`` if valid, or a :class:`PartValidationResult` with errors.
        """
        self._check_alive()
        key_arr = ffi.new("char*[]", [string_to_ffi(k) for k in expected_keys])
        result = lib.validate_part_info(self._ptr, key_arr, len(expected_keys))
        if result == ffi.NULL:
            return None
        return PartValidationResult(result)

    # -- JSON ------------------------------------------------------------------

    def to_json(self) -> str:
        self._check_alive()
        s = ffi.new("char**")
        length = lib.part_to_json(self._ptr, s)
        if length == 0:
            raise WarecacheAPIError("Failed to serialize Part to JSON")
        val = ffi.string(s[0]).decode("utf-8")
        lib.free_cstring(s[0])
        return val

    @classmethod
    def from_json(cls, json_str: str) -> Part:
        ptr = lib.part_from_json(string_to_ffi_owned(json_str))
        return cls(ptr, owned=True)

    # -- repr ------------------------------------------------------------------

    def __repr__(self) -> str:
        if self._ptr is None:
            return "Part(<freed>)"
        return f"Part(ipn={self.ipn}, mpn={self.mpn!r}, mfg={self.mfg!r}, ptype={self.ptype!r})"


# ---------------------------------------------------------------------------
# Static sort helpers (operate on Part*** + len arrays)
# ---------------------------------------------------------------------------

def _apply_sorted_order(parts: list[Part], arr: object) -> None:
    """Reorder *parts* in-place to match the sorted cffi array *arr*."""
    by_addr = {int(ffi.cast("uintptr_t", p.raw)): p for p in parts}
    for i in range(len(parts)):
        addr = int(ffi.cast("uintptr_t", arr[i]))
        parts[i] = by_addr[addr]


def sort_parts_by_ipn(parts: list[Part]) -> None:
    """In-place sort a list of Part wrappers by IPN using the Rust sorter."""
    if not parts:
        return
    arr = ffi.new("struct Part**[]", [p.raw for p in parts])
    lib.part_vec_sort_ipn(arr, len(parts))
    _apply_sorted_order(parts, arr)


def sort_parts_by_mfg(parts: list[Part]) -> None:
    if not parts:
        return
    arr = ffi.new("struct Part**[]", [p.raw for p in parts])
    lib.part_vec_sort_mfg(arr, len(parts))
    _apply_sorted_order(parts, arr)


def sort_parts_by_mpn(parts: list[Part]) -> None:
    if not parts:
        return
    arr = ffi.new("struct Part**[]", [p.raw for p in parts])
    lib.part_vec_sort_mpn(arr, len(parts))
    _apply_sorted_order(parts, arr)


def sort_parts_by_status(parts: list[Part]) -> None:
    if not parts:
        return
    arr = ffi.new("struct Part**[]", [p.raw for p in parts])
    lib.part_vec_sort_status(arr, len(parts))
    _apply_sorted_order(parts, arr)
