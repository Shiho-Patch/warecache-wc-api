# Copyright 2024 Slant Tech
# SPDX-License-Identifier: GPL-3.0-only
"""API Token types: ApiTokenRequest, ApiTokenResponse, ApiTokenInfo."""

from __future__ import annotations

from ._base import OpaquePointer
from ._ffi import ffi, lib
from ._memory import string_from_ffi, string_to_ffi


class ApiTokenRequest(OpaquePointer):
    """Wraps ``struct CreateApiTokenRequest**``.

    Create with an optional label and expiry epoch (0 = no expiry).
    """

    def __init__(self, ptr: object = None, *, owned: bool = True,
                 label: str | None = None, expires_epoch: int = 0) -> None:
        if ptr is None:
            c_label = string_to_ffi(label) if label is not None else ffi.NULL
            ptr = lib.new_api_token_request_ffi(c_label, expires_epoch)
        super().__init__(ptr, owned=owned)

    def _free(self) -> None:
        lib.free_api_token_request(self._ptr)

    def __repr__(self) -> str:
        if self._ptr is None:
            return "ApiTokenRequest(<freed>)"
        return "ApiTokenRequest()"


class ApiTokenResponse(OpaquePointer):
    """Wraps ``struct CreateApiTokenResponse**`` (read-only, returned by API)."""

    def _free(self) -> None:
        lib.free_api_token_response(self._ptr)

    @property
    def token(self) -> str | None:
        self._check_alive()
        return string_from_ffi(lib.api_token_response_get_token(self._ptr))

    @property
    def label(self) -> str | None:
        self._check_alive()
        return string_from_ffi(lib.api_token_response_get_label(self._ptr))

    @property
    def created_at(self) -> int:
        self._check_alive()
        return int(lib.api_token_response_get_created_at(self._ptr))

    @property
    def expires(self) -> int:
        self._check_alive()
        return int(lib.api_token_response_get_expires(self._ptr))

    def __repr__(self) -> str:
        if self._ptr is None:
            return "ApiTokenResponse(<freed>)"
        return f"ApiTokenResponse(label={self.label!r})"


class ApiTokenInfo(OpaquePointer):
    """Wraps ``struct ApiTokenInfo**`` (read-only, returned by API)."""

    def _free(self) -> None:
        lib.free_api_token_info(self._ptr)

    @property
    def label(self) -> str | None:
        self._check_alive()
        return string_from_ffi(lib.api_token_info_get_label(self._ptr))

    @property
    def token_type(self) -> int:
        self._check_alive()
        return int(lib.api_token_info_get_token_type(self._ptr))

    @property
    def created_at(self) -> int:
        self._check_alive()
        return int(lib.api_token_info_get_created_at(self._ptr))

    @property
    def expires(self) -> int:
        self._check_alive()
        return int(lib.api_token_info_get_expires(self._ptr))

    @property
    def revoked(self) -> bool:
        self._check_alive()
        return bool(lib.api_token_info_get_revoked(self._ptr))

    @property
    def revoked_at(self) -> int:
        self._check_alive()
        return int(lib.api_token_info_get_revoked_at(self._ptr))

    def __repr__(self) -> str:
        if self._ptr is None:
            return "ApiTokenInfo(<freed>)"
        return f"ApiTokenInfo(label={self.label!r})"
