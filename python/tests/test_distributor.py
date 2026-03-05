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
