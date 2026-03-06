# Copyright 2024 Slant Tech
# SPDX-License-Identifier: GPL-3.0-only
"""Tests for distributor types: Distributor, FieldMap, DiscoveryResult."""

import pytest

from wc_api import Distributor, FieldMap, DiscoveryResult, WarecacheAPIError


# ─── Unit tests (no server) ──────────────────────────────────


class TestDistributorClass:
    """Distributor is read-only (returned by cache) — verify class exists
    and repr is sane."""

    def test_repr_class(self):
        assert "Distributor" in repr(Distributor)


class TestFieldMapClass:
    def test_repr_class(self):
        assert "FieldMap" in repr(FieldMap)


class TestDiscoveryResultClass:
    def test_repr_class(self):
        assert "DiscoveryResult" in repr(DiscoveryResult)


# ─── Integration tests (server required) ─────────────────────


@pytest.mark.integration
class TestCacheDistributorOps:
    def test_get_all_distributors(self, auth_cache):
        dists = auth_cache.get_all_distributors()
        assert isinstance(dists, list)
        for d in dists:
            assert isinstance(d.id, int)
            assert d.name is not None
            assert d.plugin is not None
            d.close()

    def test_add_get_remove_distributor(self, auth_cache):
        name = "PyTestDistWrapper"
        try:
            auth_cache.add_distributor(name, "none")
        except WarecacheAPIError:
            pass  # may already exist

        # get_all — find ours
        dists = auth_cache.get_all_distributors()
        found = False
        for d in dists:
            if d.name == name:
                found = True
                assert d.id > 0
                assert d.plugin == "none"
                assert isinstance(d.plugin_enabled, bool)
                # last_synced may be None for a fresh dist
                assert d.last_synced is None or isinstance(d.last_synced, str)
            d.close()
        assert found, f"'{name}' not found in get_all_distributors"

        # get_distributor by name
        single = auth_cache.get_distributor(name)
        assert single.name == name
        assert "Distributor" in repr(single)
        single.close()

        # repr after close
        assert "freed" in repr(single)

        # remove
        auth_cache.remove_distributor(name)

        # verify gone
        dists2 = auth_cache.get_all_distributors()
        for d in dists2:
            assert d.name != name
            d.close()

    def test_distributor_plugin_enabled_field(self, auth_cache):
        dists = auth_cache.get_all_distributors()
        for d in dists:
            assert isinstance(d.plugin_enabled, bool)
            d.close()

    def test_distributor_last_synced_field(self, auth_cache):
        dists = auth_cache.get_all_distributors()
        for d in dists:
            ls = d.last_synced
            assert ls is None or isinstance(ls, str)
            d.close()

    def test_distributor_part_types_field(self, auth_cache):
        dists = auth_cache.get_all_distributors()
        for d in dists:
            pt = d.part_types
            assert isinstance(pt, list)
            for s in pt:
                assert isinstance(s, str)
            d.close()


@pytest.mark.integration
class TestCacheEditDistributor:
    def test_edit_distributor_plugin_enabled(self, auth_cache):
        name = "PyTestEditDist"
        try:
            auth_cache.add_distributor(name, "none")
        except WarecacheAPIError:
            pass

        updated = auth_cache.edit_distributor(name, plugin_enabled=True)
        assert updated.name == name
        assert updated.plugin_enabled is True
        updated.close()

        # Verify via get
        fetched = auth_cache.get_distributor(name)
        assert fetched.plugin_enabled is True
        fetched.close()

        auth_cache.remove_distributor(name)

    def test_edit_distributor_part_types(self, auth_cache):
        name = "PyTestEditDistPT"
        try:
            auth_cache.add_distributor(name, "none")
        except WarecacheAPIError:
            pass

        # Get available part type names
        ptype_names = auth_cache.part_type_names()
        if len(ptype_names) > 0:
            updated = auth_cache.edit_distributor(name, part_types=[ptype_names[0]])
            pt = updated.part_types
            assert len(pt) >= 1
            updated.close()

        auth_cache.remove_distributor(name)

    def test_edit_field_mapping(self, auth_cache):
        name = "PyTestEditFM"
        try:
            auth_cache.add_distributor(name, "none")
        except WarecacheAPIError:
            pass

        # Find a part type that has >= 2 info keys (wc_fields)
        ptype_names = auth_cache.part_type_names()
        ptype_for_map = None
        wc_fields = []
        for pt in ptype_names:
            keys = auth_cache.part_type_info_keys(pt)
            if len(keys) >= 2:
                ptype_for_map = pt
                wc_fields = keys
                break

        if ptype_for_map is None:
            auth_cache.remove_distributor(name)
            pytest.skip("No part type with >= 2 info keys found")

        # Link the part type to the distributor
        auth_cache.edit_distributor(name, part_types=[ptype_for_map]).close()

        # Use a synthetic dist_field (server accepts any name)
        dist_field = "TestDistField"

        # Create a mapping
        auth_cache.create_field_mapping(name, ptype_for_map, dist_field, wc_fields[0])

        # Edit it — change wc_field
        edited = auth_cache.edit_field_mapping(name, ptype_for_map, dist_field, wc_fields[1])
        assert edited.wc_field_name == wc_fields[1]
        edited.close()

        auth_cache.remove_distributor(name)


@pytest.mark.integration
class TestCacheFieldMappingOps:
    def test_discover_fields(self, auth_cache):
        name = "PyTestDiscoverDist"
        try:
            auth_cache.add_distributor(name, "none")
        except WarecacheAPIError:
            pass

        results = auth_cache.discover_fields(name)
        assert isinstance(results, list)
        for r in results:
            assert r.ptype_name is not None
            assert isinstance(r.ptype_id, int)
            assert isinstance(r.dist_fields(), list)
            assert isinstance(r.wc_fields(), list)
            assert isinstance(r.mapping_count, int)
            r.close()

        auth_cache.remove_distributor(name)

    def test_trigger_sync(self, auth_cache):
        name = "PyTestSyncDist"
        try:
            auth_cache.add_distributor(name, "none")
        except WarecacheAPIError:
            pass

        # trigger_sync returns bool — may be false if plugin is "none"
        result = auth_cache.trigger_sync(name)
        assert isinstance(result, bool)

        auth_cache.remove_distributor(name)
