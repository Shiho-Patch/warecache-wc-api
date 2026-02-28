# Copyright 2024 Slant Tech
# SPDX-License-Identifier: GPL-3.0-only
"""Tests for the DataCache wrapper.

Most cache operations need a running warecache server and are marked as
integration tests.  The unit tests here verify object lifecycle and local-only
operations.
"""

import os

import pytest

from wc_api import (
    ApiTokenRequest, ApiTokenResponse, ApiTokenInfo,
    Bom, ConfigFfi, DataCache, Lifecycle, Part, Prj, WarecacheAPIError,
)


class TestCacheCreation:
    def test_create_default(self):
        with DataCache() as c:
            assert c is not None

    def test_create_with_config(self):
        cfg = ConfigFfi(base_url="10.0.0.1", port=9000, https=True, version="v2")
        with DataCache(config=cfg) as c:
            got = c.get_config()
            assert got is not None
            assert got.base_url == "10.0.0.1"
            assert got.port == 9000

    def test_context_manager(self):
        c = DataCache()
        c.close()
        with pytest.raises(WarecacheAPIError):
            c.part_type_names()


class TestCachePartTypes:
    def test_add_and_list(self, cache):
        cache.add_part_type("resistor", 512)
        names = cache.part_type_names()
        assert "resistor" in names
        assert cache.part_type_count >= 1

    def test_remove_part_type(self, cache):
        cache.add_part_type("temp_type", 64)
        cache.remove_part_type("temp_type")
        assert "temp_type" not in cache.part_type_names()


@pytest.mark.integration
class TestCachePartCrud:
    """Part CRUD requires authentication (server token)."""

    def test_add_get_part(self, auth_cache):
        auth_cache.add_part_type("cap", 256)
        p = Part(q=10, ptype="cap", mpn="CAP-001", mfg="TDK")
        ipn = auth_cache.add_part("cap", p)
        assert ipn > 0

        got = auth_cache.get_part("cap", ipn)
        assert got.mpn == "CAP-001"
        p.close()

    def test_get_part_from_mpn(self, auth_cache):
        auth_cache.add_part_type("res", 256)
        p = Part(q=5, ptype="res", mpn="RES-UNIQUE", mfg="Vishay")
        auth_cache.add_part("res", p)

        got = auth_cache.get_part_from_mpn("res", "RES-UNIQUE")
        assert got.mfg == "Vishay"
        p.close()

    def test_remove_part(self, auth_cache):
        auth_cache.add_part_type("ind", 256)
        p = Part(q=1, ptype="ind", mpn="IND-RM", mfg="Wurth")
        ipn = auth_cache.add_part("ind", p)
        auth_cache.remove_part("ind", ipn)
        p.close()


class TestCacheSelection:
    def test_select_part_type(self, cache):
        cache.add_part_type("sel_test", 64)
        cache.select_part_type("sel_test")
        assert cache.is_selected_part_type("sel_test")
        assert cache.get_selected_part_type() == "sel_test"
        cache.unselect_part_type()

    def test_unselect_all(self, cache):
        cache.add_part_type("sel2", 64)
        cache.select_part_type("sel2")
        cache.unselect_all()


@pytest.mark.integration
class TestCacheIntegration:
    """These tests require a running warecache server."""

    def test_init_and_login(self):
        host = os.environ.get("WC_TEST_HOST", "localhost")
        port = int(os.environ.get("WC_TEST_PORT", "8118"))
        cfg = ConfigFfi(base_url=host, port=port, https=False)
        with DataCache(config=cfg) as c:
            c.login("admin", "admin")
            c.init()

    def test_server_health(self):
        host = os.environ.get("WC_TEST_HOST", "localhost")
        port = int(os.environ.get("WC_TEST_PORT", "8118"))
        cfg = ConfigFfi(base_url=host, port=port, https=False)
        assert DataCache.check_server_static(cfg) is True


@pytest.mark.integration
class TestCacheApiTokenCrud:
    """API token CRUD via the DataCache FFI layer."""

    def test_create_list_revoke(self, auth_cache):
        # Defensively clean up from previous runs
        try:
            auth_cache.revoke_api_token("py-test-token")
        except WarecacheAPIError:
            pass

        # Create
        req = ApiTokenRequest(label="py-test-token")
        resp = auth_cache.create_api_token(req)
        assert resp.label == "py-test-token"
        assert resp.token is not None and len(resp.token) > 0
        assert resp.created_at > 0
        req.close()

        # List — verify present
        tokens = auth_cache.list_api_tokens()
        labels = [t.label for t in tokens]
        assert "py-test-token" in labels

        # Revoke
        auth_cache.revoke_api_token("py-test-token")

        # List — verify absent
        tokens2 = auth_cache.list_api_tokens()
        labels2 = [t.label for t in tokens2]
        assert "py-test-token" not in labels2

        resp.close()

    def test_revoke_nonexistent_raises(self, auth_cache):
        with pytest.raises(WarecacheAPIError):
            auth_cache.revoke_api_token("nonexistent-token-xyz-12345")


class TestRetrySmoke:
    """Verify the retry wrapper is transparent through the FFI boundary."""

    def test_bad_port_returns_false(self):
        """A bad port guarantees connection failure; with_retry should surface
        the error (not crash or hang) just like before."""
        cfg = ConfigFfi(base_url="localhost", port=1, https=False)
        assert DataCache.check_server_static(cfg) is False
