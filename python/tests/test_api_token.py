# Copyright 2024 Slant Tech
# SPDX-License-Identifier: GPL-3.0-only
"""Tests for API token types: ApiTokenRequest, ApiTokenResponse, ApiTokenInfo."""

import pytest

from wc_api import ApiTokenRequest, ApiTokenResponse, ApiTokenInfo


class TestApiTokenRequest:
    def test_create_with_label(self):
        with ApiTokenRequest(label="test-token") as req:
            assert req is not None

    def test_create_no_label(self):
        with ApiTokenRequest() as req:
            assert req is not None

    def test_create_with_expiry(self):
        with ApiTokenRequest(label="expiring", expires_epoch=1700000000) as req:
            assert req is not None

    def test_repr(self):
        with ApiTokenRequest(label="test") as req:
            assert "ApiTokenRequest" in repr(req)

    def test_repr_after_close(self):
        req = ApiTokenRequest(label="temp")
        req.close()
        assert "freed" in repr(req)


class TestApiTokenResponse:
    """ApiTokenResponse is read-only (returned by API), so we only test
    that the class exists and basic repr works."""

    def test_repr_class(self):
        assert "ApiTokenResponse" in repr(ApiTokenResponse)


class TestApiTokenInfo:
    """ApiTokenInfo is read-only (returned by API), verify class exists."""

    def test_repr_class(self):
        assert "ApiTokenInfo" in repr(ApiTokenInfo)
