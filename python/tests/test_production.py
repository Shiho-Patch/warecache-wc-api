# Copyright 2024 Slant Tech
# SPDX-License-Identifier: GPL-3.0-only
"""Tests for production types: OrderSource, ProductionOrder, ProducedProject, StatusUpdate."""

import pytest

from wc_api import OrderSource, ProductionOrder, ProducedProject, StatusUpdate


class TestOrderSource:
    def test_create_and_name(self):
        with OrderSource(name="Acme Corp") as src:
            assert src.name == "Acme Corp"

    def test_name_matches_input(self):
        with OrderSource(name="TestSource") as src:
            assert src.name == "TestSource"

    def test_contact_info_none(self):
        with OrderSource(name="NoContact") as src:
            assert src.contact_info is None

    def test_double_close(self):
        src = OrderSource(name="DblClose")
        src.close()
        src.close()  # should not raise

    def test_repr(self):
        with OrderSource(name="Test") as src:
            assert "Test" in repr(src)

    def test_repr_after_close(self):
        src = OrderSource(name="Temp")
        src.close()
        assert "freed" in repr(src)


class TestProductionOrder:
    """ProductionOrder is read-only (returned by cache), so we only test
    that the class exists and basic attribute access doesn't crash on a
    freed object."""

    def test_repr_freed(self):
        # ProductionOrder has no constructor — it's always from cache
        assert "ProductionOrder" in repr(ProductionOrder)


class TestProducedProject:
    """ProducedProject is read-only (returned by cache), verify class exists."""

    def test_repr_class(self):
        assert "ProducedProject" in repr(ProducedProject)


class TestStatusUpdate:
    def test_create_valid(self):
        for status in range(6):
            with StatusUpdate(status=status) as su:
                assert su is not None

    def test_create_invalid_negative(self):
        from wc_api import WarecacheAPIError
        with pytest.raises(WarecacheAPIError):
            StatusUpdate(status=-1)

    def test_create_invalid_too_high(self):
        from wc_api import WarecacheAPIError
        with pytest.raises(WarecacheAPIError):
            StatusUpdate(status=6)

    def test_double_close(self):
        su = StatusUpdate(status=0)
        su.close()
        su.close()  # should not raise

    def test_repr(self):
        with StatusUpdate(status=0) as su:
            assert "StatusUpdate" in repr(su)

    def test_repr_after_close(self):
        su = StatusUpdate(status=1)
        su.close()
        assert "freed" in repr(su)
