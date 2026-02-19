# Copyright 2024 Slant Tech
# SPDX-License-Identifier: GPL-3.0-only
"""Production types: OrderSource, ProductionOrder, ProducedProject, StatusUpdate."""

from __future__ import annotations

from ._base import OpaquePointer
from ._ffi import lib
from ._memory import string_from_ffi, string_to_ffi


class OrderSource(OpaquePointer):
    """Wraps ``struct OrderSource**``."""

    def __init__(self, ptr: object = None, *, owned: bool = True, name: str = "") -> None:
        if ptr is None:
            ptr = lib.new_order_source(string_to_ffi(name))
        super().__init__(ptr, owned=owned)

    def _free(self) -> None:
        lib.free_order_source(self._ptr)

    @property
    def name(self) -> str | None:
        self._check_alive()
        return string_from_ffi(lib.order_source_get_name(self._ptr))

    @property
    def contact_info(self) -> str | None:
        self._check_alive()
        return string_from_ffi(lib.order_source_get_contact_info(self._ptr))

    def __repr__(self) -> str:
        if self._ptr is None:
            return "OrderSource(<freed>)"
        return f"OrderSource(name={self.name!r})"


class ProductionOrder(OpaquePointer):
    """Wraps ``struct ProductionOrder**`` (read-only, returned by cache)."""

    def _free(self) -> None:
        lib.free_production_order(self._ptr)

    @property
    def id(self) -> int:
        self._check_alive()
        return int(lib.production_order_get_id(self._ptr))

    @property
    def requestor(self) -> str | None:
        self._check_alive()
        return string_from_ffi(lib.production_order_get_requestor(self._ptr))

    @property
    def status(self) -> int:
        self._check_alive()
        return int(lib.production_order_get_status(self._ptr))

    @property
    def time_created(self) -> int:
        self._check_alive()
        return int(lib.production_order_get_time_created(self._ptr))

    @property
    def time_completed(self) -> int:
        self._check_alive()
        return int(lib.production_order_get_time_completed(self._ptr))

    @property
    def line_count(self) -> int:
        self._check_alive()
        return int(lib.production_order_get_line_count(self._ptr))

    def line_project_mpn(self, idx: int) -> str | None:
        self._check_alive()
        return string_from_ffi(lib.production_order_get_line_project_mpn(self._ptr, idx))

    def line_q_ordered(self, idx: int) -> int:
        self._check_alive()
        return int(lib.production_order_get_line_q_ordered(self._ptr, idx))

    def line_q_completed(self, idx: int) -> int:
        self._check_alive()
        return int(lib.production_order_get_line_q_completed(self._ptr, idx))

    def line_project_version(self, idx: int) -> str | None:
        self._check_alive()
        return string_from_ffi(lib.production_order_get_line_project_version(self._ptr, idx))

    def __repr__(self) -> str:
        if self._ptr is None:
            return "ProductionOrder(<freed>)"
        return f"ProductionOrder(id={self.id}, status={self.status})"


class ProducedProject(OpaquePointer):
    """Wraps ``struct ProducedProject**``."""

    def _free(self) -> None:
        lib.free_produced_project(self._ptr)

    @property
    def id(self) -> int:
        self._check_alive()
        return int(lib.produced_project_get_id(self._ptr))

    @property
    def serial_number(self) -> int:
        self._check_alive()
        return int(lib.produced_project_get_serial_number(self._ptr))

    @property
    def project_mpn(self) -> str | None:
        self._check_alive()
        return string_from_ffi(lib.produced_project_get_project_mpn(self._ptr))

    @property
    def project_version(self) -> str | None:
        self._check_alive()
        return string_from_ffi(lib.produced_project_get_project_version(self._ptr))

    @property
    def prj_ipn(self) -> int:
        self._check_alive()
        return int(lib.produced_project_get_prj_ipn(self._ptr))

    @property
    def order_id(self) -> int:
        self._check_alive()
        return int(lib.produced_project_get_order_id(self._ptr))

    @property
    def time_completed(self) -> int:
        self._check_alive()
        return int(lib.produced_project_get_time_completed(self._ptr))

    def __repr__(self) -> str:
        if self._ptr is None:
            return "ProducedProject(<freed>)"
        return f"ProducedProject(id={self.id}, mpn={self.project_mpn!r})"


class StatusUpdate(OpaquePointer):
    """Wraps ``struct StatusUpdate**``.

    Create with a numeric status value (0=Draft, 1=Submitted, …, 5=Cancelled).
    """

    def __init__(self, ptr: object = None, *, owned: bool = True, status: int = 0) -> None:
        if ptr is None:
            ptr = lib.new_status_update(status)
        super().__init__(ptr, owned=owned)

    def _free(self) -> None:
        lib.free_status_update(self._ptr)

    def __repr__(self) -> str:
        if self._ptr is None:
            return "StatusUpdate(<freed>)"
        return "StatusUpdate()"
