# Copyright 2024 Slant Tech
# SPDX-License-Identifier: GPL-3.0-only
"""Shared types: Lifecycle enum and ConfigFfi dataclass."""

from __future__ import annotations

from dataclasses import dataclass
from enum import IntEnum
from typing import Optional

from ._ffi import ffi


class Lifecycle(IntEnum):
    """Maps to the C ``Lifecycle`` enum in wc-api.h."""
    Unknown = 0
    Production = 1
    Nrnd = 2
    LastTimeBuy = 3
    Obsolete = 4
    MaxStatus = 5


@dataclass
class ConfigFfi:
    """Python mirror of the C ``ConfigFfi`` struct."""
    base_url: str = "localhost"
    port: int = 8118
    https: bool = False
    version: str = "v1"

    def to_ffi(self) -> object:
        """Allocate a cffi ``ConfigFfi*`` with copies of the current values.

        Also stores references to the ``char[]`` buffers on ``self`` so they
        are not garbage-collected while the struct is in use.
        """
        cfg = ffi.new("struct ConfigFfi *")
        cfg.https = self.https
        cfg.port = self.port
        # Keep char[] refs on the dataclass to prevent GC
        self._ffi_base_url = ffi.new("char[]", self.base_url.encode("utf-8"))
        self._ffi_version = ffi.new("char[]", self.version.encode("utf-8"))
        cfg.base_url = self._ffi_base_url
        cfg.version = self._ffi_version
        return cfg

    @classmethod
    def from_ffi(cls, ptr: object) -> Optional[ConfigFfi]:
        """Build a ConfigFfi from a C ``ConfigFfi*``.  Does NOT free the pointer."""
        if ptr == ffi.NULL or ptr is None:
            return None
        return cls(
            base_url=ffi.string(ptr.base_url).decode("utf-8") if ptr.base_url != ffi.NULL else "",
            port=int(ptr.port),
            https=bool(ptr.https),
            version=ffi.string(ptr.version).decode("utf-8") if ptr.version != ffi.NULL else "",
        )
