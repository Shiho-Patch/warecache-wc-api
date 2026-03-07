# Copyright 2024 Slant Tech
# SPDX-License-Identifier: GPL-3.0-only
"""Shared pytest fixtures for wc-api tests."""

import os

import pytest

from wc_api import Bom, ConfigFfi, DataCache, Lifecycle, Part, Prj


@pytest.fixture
def sample_part():
    """Create a disposable Part for unit tests."""
    p = Part(q=100, ptype="resistor", mpn="RC0402FR-0710KL", mfg="Yageo", status=Lifecycle.Production)
    yield p
    p.close()


@pytest.fixture
def sample_bom():
    """Create a disposable Bom with one version."""
    b = Bom(name="main-board-bom")
    b.add_version("1.0")
    yield b
    b.close()


@pytest.fixture
def sample_prj():
    """Create a disposable Prj."""
    p = Prj(name="Widget", pn="WDG-001")
    p.add_version("1.0", "testauthor")
    yield p
    p.close()


@pytest.fixture
def cache():
    """Create a DataCache pointing at the test server (no auth)."""
    host = os.environ.get("WC_TEST_HOST", "localhost")
    port = int(os.environ.get("WC_TEST_PORT", "8118"))
    cfg = ConfigFfi(base_url=host, port=port, https=False)
    c = DataCache(config=cfg)
    yield c
    c.close()


@pytest.fixture
def auth_cache():
    """Create an authenticated DataCache for integration tests."""
    host = os.environ.get("WC_TEST_HOST", "localhost")
    port = int(os.environ.get("WC_TEST_PORT", "8118"))
    user = os.environ.get("WC_TEST_USER", "admin")
    password = os.environ.get("WC_TEST_PASS", "admin")
    cfg = ConfigFfi(base_url=host, port=port, https=False)
    c = DataCache(config=cfg)
    c.login(user, password)
    c.init()
    yield c
    c.close()
