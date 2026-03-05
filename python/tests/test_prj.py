# Copyright 2024 Slant Tech
# SPDX-License-Identifier: GPL-3.0-only
"""Tests for the Prj wrapper."""

import pytest

from wc_api import Prj, WarecacheAPIError


class TestPrjCreation:
    def test_create(self):
        with Prj(name="TestProject", pn="TP-001") as p:
            assert p.name == "TestProject"
            assert p.pn == "TP-001"
            assert p.ipn is not None


class TestPrjVersions:
    def test_add_version(self, sample_prj):
        assert sample_prj.version_count >= 1
        assert "1.0" in sample_prj.version_names()

    def test_latest_version(self, sample_prj):
        assert sample_prj.latest_version == "1.0"

    def test_version_author(self, sample_prj):
        author = sample_prj.get_version_author("1.0")
        assert author == "testauthor"

    def test_add_multiple_versions(self, sample_prj):
        sample_prj.add_version("2.0", "author2")
        names = sample_prj.version_names()
        assert "1.0" in names
        assert "2.0" in names

    def test_remove_version(self, sample_prj):
        sample_prj.add_version("temp", "tmp")
        sample_prj.remove_version("temp")
        assert "temp" not in sample_prj.version_names()


class TestPrjSubprojects:
    def test_add_subproject(self, sample_prj):
        sample_prj.add_subproject("1.0", "1.0", 42, 2)
        assert sample_prj.subproject_count("1.0") == 1

    def test_subproject_ipns(self, sample_prj):
        sample_prj.add_subproject("1.0", "1.0", 42, 2)
        ipns = sample_prj.subproject_ipns("1.0")
        assert 42 in ipns

    def test_remove_subproject(self, sample_prj):
        sample_prj.add_subproject("1.0", "1.0", 99, 1)
        sample_prj.remove_subproject("1.0", "1.0", 99)
        assert sample_prj.subproject_count("1.0") == 0

    def test_edit_subproject(self, sample_prj):
        sample_prj.add_subproject("1.0", "sub_v1", 400, 3)
        sample_prj.edit_subproject("1.0", "sub_v1", 400, 5)
        # Should still have 1 subproject after edit
        assert sample_prj.subproject_count("1.0") == 1

    def test_subproject_versions(self, sample_prj):
        sample_prj.add_subproject("1.0", "sub_v1", 500, 2)
        versions = sample_prj.subproject_versions("1.0")
        assert "sub_v1" in versions

    def test_subproject_quantities(self, sample_prj):
        sample_prj.add_subproject("1.0", "sub_v1", 100, 3)
        sample_prj.add_subproject("1.0", "sub_v2", 200, 7)
        qtys = sample_prj.subproject_quantities("1.0")
        assert qtys == [3, 7]


class TestPrjBoms:
    def test_add_bom(self, sample_prj):
        sample_prj.add_bom("1.0", "1.0", 10)
        assert sample_prj.bom_count("1.0") == 1

    def test_bom_ipns(self, sample_prj):
        sample_prj.add_bom("1.0", "1.0", 10)
        ipns = sample_prj.bom_ipns("1.0")
        assert 10 in ipns

    def test_remove_bom(self, sample_prj):
        sample_prj.add_bom("1.0", "1.0", 77)
        sample_prj.remove_bom("1.0", "1.0", 77)
        assert sample_prj.bom_count("1.0") == 0

    def test_edit_bom(self, sample_prj):
        sample_prj.add_bom("1.0", "bom_v1", 100)
        sample_prj.edit_bom("1.0", "bom_v1", 100)
        # Should still have 1 bom after edit
        assert sample_prj.bom_count("1.0") == 1

    def test_bom_add_edit_remove(self, sample_prj):
        sample_prj.add_bom("1.0", "bom_v1", 200)
        assert sample_prj.bom_count("1.0") == 1
        sample_prj.edit_bom("1.0", "bom_v1", 200)
        assert sample_prj.bom_count("1.0") == 1
        sample_prj.remove_bom("1.0", "bom_v1", 200)
        assert sample_prj.bom_count("1.0") == 0


class TestPrjJson:
    def test_roundtrip(self, sample_prj):
        json_str = sample_prj.to_json()
        assert isinstance(json_str, str)

        restored = Prj.from_json(json_str)
        assert restored.name == sample_prj.name
        assert restored.pn == sample_prj.pn
        restored.close()


class TestPrjTimestamps:
    def test_timestamps(self, sample_prj):
        assert isinstance(sample_prj.time_created, int)
        assert isinstance(sample_prj.time_modified, int)

    def test_timestamps_nonzero(self, sample_prj):
        assert sample_prj.time_created > 0
        assert sample_prj.time_modified > 0


class TestPrjLifecycle:
    def test_context_manager(self):
        with Prj(name="CtxPrj", pn="CTX-001") as p:
            _ = p.ipn
        with pytest.raises(WarecacheAPIError):
            _ = p.ipn

    def test_double_close(self):
        p = Prj(name="DblPrj", pn="DBL-001")
        p.close()
        p.close()  # should not raise

    def test_repr(self, sample_prj):
        r = repr(sample_prj)
        assert "Prj(" in r
        assert "Widget" in r

    def test_repr_after_close(self):
        p = Prj(name="FreedPrj", pn="FRE-001")
        p.close()
        assert "freed" in repr(p)
