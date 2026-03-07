# Copyright 2024 Slant Tech
# SPDX-License-Identifier: GPL-3.0-only
"""Tests for the DataCache wrapper.

Most cache operations need a running warecache server and are marked as
integration tests.  The unit tests here verify object lifecycle and local-only
operations.
"""

import os
import tempfile

import pytest

from wc_api import (
    ApiTokenRequest, ApiTokenResponse, ApiTokenInfo,
    Bom, ConfigFfi, DataCache, Lifecycle, Part, Prj, WarecacheAPIError,
    WarecacheAuthError, WarecacheNotFoundError,
    OrderSource, StatusUpdate,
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
        try:
            auth_cache.add_part_type("cap", 256)
        except WarecacheAPIError:
            pass
        p = Part(q=10, ptype="cap", mpn="CAP-001", mfg="TDK")
        ipn = auth_cache.add_part("cap", p)
        assert ipn > 0

        got = auth_cache.get_part("cap", ipn)
        assert got.mpn == "CAP-001"
        p.close()

    def test_get_part_from_mpn(self, auth_cache):
        try:
            auth_cache.add_part_type("res", 256)
        except WarecacheAPIError:
            pass
        p = Part(q=5, ptype="res", mpn="RES-UNIQUE", mfg="Vishay")
        auth_cache.add_part("res", p)

        got = auth_cache.get_part_from_mpn("res", "RES-UNIQUE")
        assert got.mfg == "Vishay"
        p.close()

    def test_remove_part(self, auth_cache):
        try:
            auth_cache.add_part_type("ind", 256)
        except WarecacheAPIError:
            pass
        p = Part(q=1, ptype="ind", mpn="IND-RM", mfg="Wurth")
        ipn = auth_cache.add_part("ind", p)
        auth_cache.remove_part("ind", ipn)
        p.close()


class TestCacheLocalOps:
    """Local-only cache operations that don't require a server."""

    def test_inv_names_empty(self, cache):
        # Fresh cache should have 0 inv names
        names = cache.get_inv_names()
        assert isinstance(names, list)

    def test_inv_names_after_add(self, cache):
        cache.add_part_type("opamp", 10)
        cache.add_part_type("resistor", 10)
        names = cache.get_inv_names()
        assert len(names) >= 2

    def test_prj_count_local(self, cache):
        assert cache.prj_count == 0

    def test_unselect_part(self, cache):
        cache.add_part_type("opamp", 10)
        cache.select_part_type("opamp")
        cache.unselect_part()
        # Part type should still be selected
        assert cache.is_selected_part_type("opamp")

    def test_status(self, cache):
        s = cache.status
        assert isinstance(s, bool)

    def test_last_updated(self, cache):
        lu = cache.last_updated
        assert isinstance(lu, int)

    def test_part_type_parts_count(self, cache):
        cache.add_part_type("test_ptype", 10)
        assert cache.part_type_parts_count("test_ptype") == 0

    def test_repr(self, cache):
        r = repr(cache)
        assert "DataCache(" in r

    def test_repr_after_close(self):
        c = DataCache()
        c.close()
        assert "freed" in repr(c)

    def test_double_close(self):
        c = DataCache()
        c.close()
        c.close()  # should not raise


class TestCacheConfig:
    def test_update_config(self, cache):
        new_cfg = ConfigFfi(base_url="newhost.example.com", port=9999, https=True, version="v2")
        cache.update_config(new_cfg)
        got = cache.get_config()
        assert got is not None
        assert got.https is True
        assert got.port == 9999


class TestCacheAuth:
    """Auth tests that run against a local cache (no server needed for some)."""

    def test_check_login_fresh(self, cache):
        # Fresh cache should not be logged in — just verify no crash
        # check_login is not exposed as a direct method but we test token state
        assert cache.is_token_expired is True

    def test_token_remaining_fresh(self, cache):
        assert cache.token_remaining_seconds == -1

    def test_invalidate_login_no_crash(self):
        """Calling invalidate on a cache that was never logged in should not crash."""
        from wc_api._ffi import lib
        c = DataCache()
        lib.cache_invalidate_login(c.raw)
        c.close()


class TestCacheClearOps:
    def test_clear(self, cache):
        cache.add_part_type("clear_test", 10)
        cache.clear()
        # After clear, part types should be gone
        assert cache.part_type_count == 0

    def test_mark_clear(self, cache):
        cache.add_part_type("mark_test", 10)
        cache.mark_clear()


class TestCachePersistence:
    def test_dump_and_load(self, cache):
        cache.add_part_type("persist_opamp", 10)
        cache.add_part_type("persist_res", 20)

        with tempfile.NamedTemporaryFile(suffix=".json", delete=False) as f:
            filepath = f.name

        try:
            cache.dump_to_file(filepath)

            cache2 = DataCache()
            cache2.load_from_file(filepath)
            assert cache2.part_type_count >= 2
            cache2.close()
        finally:
            os.unlink(filepath)


class TestCacheSearchLocal:
    def test_search_ptype(self, cache):
        cache.add_part_type("capacitor", 10)
        cache.add_part_type("connector", 10)
        results = cache.search_ptype("cap")
        assert "capacitor" in results

    def test_search_ptype_no_match(self, cache):
        results = cache.search_ptype("XXXXNONEXISTENTXXXX")
        assert len(results) == 0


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

    def test_get_selected_part_none(self, cache):
        # Nothing selected, should return None
        assert cache.get_selected_part() is None

    def test_get_selected_bom_none(self, cache):
        assert cache.get_selected_bom() is None

    def test_get_selected_prj_none(self, cache):
        assert cache.get_selected_prj() is None

    def test_get_selected_container_none(self, cache):
        assert cache.get_selected_container() is None

    def test_get_selected_sensor_none(self, cache):
        assert cache.get_selected_sensor() is None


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
        import time
        label = f"py-test-{int(time.time())}"

        # Create
        req = ApiTokenRequest(label=label)
        resp = auth_cache.create_api_token(req)
        assert resp.label == label
        assert resp.token is not None and len(resp.token) > 0
        assert resp.created_at > 0
        req.close()

        # List — verify present and not revoked
        tokens = auth_cache.list_api_tokens()
        found = [t for t in tokens if t.label == label]
        assert len(found) == 1
        assert not found[0].revoked
        assert found[0].revoked_at == 0

        # Revoke
        auth_cache.revoke_api_token(label)

        # List — verify token is now revoked
        tokens2 = auth_cache.list_api_tokens()
        found2 = [t for t in tokens2 if t.label == label]
        assert len(found2) == 1
        assert found2[0].revoked
        assert found2[0].revoked_at > 0

        resp.close()

    def test_revoke_nonexistent_raises(self, auth_cache):
        with pytest.raises(WarecacheAPIError):
            auth_cache.revoke_api_token("nonexistent-token-xyz-12345")


@pytest.mark.integration
class TestCachePartEdit:
    def test_edit_part_status(self, auth_cache):
        try:
            auth_cache.add_part_type("edit_test", 256)
        except WarecacheAPIError:
            pass
        p = Part(q=10, ptype="edit_test", mpn="EDIT-001", mfg="TestMfg", status=Lifecycle.Production)
        ipn = auth_cache.add_part("edit_test", p)
        if ipn == 0:
            got = auth_cache.get_part_from_mpn("edit_test", "EDIT-001")
            ipn = got.ipn
        else:
            got = auth_cache.get_part("edit_test", ipn)

        got_part = auth_cache.get_part("edit_test", ipn)
        got_part.ipn = ipn
        got_part.status = Lifecycle.Nrnd
        auth_cache.edit_part("edit_test", got_part)

        fetched = auth_cache.get_part("edit_test", ipn)
        assert fetched.status == Lifecycle.Nrnd
        p.close()

        auth_cache.remove_part("edit_test", ipn)
        auth_cache.remove_part_type("edit_test")


@pytest.mark.integration
class TestCachePartLookup:
    def test_get_part_from_mpn(self, auth_cache):
        try:
            auth_cache.add_part_type("lookup_test", 256)
        except WarecacheAPIError:
            pass
        p = Part(q=5, ptype="lookup_test", mpn="LOOKUP-001", mfg="TestMfg")
        ipn = auth_cache.add_part("lookup_test", p)
        if ipn == 0:
            found = auth_cache.get_part_from_mpn("lookup_test", "LOOKUP-001")
        else:
            found = auth_cache.get_part_from_mpn("lookup_test", "LOOKUP-001")
        assert found is not None
        assert found.mfg == "TestMfg"
        p.close()

        auth_cache.remove_part("lookup_test", found.ipn)
        auth_cache.remove_part_type("lookup_test")

    def test_get_part_from_mpn_nonexistent(self, auth_cache):
        try:
            auth_cache.add_part_type("lookup_test2", 256)
        except WarecacheAPIError:
            pass
        with pytest.raises(WarecacheNotFoundError):
            auth_cache.get_part_from_mpn("lookup_test2", "DOES_NOT_EXIST_XYZ")

        auth_cache.remove_part_type("lookup_test2")


@pytest.mark.integration
class TestCacheListingOps:
    def test_part_type_names(self, auth_cache):
        names = auth_cache.part_type_names()
        assert isinstance(names, list)
        assert len(names) >= 0

    def test_get_part_ipns(self, auth_cache):
        try:
            auth_cache.add_part_type("list_ipn_test", 256)
        except WarecacheAPIError:
            pass
        p = Part(q=1, ptype="list_ipn_test", mpn="LIST-IPN-001", mfg="TestMfg")
        ipn = auth_cache.add_part("list_ipn_test", p)
        if ipn > 0:
            ipns = auth_cache.get_part_ipns("list_ipn_test")
            assert ipn in ipns
            auth_cache.remove_part("list_ipn_test", ipn)
        p.close()
        auth_cache.remove_part_type("list_ipn_test")

    def test_get_all_parts(self, auth_cache):
        try:
            auth_cache.add_part_type("list_all_test", 256)
        except WarecacheAPIError:
            pass
        p = Part(q=1, ptype="list_all_test", mpn="LIST-ALL-001", mfg="TestMfg")
        ipn = auth_cache.add_part("list_all_test", p)
        all_parts = auth_cache.get_all_parts("list_all_test")
        assert len(all_parts) >= 1
        p.close()

        if ipn > 0:
            auth_cache.remove_part("list_all_test", ipn)
        auth_cache.remove_part_type("list_all_test")

    def test_get_part_mpns(self, auth_cache):
        try:
            auth_cache.add_part_type("list_mpn_test", 256)
        except WarecacheAPIError:
            pass
        p = Part(q=1, ptype="list_mpn_test", mpn="LIST-MPN-001", mfg="TestMfg")
        ipn = auth_cache.add_part("list_mpn_test", p)
        auth_cache.add_part("list_mpn_test", p)
        mpns = auth_cache.get_part_mpns("list_mpn_test")
        assert "LIST-MPN-001" in mpns
        p.close()

        if ipn > 0:
            auth_cache.remove_part("list_mpn_test", ipn)
        auth_cache.remove_part_type("list_mpn_test")

    def test_get_prj_ipns(self, auth_cache):
        ipns = auth_cache.get_prj_ipns()
        assert isinstance(ipns, list)

    def test_get_all_prj_names(self, auth_cache):
        names = auth_cache.get_all_prj_names()
        assert isinstance(names, list)


@pytest.mark.integration
class TestCachePrjCrud:
    def test_add_get_prj(self, auth_cache):
        prj = Prj(name="PyCrudPrj", pn="PY-CRUD-001")
        auth_cache.add_prj(prj)
        ipn = prj.ipn
        assert ipn > 0

        fetched = auth_cache.get_prj(ipn)
        assert fetched.name == "PyCrudPrj"
        auth_cache.remove_prj(ipn)
        prj.close()

    def test_add_prj_version(self, auth_cache):
        prj = Prj(name="PyVerPrj", pn="PY-VER-001")
        prj.add_version("1.0", "TestAuthor")
        auth_cache.add_prj(prj)
        ipn = prj.ipn
        auth_cache.prj_add_version(prj, "1.0")

        fetched = auth_cache.get_prj(ipn)
        assert fetched.version_count >= 1
        auth_cache.remove_prj(ipn)
        prj.close()

    def test_edit_prj(self, auth_cache):
        prj = Prj(name="PyEditPrj", pn="PY-EDIT-001")
        auth_cache.add_prj(prj)
        ipn = prj.ipn
        auth_cache.edit_prj(prj)

        fetched = auth_cache.get_prj(ipn)
        assert fetched.name == "PyEditPrj"
        auth_cache.remove_prj(ipn)
        prj.close()


@pytest.mark.integration
class TestCacheBomCrud:
    def test_add_get_bom(self, auth_cache):
        # BOMs need a project
        prj = Prj(name="PyBomCrudPrj", pn="PY-BOM-CRUD")
        auth_cache.add_prj(prj)
        prj_ipn = prj.ipn

        bom = Bom(name="PyTestBOM", prj_ipn=prj_ipn)
        bom.add_version("1.0")
        ipn = auth_cache.add_bom(bom)
        assert ipn > 0

        fetched = auth_cache.get_bom(ipn)
        assert fetched.name == "PyTestBOM"

        auth_cache.remove_bom(ipn)
        auth_cache.remove_prj(prj_ipn)
        bom.close()
        prj.close()

    def test_bom_count_and_ipns(self, auth_cache):
        count = auth_cache.bom_count
        ipns = auth_cache.get_bom_ipns()
        assert isinstance(count, int)
        assert isinstance(ipns, list)


@pytest.mark.integration
class TestCacheSelectionIntegration:
    def test_select_part(self, auth_cache):
        try:
            auth_cache.add_part_type("sel_part_test", 256)
        except WarecacheAPIError:
            pass
        p = Part(q=1, ptype="sel_part_test", mpn="SEL-PART-001", mfg="TestMfg")
        ipn = auth_cache.add_part("sel_part_test", p)
        if ipn == 0:
            found = auth_cache.get_part_from_mpn("sel_part_test", "SEL-PART-001")
            ipn = found.ipn

        auth_cache.select_part_type("sel_part_test")
        assert auth_cache.is_selected_part_type("sel_part_test")
        assert auth_cache.get_selected_part_type() == "sel_part_test"

        auth_cache.select_part("sel_part_test", ipn)
        assert auth_cache.is_selected_part("sel_part_test", ipn)

        sel = auth_cache.get_selected_part()
        assert sel is not None
        assert sel.ipn == ipn

        auth_cache.unselect_all()
        assert not auth_cache.is_selected_part("sel_part_test", ipn)
        p.close()

        auth_cache.remove_part("sel_part_test", ipn)
        auth_cache.remove_part_type("sel_part_test")

    def test_select_prj(self, auth_cache):
        prj = Prj(name="SelPrjTest", pn="SEL-PRJ-001")
        auth_cache.add_prj(prj)
        ipn = prj.ipn

        auth_cache.select_prj(ipn)
        assert auth_cache.is_selected_prj(ipn)

        sel = auth_cache.get_selected_prj()
        assert sel is not None
        assert sel.ipn == ipn

        auth_cache.unselect_prj()
        auth_cache.remove_prj(ipn)
        prj.close()

    def test_select_bom(self, auth_cache):
        prj = Prj(name="SelBomPrj", pn="SEL-BOM-PRJ")
        auth_cache.add_prj(prj)
        prj_ipn = prj.ipn

        bom = Bom(name="SelBomTest", prj_ipn=prj_ipn)
        bom_ipn = auth_cache.add_bom(bom)
        assert bom_ipn > 0

        auth_cache.select_bom(bom_ipn)
        assert auth_cache.is_selected_bom(bom_ipn)

        sel = auth_cache.get_selected_bom()
        assert sel is not None
        assert sel.ipn == bom_ipn

        auth_cache.unselect_bom()

        auth_cache.remove_bom(bom_ipn)
        auth_cache.remove_prj(prj_ipn)
        bom.close()
        prj.close()


@pytest.mark.integration
class TestCacheSearchIntegration:
    def test_search_part_mpn(self, auth_cache):
        try:
            auth_cache.add_part_type("search_mpn_test", 256)
        except WarecacheAPIError:
            pass
        p = Part(q=1, ptype="search_mpn_test", mpn="SRCH-MPN-001", mfg="TestMfg")
        ipn = auth_cache.add_part("search_mpn_test", p)

        results = auth_cache.search_part_mpn("search_mpn_test", "SRCH-MPN")
        assert len(results) >= 1

        empty = auth_cache.search_part_mpn("search_mpn_test", "ZZZNONEXISTENT")
        assert len(empty) == 0
        p.close()

        if ipn > 0:
            auth_cache.remove_part("search_mpn_test", ipn)
        auth_cache.remove_part_type("search_mpn_test")

    def test_search_project_name(self, auth_cache):
        prj = Prj(name="ZzPySearchTestXx", pn="SRCH-PY-001")
        auth_cache.add_prj(prj)
        ipn = prj.ipn

        results = auth_cache.search_project_name("ZzPySearchTest")
        assert len(results) >= 1

        empty = auth_cache.search_project_name("XXXXNONEXISTENTXXXX")
        assert len(empty) == 0

        auth_cache.remove_prj(ipn)
        prj.close()

    def test_search_project_pn(self, auth_cache):
        prj = Prj(name="PnSearchPrj", pn="SRCH-PN-PY-001")
        auth_cache.add_prj(prj)
        ipn = prj.ipn

        results = auth_cache.search_project_pn("SRCH-PN-PY")
        assert len(results) >= 1

        auth_cache.remove_prj(ipn)
        prj.close()

    def test_get_prj_ipn_from_name(self, auth_cache):
        prj = Prj(name="IpnFromNamePrj", pn="IFN-001")
        auth_cache.add_prj(prj)
        expected_ipn = prj.ipn

        found_ipn = auth_cache.get_prj_ipn_from_name("IpnFromNamePrj")
        assert found_ipn == expected_ipn

        auth_cache.remove_prj(expected_ipn)
        prj.close()

    def test_search_bom_name(self, auth_cache):
        prj = Prj(name="BomSearchPrj", pn="BSRCH-PY-001")
        auth_cache.add_prj(prj)
        prj_ipn = prj.ipn

        bom = Bom(name="ZzPyUniqueBomSearch", prj_ipn=prj_ipn)
        bom_ipn = auth_cache.add_bom(bom)
        assert bom_ipn > 0

        results = auth_cache.search_bom_name("ZzPyUniqueBom")
        assert len(results) >= 1

        empty = auth_cache.search_bom_name("XXXXNONEXISTENTXXXX")
        assert len(empty) == 0

        auth_cache.remove_bom(bom_ipn)
        auth_cache.remove_prj(prj_ipn)
        bom.close()
        prj.close()


@pytest.mark.integration
class TestCacheSyncOps:
    def test_sync_incremental(self, auth_cache):
        result = auth_cache.sync_incremental()
        assert isinstance(result, bool)

    def test_last_sync_time(self, auth_cache):
        auth_cache.sync_incremental()
        t = auth_cache.last_sync_time
        assert isinstance(t, int)

    def test_check_sync_needed(self, auth_cache):
        result = auth_cache.check_sync_needed()
        assert isinstance(result, bool)

    def test_update_local(self, auth_cache):
        auth_cache.update_local()

    def test_update_parts(self, auth_cache):
        auth_cache.update_parts()

    def test_update_prjs(self, auth_cache):
        auth_cache.update_prjs()


class TestCacheSyncLocal:
    def test_last_sync_time_zero(self, cache):
        assert cache.last_sync_time == 0


@pytest.mark.integration
class TestCacheTokenManagement:
    def test_token_not_expired_after_login(self, auth_cache):
        assert auth_cache.is_token_expired is False

    def test_token_remaining_positive(self, auth_cache):
        remaining = auth_cache.token_remaining_seconds
        assert remaining > 0


@pytest.mark.integration
class TestCacheToplevelPrjs:
    def test_toplevel_prjs(self, auth_cache):
        prj = Prj(name="ToplevelPyPrj", pn="TOP-PY-001")
        auth_cache.add_prj(prj)
        ipn = prj.ipn

        toplevel = auth_cache.get_all_toplevel_prj()
        assert len(toplevel) >= 1

        toplevel_ipns = auth_cache.get_all_toplevel_prj_ipns()
        assert ipn in toplevel_ipns

        auth_cache.remove_prj(ipn)
        prj.close()


@pytest.mark.integration
class TestCacheContainerSensor:
    def test_container_count(self, auth_cache):
        count = auth_cache.container_count
        assert isinstance(count, int)

    def test_sensor_count(self, auth_cache):
        count = auth_cache.sensor_count
        assert isinstance(count, int)

    def test_get_all_containers(self, auth_cache):
        containers = auth_cache.get_all_containers()
        assert isinstance(containers, list)

    def test_get_all_sensors(self, auth_cache):
        sensors = auth_cache.get_all_sensors()
        assert isinstance(sensors, list)

    def test_container_ipns(self, auth_cache):
        ipns = auth_cache.get_container_ipns()
        assert isinstance(ipns, list)

    def test_container_serials(self, auth_cache):
        serials = auth_cache.get_container_serials()
        assert isinstance(serials, list)

    def test_edit_container_location(self, auth_cache):
        containers = auth_cache.get_all_containers()
        if len(containers) == 0:
            pytest.skip("No containers on server")

        first = containers[0]
        sn = first.serial
        orig_loc = first.location
        for c in containers:
            c.close()

        # Edit location
        edited = auth_cache.edit_container(sn, location="PyTestEditLoc")
        assert edited.location == "PyTestEditLoc"
        edited.close()

        # Verify via get
        fetched = auth_cache.get_all_containers()
        found = False
        for c in fetched:
            if c.serial == sn:
                assert c.location == "PyTestEditLoc"
                found = True
            c.close()
        assert found

        # Restore original location
        restored = auth_cache.edit_container(sn, location=orig_loc)
        restored.close()


@pytest.mark.integration
class TestCacheProductionCrud:
    def test_order_source_crud(self, auth_cache):
        # Create
        try:
            auth_cache.create_order_source("PyTestSource", "py@test.com")
        except WarecacheAPIError:
            pass  # May already exist

        # Get
        src = auth_cache.get_order_source("PyTestSource")
        assert src.name == "PyTestSource"
        src.close()

        # List
        sources = auth_cache.get_all_order_sources()
        names = [s.name for s in sources]
        assert "PyTestSource" in names
        for s in sources:
            s.close()

        # Delete
        auth_cache.delete_order_source("PyTestSource")

    def test_edit_order_source(self, auth_cache):
        name = "PyTestEditSrc"
        try:
            auth_cache.create_order_source(name, "orig@test.com")
        except WarecacheAPIError:
            pass

        # Edit contact info
        updated = auth_cache.edit_order_source(name, name, contact_info="new@test.com")
        assert updated.name == name
        assert updated.contact_info == "new@test.com"
        updated.close()

        # Verify via get
        fetched = auth_cache.get_order_source(name)
        assert fetched.contact_info == "new@test.com"
        fetched.close()

        auth_cache.delete_order_source(name)

    def test_get_all_orders(self, auth_cache):
        orders = auth_cache.get_all_orders()
        assert isinstance(orders, list)
        for o in orders:
            o.close()

    def test_get_all_produced(self, auth_cache):
        produced = auth_cache.get_all_produced()
        assert isinstance(produced, list)
        for p in produced:
            p.close()


@pytest.mark.integration
class TestCacheNewEndpoints:
    """Tests for newly added API endpoints."""

    def test_search_parts_by_mpn(self, auth_cache):
        # Ensure a mock part exists
        try:
            auth_cache.add_part_type("opamp", 256)
        except WarecacheAPIError:
            pass
        part = Part(q=100, ptype="opamp", mpn="OP07CDR", mfg="Texas Instruments",
                    status=Lifecycle.Production)
        ipn = auth_cache.add_part("opamp", part)
        if ipn == 0:
            existing = auth_cache.get_part_from_mpn("opamp", "OP07CDR")
            ipn = existing.ipn
            existing.close()

        # Search via server endpoint — use full MPN (server may not support substring matching)
        results = auth_cache.search_parts_by_mpn("OP07CDR")
        assert isinstance(results, list)
        assert len(results) >= 1

        # Verify returned part has correct actual values
        found = [p for p in results if p.mpn == "OP07CDR"]
        assert len(found) >= 1, "should find our exact part"
        assert found[0].ptype == "opamp", "returned part should have correct ptype"
        assert found[0].ipn == ipn, f"returned part ipn should be {ipn}, got {found[0].ipn}"
        assert found[0].mfg == "Texas Instruments", "returned part should have correct mfg"
        for p in results:
            p.close()

        # Nonexistent should return empty
        empty = auth_cache.search_parts_by_mpn("ZZZNONEXISTENT999")
        assert empty == []
        part.close()

    def test_get_order_status(self, auth_cache):
        # Create order source
        try:
            auth_cache.create_order_source("PyStatusTest", "test@py.com")
        except WarecacheAPIError:
            pass

        # Create order
        auth_cache.create_order("PyStatusTest", [])

        # Find the newest order with this requestor
        orders = auth_cache.get_all_orders()
        order_id = None
        for o in orders:
            if o.requestor == "PyStatusTest":
                if order_id is None or o.id > order_id:
                    order_id = o.id
            o.close()
        assert order_id is not None, "should find our created order"

        # Newly created order should be Draft (0)
        status = auth_cache.get_order_status(order_id)
        assert status == 0, f"new order should be Draft(0), got {status}"

        # Transition to Pending and verify
        auth_cache.update_order_status(order_id, 1)  # Pending
        status2 = auth_cache.get_order_status(order_id)
        assert status2 == 1, f"order should be Pending(1) after transition, got {status2}"

        # Cleanup: cancel then delete
        auth_cache.update_order_status(order_id, 5)  # Cancelled
        auth_cache.delete_order(order_id)

    def test_get_orphaned_produced(self, auth_cache):
        # Call the endpoint and verify structure
        orphaned = auth_cache.get_orphaned_produced()
        assert isinstance(orphaned, list)
        for p in orphaned:
            # Verify each orphaned item has valid fields
            assert isinstance(p.id, int)
            assert p.id > 0, f"orphaned item should have positive id, got {p.id}"
            assert p.project_mpn is not None, "orphaned item should have project_mpn"
            assert p.project_version is not None, "orphaned item should have project_version"
            assert isinstance(p.order_id, int)
            p.close()

    def test_part_type_parent_id(self, auth_cache):
        names = auth_cache.part_type_names()
        assert len(names) > 0, "server should have at least one part type"

        for name in names:
            # Every server-synced part type must have a positive ID
            type_id = auth_cache.part_type_id(name)
            assert type_id > 0, f"ptype '{name}' should have server-assigned id > 0, got {type_id}"

            # parent_id must be -1 (no parent) or > 0
            pid = auth_cache.part_type_parent_id(name)
            assert isinstance(pid, int)
            assert pid == -1 or pid > 0, f"ptype '{name}' parent_id should be -1 or >0, got {pid}"

    def test_part_type_parent_id_nonexistent(self, auth_cache):
        pid = auth_cache.part_type_parent_id("nonexistent_type_xyz")
        assert pid == -1


@pytest.mark.integration
class TestCacheDistributorCrud:
    def test_add_and_remove_distributor(self, auth_cache):
        name = "PyTestDist"
        try:
            auth_cache.add_distributor(name, "none")
        except WarecacheAPIError:
            pass  # may already exist

        # Verify exists
        dists = auth_cache.get_all_distributors()
        names = [d.name for d in dists]
        for d in dists:
            d.close()
        assert name in names

        # Remove
        auth_cache.remove_distributor(name)

        # Verify gone
        dists2 = auth_cache.get_all_distributors()
        names2 = [d.name for d in dists2]
        for d in dists2:
            d.close()
        assert name not in names2


class TestRetrySmoke:
    """Verify the retry wrapper is transparent through the FFI boundary."""

    def test_bad_port_returns_false(self):
        """A bad port guarantees connection failure; with_retry should surface
        the error (not crash or hang) just like before."""
        cfg = ConfigFfi(base_url="localhost", port=1, https=False)
        assert DataCache.check_server_static(cfg) is False


@pytest.mark.integration
class TestBatchGetMany:
    """Batch 'get many' integration tests (server required)."""

    def test_batch_parts(self, auth_cache):
        try:
            auth_cache.add_part_type("opamp", 256)
        except WarecacheAPIError:
            pass
        p = Part(q=1, ptype="opamp", mpn="BATCH-OP-001", mfg="TI")
        ipn = auth_cache.add_part("opamp", p)
        if ipn == 0:
            got = auth_cache.get_part_from_mpn("opamp", "BATCH-OP-001")
            ipn = got.ipn

        found, missing = auth_cache.get_many_parts([("opamp", ipn), ("nope", 999999)])
        assert len(found) >= 1
        assert len(missing) >= 1
        assert any(f.ipn == ipn for f in found)
        p.close()

    def test_batch_prjs(self, auth_cache):
        prj = Prj(name="BatchPyPrj", pn="BATCH-PY-001")
        prj.add_version("1.0", "test")
        auth_cache.add_prj(prj)
        prj_ipn = prj.ipn
        if prj_ipn == 0:
            prj_ipn = auth_cache.get_prj_ipn_from_name("BatchPyPrj")

        found, missing = auth_cache.get_many_prjs([prj_ipn, 999999])
        assert len(found) >= 1
        assert len(missing) >= 1
        prj.close()

    def test_batch_boms(self, auth_cache):
        prj = Prj(name="BatchBomPyPrj", pn="BATCH-BOM-PY")
        auth_cache.add_prj(prj)
        prj_ipn = prj.ipn
        if prj_ipn == 0:
            prj_ipn = auth_cache.get_prj_ipn_from_name("BatchBomPyPrj")
        bom = Bom(name="BatchBom", prj_ipn=prj_ipn)
        bom.add_version("1.0")
        bom_ipn = auth_cache.add_bom(bom)
        if bom_ipn == 0:
            pytest.skip("Could not create BOM")

        found, missing = auth_cache.get_many_boms([bom_ipn, 999999])
        assert len(found) >= 1
        assert len(missing) >= 1
        bom.close()
        prj.close()

    def test_batch_containers_empty(self, auth_cache):
        found, missing = auth_cache.get_many_containers([])
        assert found == []
        assert missing == []

    def test_batch_sensors_empty(self, auth_cache):
        found, missing = auth_cache.get_many_sensors([])
        assert found == []
        assert missing == []

    def test_batch_production_sources(self, auth_cache):
        try:
            auth_cache.create_order_source("BatchPySrc", "test@py.com")
        except WarecacheAPIError:
            pass  # already exists

        found, missing = auth_cache.get_many_production_sources(["BatchPySrc", "NoSuchSrc999"])
        assert len(found) >= 1
        assert len(missing) >= 1

    def test_batch_production_orders(self, auth_cache):
        # Just test with bogus IDs — creating orders requires more setup
        found, missing = auth_cache.get_many_production_orders([999999])
        assert len(missing) >= 1


def _ensure_prj(cache, name: str, pn: str, version: str) -> Prj:
    """Add-or-get a project with a version, mirroring C's ensure_project_with_version."""
    prj = Prj(name=name, pn=pn)
    prj.add_version(version, "test")
    try:
        cache.add_prj(prj)
        return prj
    except WarecacheAPIError:
        prj.close()
    # Project already exists — look it up from the cache
    ipn = cache.get_prj_ipn_from_name(name)
    return cache.get_prj(ipn)


class TestCacheProgress:
    """Unit tests for progress tracking (no server required)."""

    def test_defaults(self):
        with DataCache() as c:
            assert c.progress_phase == 0      # Idle
            assert c.progress_current == 0
            assert c.progress_phase_total == 0
            assert c.progress_total == 0
            assert c.progress_completed == 0

    def test_all_properties_are_int(self):
        with DataCache() as c:
            assert isinstance(c.progress_phase, int)
            assert isinstance(c.progress_current, int)
            assert isinstance(c.progress_phase_total, int)
            assert isinstance(c.progress_total, int)
            assert isinstance(c.progress_completed, int)


@pytest.mark.integration
class TestCacheAnalytics:
    """Integration tests for analytics functions (server required)."""

    def test_nested_subproject_quantities(self, auth_cache):
        """Three-level nesting: Top → A (q=2) → B (q=3), B has item (q=5).
        Expected total quantity = 5 * 3 * 2 = 30."""
        # Ensure a part exists (type/part may already exist on server)
        try:
            auth_cache.add_part_type("opamp", 256)
        except WarecacheAPIError:
            pass
        part = Part(q=100, ptype="opamp", mpn="OP07CDR", mfg="Texas Instruments",
                    status=Lifecycle.Production)
        part_ipn = auth_cache.add_part("opamp", part)
        if part_ipn == 0:
            # Part already exists — look it up
            existing = auth_cache.get_part_from_mpn("opamp", "OP07CDR")
            part_ipn = existing.ipn
            existing.close()

        # Create leaf project B with BOM containing the part (q=5)
        prj_b = _ensure_prj(auth_cache, "PyNestedB", "PY-NEST-B", "1.0")
        prj_b_ipn = prj_b.ipn

        bom_b = Bom(name="PyNestedBomB", prj_ipn=prj_b_ipn)
        bom_b.add_version("1.0")
        bom_b.add_item("1.0", "opamp", part_ipn, 5)
        bom_b_ipn = auth_cache.add_bom(bom_b)

        prj_b.add_bom("1.0", "1.0", bom_b_ipn)
        auth_cache.edit_prj(prj_b)

        # Create middle project A with subprj B (q=3)
        prj_a = _ensure_prj(auth_cache, "PyNestedA", "PY-NEST-A", "1.0")
        prj_a.add_subproject("1.0", "1.0", prj_b_ipn, 3)
        auth_cache.edit_prj(prj_a)
        prj_a_ipn = prj_a.ipn

        # Create top project with subprj A (q=2)
        prj_top = _ensure_prj(auth_cache, "PyNestedTop", "PY-NEST-TOP", "1.0")
        prj_top.add_subproject("1.0", "1.0", prj_a_ipn, 2)
        auth_cache.edit_prj(prj_top)

        # Verify analytics
        items = auth_cache.get_all_parts_for_prj_version(prj_top, "1.0")
        assert len(items) >= 1, f"Expected at least 1 item, got {len(items)}"

        found = False
        for item in items:
            if item.ipn == part_ipn:
                assert item.quantity == 30, f"Expected q=30, got {item.quantity}"
                found = True
                break
        assert found, f"Part ipn={part_ipn} not found in items"

        # Cleanup
        if bom_b_ipn > 0:
            auth_cache.remove_bom(bom_b_ipn)
        bom_b.close()
        part.close()
        prj_top.close()
        prj_a.close()
        prj_b.close()

    def test_composite_bom(self, auth_cache):
        """Top → B (q=3), B has item (q=5).
        Composite BOM should have one version 'composite' with q = 15."""
        try:
            auth_cache.add_part_type("opamp", 256)
        except WarecacheAPIError:
            pass
        part = Part(q=100, ptype="opamp", mpn="OP07CDR", mfg="Texas Instruments",
                    status=Lifecycle.Production)
        part_ipn = auth_cache.add_part("opamp", part)
        if part_ipn == 0:
            existing = auth_cache.get_part_from_mpn("opamp", "OP07CDR")
            part_ipn = existing.ipn
            existing.close()

        # Leaf project B with BOM (item q=5)
        prj_b = _ensure_prj(auth_cache, "PyCompBomB", "PY-CBOM-B", "1.0")
        prj_b_ipn = prj_b.ipn

        bom_b = Bom(name="PyCompBomBomB", prj_ipn=prj_b_ipn)
        bom_b.add_version("1.0")
        bom_b.add_item("1.0", "opamp", part_ipn, 5)
        bom_b_ipn = auth_cache.add_bom(bom_b)

        prj_b.add_bom("1.0", "1.0", bom_b_ipn)
        auth_cache.edit_prj(prj_b)

        # Top project with subprj B (q=3)
        prj_top = _ensure_prj(auth_cache, "PyCompBomTop", "PY-CBOM-TOP", "1.0")
        prj_top.add_subproject("1.0", "1.0", prj_b_ipn, 3)
        auth_cache.edit_prj(prj_top)

        # Get composite BOM
        composite = auth_cache.get_composite_bom(prj_top, "1.0")
        assert composite.name == "Composite"
        assert composite.version_count >= 1

        nitem = composite.version_item_count("composite")
        assert nitem >= 1
        found = False
        for i in range(nitem):
            item = composite.get_item("composite", i)
            if item.ipn == part_ipn:
                assert item.quantity == 15, f"Expected q=15, got {item.quantity}"
                found = True
                break
        assert found, f"Part ipn={part_ipn} not found in composite BOM"

        # Cleanup
        composite.close()
        if bom_b_ipn > 0:
            auth_cache.remove_bom(bom_b_ipn)
        bom_b.close()
        part.close()
        prj_top.close()
        prj_b.close()
