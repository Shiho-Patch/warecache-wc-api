# Copyright 2024 Slant Tech
# SPDX-License-Identifier: GPL-3.0-only
"""Tests for the Sensor wrapper."""

import pytest

from wc_api import Sensor, WarecacheAPIError


class TestSensorCreation:
    def test_create_with_serial(self):
        with Sensor(serial="SN-001", quantity=10) as s:
            assert s is not None

    def test_create_default(self):
        with Sensor() as s:
            assert s is not None


class TestSensorGetters:
    def test_serial(self):
        with Sensor(serial="SN-TEST", quantity=5) as s:
            assert s.serial == "SN-TEST"

    def test_quantity(self):
        with Sensor(serial="SN-QTY", quantity=42) as s:
            assert s.quantity == 42

    def test_last_updated(self):
        with Sensor(serial="SN-LU", quantity=1) as s:
            assert isinstance(s.last_updated, int)

    def test_first_registered(self):
        with Sensor(serial="SN-FR", quantity=1) as s:
            assert isinstance(s.first_registered, int)

    def test_is_registered_default(self):
        with Sensor(serial="SN-REG", quantity=1) as s:
            # Newly created sensor should not be registered
            assert s.is_registered is False

    def test_sensor_type_default(self):
        with Sensor(serial="SN-TYPE", quantity=1) as s:
            st = s.sensor_type
            # Default sensor type is empty string
            assert st is not None

    def test_part_type_unregistered(self):
        with Sensor(serial="SN-PT", quantity=1) as s:
            # Unregistered sensor should have no part type
            assert s.part_type is None

    def test_part_ipn_unregistered(self):
        with Sensor(serial="SN-PIPN", quantity=1) as s:
            # Unregistered sensor should return -1 for part_ipn
            assert s.part_ipn == -1


class TestSensorLifecycle:
    def test_context_manager(self):
        with Sensor(serial="SN-CTX", quantity=1) as s:
            _ = s.quantity
        with pytest.raises(WarecacheAPIError):
            _ = s.quantity

    def test_double_close(self):
        s = Sensor(serial="SN-DBL", quantity=1)
        s.close()
        s.close()  # should not raise

    def test_repr(self):
        with Sensor(serial="SN-REPR", quantity=5) as s:
            r = repr(s)
            assert "Sensor(" in r
            assert "SN-REPR" in r

    def test_repr_after_close(self):
        s = Sensor(serial="SN-FREED", quantity=1)
        s.close()
        assert "freed" in repr(s)
