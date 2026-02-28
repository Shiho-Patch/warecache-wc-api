# Copyright 2024 Slant Tech
# SPDX-License-Identifier: GPL-3.0-only
"""Tests for the Container wrapper."""

import pytest

from wc_api import Container, WarecacheAPIError


class TestContainerCreation:
    def test_create_default(self):
        with Container(serial="CTR-001", xmax=3, ymax=3) as c:
            assert c is not None

    def test_create_dimensions(self):
        with Container(serial="CTR-DIM", xmax=5, ymax=8) as c:
            assert c.dimension_x == 5
            assert c.dimension_y == 8


class TestContainerGetters:
    def test_serial(self):
        with Container(serial="CTR-SN-001", xmax=2, ymax=2) as c:
            assert c.serial == "CTR-SN-001"

    def test_ipn(self):
        with Container(serial="CTR-IPN", xmax=1, ymax=1) as c:
            assert isinstance(c.ipn, int)

    def test_location_default(self):
        with Container(serial="CTR-LOC", xmax=1, ymax=1) as c:
            loc = c.location
            # Default location is empty string (returned as non-None)
            assert loc is not None

    def test_container_type_default(self):
        with Container(serial="CTR-TYPE", xmax=1, ymax=1) as c:
            ct = c.container_type
            assert ct is not None


class TestContainerLifecycle:
    def test_context_manager(self):
        with Container(serial="CTR-CTX", xmax=2, ymax=2) as c:
            _ = c.ipn
        with pytest.raises(WarecacheAPIError):
            _ = c.ipn

    def test_double_close(self):
        c = Container(serial="CTR-DBL", xmax=1, ymax=1)
        c.close()
        c.close()  # should not raise

    def test_repr(self):
        with Container(serial="CTR-REPR", xmax=1, ymax=1) as c:
            r = repr(c)
            assert "Container(" in r
            assert "CTR-REPR" in r

    def test_repr_after_close(self):
        c = Container(serial="CTR-FREED", xmax=1, ymax=1)
        c.close()
        assert "freed" in repr(c)
