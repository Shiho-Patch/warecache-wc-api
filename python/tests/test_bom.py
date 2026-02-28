# Copyright 2024 Slant Tech
# SPDX-License-Identifier: GPL-3.0-only
"""Tests for the Bom wrapper."""

import pytest

from wc_api import Bom, WarecacheAPIError


class TestBomCreation:
    def test_create(self):
        with Bom(name="test-bom") as b:
            assert b.name == "test-bom"
            assert b.ipn is not None


class TestBomVersions:
    def test_add_version(self, sample_bom):
        assert sample_bom.version_count >= 1
        assert "1.0" in sample_bom.version_names()

    def test_latest_version(self, sample_bom):
        assert sample_bom.latest_version == "1.0"

    def test_add_multiple_versions(self, sample_bom):
        sample_bom.add_version("2.0")
        names = sample_bom.version_names()
        assert "1.0" in names
        assert "2.0" in names

    def test_remove_version(self, sample_bom):
        sample_bom.add_version("temp")
        sample_bom.remove_version("temp")
        assert "temp" not in sample_bom.version_names()


class TestBomItems:
    def test_add_item(self, sample_bom):
        sample_bom.add_item("1.0", "resistor", 1, 10)
        assert sample_bom.version_item_count("1.0") == 1

    def test_get_item(self, sample_bom):
        sample_bom.add_item("1.0", "capacitor", 42, 5)
        item = sample_bom.get_item("1.0", 0)
        assert item.ipn == 42
        assert item.quantity == 5
        assert item.ptype == "capacitor"

    def test_edit_item(self, sample_bom):
        sample_bom.add_item("1.0", "resistor", 1, 10)
        sample_bom.edit_item("1.0", "resistor", 1, 20)
        item = sample_bom.get_item("1.0", 0)
        assert item.quantity == 20

    def test_remove_item(self, sample_bom):
        sample_bom.add_item("1.0", "resistor", 99, 1)
        sample_bom.remove_item("1.0", "resistor", 99)
        assert sample_bom.version_item_count("1.0") == 0


class TestBomJson:
    def test_roundtrip(self, sample_bom):
        sample_bom.add_item("1.0", "resistor", 1, 10)
        json_str = sample_bom.to_json()
        assert isinstance(json_str, str)

        restored = Bom.from_json(json_str)
        assert restored.name == sample_bom.name
        restored.close()


class TestBomTimestamps:
    def test_timestamps(self, sample_bom):
        assert isinstance(sample_bom.time_created, int)
        assert isinstance(sample_bom.time_modified, int)

    def test_timestamps_nonzero(self, sample_bom):
        assert sample_bom.time_created > 0
        assert sample_bom.time_modified > 0

    def test_version_time_created(self, sample_bom):
        vtc = sample_bom.version_time_created("1.0")
        assert vtc > 0

    def test_version_time_created_nonexistent(self, sample_bom):
        vtc = sample_bom.version_time_created("9.9.9")
        assert vtc == 0


class TestBomLifecycle:
    def test_context_manager(self):
        with Bom(name="ctx-bom") as b:
            _ = b.ipn
        with pytest.raises(WarecacheAPIError):
            _ = b.ipn

    def test_double_close(self):
        b = Bom(name="dbl-bom")
        b.close()
        b.close()  # should not raise

    def test_repr(self, sample_bom):
        r = repr(sample_bom)
        assert "Bom(" in r
        assert "main-board-bom" in r

    def test_repr_after_close(self):
        b = Bom(name="freed-bom")
        b.close()
        assert "freed" in repr(b)
