# Copyright 2024 Slant Tech
# SPDX-License-Identifier: GPL-3.0-only
"""Tests for the Part wrapper."""

import pytest

from wc_api import (
    Lifecycle, Part, WarecacheAPIError,
    sort_parts_by_ipn, sort_parts_by_mfg, sort_parts_by_mpn, sort_parts_by_status,
)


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

    def test_timestamps_nonzero(self, sample_part):
        assert sample_part.time_created > 0
        assert sample_part.time_modified > 0

    def test_set_ipn(self, sample_part):
        sample_part.ipn = 12345
        assert sample_part.ipn == 12345

    def test_prj_version_unlinked(self, sample_part):
        # Unlinked part should return None for prj_version
        assert sample_part.prj_version is None

    def test_prj_ipn_unlinked(self, sample_part):
        # Unlinked part should return -1 for prj_ipn
        assert sample_part.prj_ipn == -1

    def test_lifecycle(self, sample_part):
        lc = sample_part.lifecycle
        assert isinstance(lc, int)
        assert lc >= 0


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

    def test_remove_distributor(self, sample_part):
        sample_part.add_distributor("ToRemove", "TR-001")
        assert "ToRemove" in sample_part.distributor_names()
        sample_part.remove_distributor("ToRemove")
        assert "ToRemove" not in sample_part.distributor_names()

    def test_remove_price_break(self, sample_part):
        sample_part.add_distributor("PBDist", "PB-001")
        sample_part.add_price_break("PBDist", 0.50, 10)
        sample_part.add_price_break("PBDist", 0.25, 100)
        sample_part.remove_price_break("PBDist", 10)
        # Only the 100-qty break should remain
        quantities = sample_part.get_price_break_quantities("PBDist")
        assert 10 not in quantities
        assert 100 in quantities

    def test_get_price_break_len(self, sample_part):
        sample_part.add_distributor("LenDist", "LD-001")
        assert sample_part.get_price_break_len("LenDist") == 0
        sample_part.add_price_break("LenDist", 1.0, 1)
        assert sample_part.get_price_break_len("LenDist") == 1

    def test_get_price_break_quantities(self, sample_part):
        sample_part.add_distributor("QDist", "QD-001")
        sample_part.add_price_break("QDist", 0.50, 10)
        sample_part.add_price_break("QDist", 0.30, 50)
        quantities = sample_part.get_price_break_quantities("QDist")
        assert 10 in quantities
        assert 50 in quantities

    def test_get_moq(self, sample_part):
        sample_part.add_distributor("MOQDist", "MQ-001")
        sample_part.add_price_break("MOQDist", 1.0, 5)
        sample_part.add_price_break("MOQDist", 0.5, 100)
        moq = sample_part.get_moq("MOQDist")
        assert moq == 5

    def test_get_overall_moq(self, sample_part):
        sample_part.add_distributor("OverallDist", "OV-001")
        sample_part.add_price_break("OverallDist", 1.0, 25)
        q, name = sample_part.get_overall_moq()
        assert isinstance(q, int)
        assert q > 0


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

    def test_repr_after_close(self):
        p = Part(q=1, ptype="test")
        p.close()
        assert "freed" in repr(p)


class TestPartSort:
    def test_sort_by_ipn(self):
        parts = [
            Part(q=1, ptype="r", mpn="A", mfg="X"),
            Part(q=1, ptype="r", mpn="B", mfg="Y"),
        ]
        parts[0].ipn = 200
        parts[1].ipn = 100
        sort_parts_by_ipn(parts)
        assert parts[0].ipn <= parts[1].ipn
        for p in parts:
            p.close()

    def test_sort_by_mfg(self):
        parts = [
            Part(q=1, ptype="r", mpn="A", mfg="Zebra"),
            Part(q=1, ptype="r", mpn="B", mfg="Alpha"),
        ]
        sort_parts_by_mfg(parts)
        mfgs = [p.mfg for p in parts]
        assert mfgs == sorted(mfgs)
        for p in parts:
            p.close()

    def test_sort_by_mpn(self):
        parts = [
            Part(q=1, ptype="r", mpn="ZZZ", mfg="X"),
            Part(q=1, ptype="r", mpn="AAA", mfg="X"),
        ]
        sort_parts_by_mpn(parts)
        mpns = [p.mpn for p in parts]
        assert mpns == sorted(mpns)
        for p in parts:
            p.close()

    def test_sort_by_status(self):
        parts = [
            Part(q=1, ptype="r", mpn="A", mfg="X", status=Lifecycle.Obsolete),
            Part(q=1, ptype="r", mpn="B", mfg="X", status=Lifecycle.Production),
        ]
        sort_parts_by_status(parts)
        statuses = [p.status.value for p in parts]
        assert statuses == sorted(statuses)
        for p in parts:
            p.close()

    def test_sort_empty_list(self):
        sort_parts_by_ipn([])
        sort_parts_by_mfg([])
        sort_parts_by_mpn([])
        sort_parts_by_status([])
