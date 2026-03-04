# Copyright 2024 Slant Tech
# SPDX-License-Identifier: GPL-3.0-only
"""Tests for BOM CSV parse-only import (no cache interaction)."""

from pathlib import Path

import pytest

from wc_api import BomCsvLine, parse_bom_csv

FIXTURES = Path(__file__).resolve().parents[2] / "tests" / "fixtures"


class TestParseBomCsvBasic:
    def test_basic_fields_and_count(self):
        lines = parse_bom_csv(FIXTURES / "bom_basic.csv")
        assert len(lines) == 2

        assert lines[0].line_number == 1
        assert lines[0].mfg == "Acme"
        assert lines[0].mpn == "R100K"
        assert lines[0].ptype == "resistor"
        assert lines[0].quantity == 10

        assert lines[1].line_number == 2
        assert lines[1].mfg == "Texas Instruments"
        assert lines[1].mpn == "LM358"
        assert lines[1].ptype == "opamp"
        assert lines[1].quantity == 5


class TestParseBomCsvDnp:
    def test_skips_dnp_lines(self):
        lines = parse_bom_csv(FIXTURES / "bom_with_dnp.csv")
        assert len(lines) == 2
        assert lines[0].mpn == "R100K"
        assert lines[1].mpn == "LM358"

    def test_line_numbers_reflect_csv_position(self):
        lines = parse_bom_csv(FIXTURES / "bom_with_dnp.csv")
        assert lines[0].line_number == 1
        assert lines[1].line_number == 3  # gap from skipped DNP on line 2


class TestParseBomCsvErrors:
    def test_missing_fields_raises(self):
        with pytest.raises(ValueError, match="Missing Part Type"):
            parse_bom_csv(FIXTURES / "bom_missing_type.csv")

    def test_bad_quantity_raises(self):
        with pytest.raises(ValueError, match="bad quantity"):
            parse_bom_csv(FIXTURES / "bom_bad_quantity.csv")

    def test_bad_file_raises(self):
        with pytest.raises(ValueError, match="Failed to open CSV file"):
            parse_bom_csv("/nonexistent/bom.csv")


class TestParseBomCsvEmpty:
    def test_headers_only_returns_empty(self):
        lines = parse_bom_csv(FIXTURES / "bom_empty.csv")
        assert lines == []


class TestBomCsvLineDataclass:
    def test_immutable(self):
        line = BomCsvLine(line_number=1, mfg="A", mpn="B", ptype="C", quantity=5)
        with pytest.raises(AttributeError):
            line.mpn = "X"

    def test_equality(self):
        a = BomCsvLine(line_number=1, mfg="A", mpn="B", ptype="C", quantity=5)
        b = BomCsvLine(line_number=1, mfg="A", mpn="B", ptype="C", quantity=5)
        assert a == b

    def test_repr(self):
        line = BomCsvLine(line_number=1, mfg="Acme", mpn="R100K", ptype="resistor", quantity=10)
        r = repr(line)
        assert "R100K" in r
        assert "resistor" in r
