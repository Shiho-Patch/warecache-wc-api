# Copyright 2024 Slant Tech
# SPDX-License-Identifier: GPL-3.0-only
"""Exception hierarchy for wc-api Python bindings."""


class WarecacheAPIError(Exception):
    """Base exception for all wc-api errors."""


class WarecacheAuthError(WarecacheAPIError):
    """Authentication or token-related failure."""


class WarecacheNotFoundError(WarecacheAPIError):
    """Requested resource was not found."""
