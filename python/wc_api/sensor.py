# Copyright 2024 Slant Tech
# SPDX-License-Identifier: GPL-3.0-only
"""Sensor wrapper."""

from __future__ import annotations

from ._base import OpaquePointer
from ._ffi import lib
from ._memory import string_from_ffi, string_to_ffi


class Sensor(OpaquePointer):
    """Wraps ``struct Sensor**``."""

    def __init__(self, ptr: object = None, *, owned: bool = True, serial: str = "", quantity: int = 0) -> None:
        if ptr is None:
            ptr = lib.new_sensor(string_to_ffi(serial), quantity)
        super().__init__(ptr, owned=owned)

    def _free(self) -> None:
        lib.free_sensor(self._ptr)

    @property
    def serial(self) -> str | None:
        self._check_alive()
        return string_from_ffi(lib.sensor_get_serial(self._ptr))

    @property
    def quantity(self) -> int:
        self._check_alive()
        return int(lib.sensor_get_quantity(self._ptr))

    @property
    def last_updated(self) -> int:
        self._check_alive()
        return int(lib.sensor_get_last_updated(self._ptr))

    @property
    def first_registered(self) -> int:
        self._check_alive()
        return int(lib.sensor_get_first_registered(self._ptr))

    @property
    def is_registered(self) -> bool:
        self._check_alive()
        return bool(lib.sensor_check_registered(self._ptr))

    @property
    def sensor_type(self) -> str | None:
        self._check_alive()
        return string_from_ffi(lib.sensor_get_sensor_type(self._ptr))

    @property
    def part_type(self) -> str | None:
        self._check_alive()
        return string_from_ffi(lib.sensor_get_part_type(self._ptr))

    @property
    def part_ipn(self) -> int:
        self._check_alive()
        return int(lib.sensor_get_part_ipn(self._ptr))

    def __repr__(self) -> str:
        if self._ptr is None:
            return "Sensor(<freed>)"
        return f"Sensor(serial={self.serial!r}, q={self.quantity})"
