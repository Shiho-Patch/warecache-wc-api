# Copyright 2024 Slant Tech
# SPDX-License-Identifier: GPL-3.0-only
"""wc-api Python bindings (cffi ABI mode)."""

__version__ = "0.1.0"

from ._types import ConfigFfi, Lifecycle
from .bom import Bom
from .bom_csv import BomCsvLine, parse_bom_csv
from .cache import DataCache
from .changelog import ChangeLogEntry
from .container import Container
from .exceptions import WarecacheAPIError, WarecacheAuthError, WarecacheNotFoundError
from .item import Item
from .part import Part, PartValidationResult, sort_parts_by_ipn, sort_parts_by_mfg, sort_parts_by_mpn, sort_parts_by_status
from .prj import Prj
from .distributor import Distributor, FieldMap, DiscoveryResult
from .production import OrderSource, ProducedProject, ProductionOrder, StatusUpdate
from .sensor import Sensor
from .stock_history import PartStockHistory, PartStockHistoryEntry
from .api_token import ApiTokenRequest, ApiTokenResponse, ApiTokenInfo

__all__ = [
    # Core
    "DataCache",
    "ConfigFfi",
    "Lifecycle",
    # Import
    "BomCsvLine",
    "parse_bom_csv",
    # Domain types
    "Part",
    "PartValidationResult",
    "Prj",
    "Bom",
    "Item",
    "Sensor",
    "Container",
    # Distributors
    "Distributor",
    "FieldMap",
    "DiscoveryResult",
    # Production
    "OrderSource",
    "ProductionOrder",
    "ProducedProject",
    "StatusUpdate",
    # Changelog
    "ChangeLogEntry",
    # Stock history
    "PartStockHistory",
    "PartStockHistoryEntry",
    # Exceptions
    "WarecacheAPIError",
    "WarecacheAuthError",
    "WarecacheNotFoundError",
    # API Tokens
    "ApiTokenRequest",
    "ApiTokenResponse",
    "ApiTokenInfo",
    # Sort helpers
    "sort_parts_by_ipn",
    "sort_parts_by_mfg",
    "sort_parts_by_mpn",
    "sort_parts_by_status",
]
