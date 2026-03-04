# Copyright 2024 Slant Tech
# SPDX-License-Identifier: GPL-3.0-only
"""BomCsvLine — parse-only CSV import (no cache interaction)."""

from __future__ import annotations

from dataclasses import dataclass
from pathlib import Path
from typing import Union

from ._ffi import ffi, lib
from ._memory import string_from_ffi, string_to_ffi


@dataclass(frozen=True)
class BomCsvLine:
    """One parsed BOM CSV line.  Immutable value object (no FFI pointer to manage)."""

    line_number: int
    mfg: str
    mpn: str
    ptype: str
    quantity: int


def parse_bom_csv(path: Union[str, Path]) -> list[BomCsvLine]:
    """Parse a CSV file into a list of :class:`BomCsvLine`.

    Skips DNP rows.  Does NOT validate against the cache.
    Raises ``ValueError`` on parse errors (missing fields, bad quantity, bad file).
    """
    lines_out = ffi.new("struct BomCsvLine ****")
    err_out = ffi.new("char **")
    filepath = string_to_ffi(str(path))

    n = lib.parse_bom_csv_file(filepath, lines_out, err_out)

    if n == 0 and err_out[0] != ffi.NULL:
        msg = ffi.string(err_out[0]).decode("utf-8")
        lib.free_cstring(err_out[0])
        raise ValueError(msg)

    if n == 0:
        return []

    arr = lines_out[0]  # BomCsvLine***
    result: list[BomCsvLine] = []
    for i in range(n):
        elem = arr[i]  # BomCsvLine**
        line = BomCsvLine(
            line_number=int(lib.bom_csv_line_get_line_number(elem)),
            mfg=string_from_ffi(lib.bom_csv_line_get_mfg(elem)) or "",
            mpn=string_from_ffi(lib.bom_csv_line_get_mpn(elem)) or "",
            ptype=string_from_ffi(lib.bom_csv_line_get_ptype(elem)) or "",
            quantity=int(lib.bom_csv_line_get_quantity(elem)),
        )
        result.append(line)

    lib.free_bom_csv_line_vec(arr, n)
    return result
