# Copyright 2024 Slant Tech
# SPDX-License-Identifier: GPL-3.0-only
"""Tests for the Part wrapper."""

import pytest

from wc_api import Lifecycle, Part, WarecacheAPIError


class TestPartCreation:
    def test_create_default(self):
        with Part() as p:
            assert p.ipn is not None
            assert p.quantity == 0

    def test_create_with_args(self):
        with Part(q=50, mpn="TEST-001", mfg="Acme", ptype="capacitor", status=Lifecycle.Production) as p:
            assert p.mpn == "TEST-001"
            assert p.mfg == "Acme"
            assert p.ptype == "capacitor"
            assert p.quantity == 50
            assert p.status == Lifecycle.Production


class TestPartProperties:
    def test_set_mpn(self, sample_part):
        sample_part.mpn = "CHANGED-001"
        assert sample_part.mpn == "CHANGED-001"

    def test_set_mfg(self, sample_part):
        sample_part.mfg = "NewMfg"
        assert sample_part.mfg == "NewMfg"

    def test_set_ptype(self, sample_part):
        sample_part.ptype = "capacitor"
        assert sample_part.ptype == "capacitor"

    def test_set_status(self, sample_part):
        sample_part.status = Lifecycle.Obsolete
        assert sample_part.status == Lifecycle.Obsolete

    def test_timestamps_exist(self, sample_part):
        assert isinstance(sample_part.time_created, int)
        assert isinstance(sample_part.time_modified, int)


class TestPartInfo:
    def test_add_get_info(self, sample_part):
        sample_part.add_info("voltage", "3.3V")
        assert sample_part.get_info("voltage") == "3.3V"

    def test_info_keys(self, sample_part):
        sample_part.add_info("k1", "v1")
        sample_part.add_info("k2", "v2")
        keys = sample_part.info_keys()
        assert "k1" in keys
        assert "k2" in keys

    def test_remove_info(self, sample_part):
        sample_part.add_info("temp", "remove_me")
        sample_part.remove_info("temp")
        assert sample_part.get_info("temp") is None

    def test_info_len(self, sample_part):
        initial = sample_part.info_len
        sample_part.add_info("x", "y")
        assert sample_part.info_len == initial + 1


class TestPartDistributors:
    def test_add_distributor(self, sample_part):
        sample_part.add_distributor("DigiKey", "DK-123")
        assert sample_part.distributor_count >= 1

    def test_distributor_names(self, sample_part):
        sample_part.add_distributor("Mouser", "MS-456")
        names = sample_part.distributor_names()
        assert "Mouser" in names

    def test_price_break(self, sample_part):
        sample_part.add_distributor("DigiKey", "DK-PB")
        sample_part.add_price_break("DigiKey", 0.10, 100)
        price = sample_part.get_price_break("DigiKey", 100)
        assert price == pytest.approx(0.10, abs=1e-6)

    def test_get_distributor_pn(self, sample_part):
        sample_part.add_distributor("Farnell", "F-789")
        pn = sample_part.get_distributor_pn("Farnell")
        assert pn == "F-789"


class TestPartJson:
    def test_roundtrip(self, sample_part):
        json_str = sample_part.to_json()
        assert isinstance(json_str, str)
        assert len(json_str) > 10

        restored = Part.from_json(json_str)
        assert restored.mpn == sample_part.mpn
        assert restored.mfg == sample_part.mfg
        restored.close()


class TestPartLifecycle:
    def test_context_manager(self):
        with Part(q=1, ptype="test") as p:
            _ = p.ipn
        # After exiting, the part should be freed
        with pytest.raises(WarecacheAPIError):
            _ = p.ipn

    def test_double_close(self):
        p = Part(q=1, ptype="test")
        p.close()
        p.close()  # should not raise

    def test_repr(self, sample_part):
        r = repr(sample_part)
        assert "Part(" in r
        assert "RC0402" in r
