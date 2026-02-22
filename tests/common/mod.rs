/// Shared test helpers for integration tests.
/// Mirrors the C FFI `make_test_cache()` helper.
use wc_api::api::config::mock_config;
use wc_api::data::DataCache;

/// Create and initialise a DataCache connected to the local test server.
/// Uses hardcoded admin / admin matching CI/CD `WCD_API_ADMINPASS`.
/// Panics if the server is unreachable — that is expected.
pub fn make_test_cache() -> DataCache {
    let config = mock_config();
    let mut cache = DataCache::new(&config, 10, 10, 10);
    assert!(cache.login("admin", "admin"), "login failed (admin/admin)");
    assert!(cache.init(), "init_cache failed");
    cache
}
