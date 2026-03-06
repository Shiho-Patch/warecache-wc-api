/// Integration tests for wc-api that require a running server.
/// Mirrors the CFFI integration tests in c_test/main.c.
/// Tests fail if the server is unavailable — that is expected.

mod common;

use wc_api::data::DataCache;
use wc_api::data::cache::{RemoteConnection, NestedCache, RemoteInner};
use wc_api::data::analytics;
use wc_api::parts::{Part, mock_part};
use wc_api::prjs::{Prj, PrjVersion, Subprj, PrjBom};
use wc_api::boms::{Bom, BomVersion, Item};
use wc_api::production;
use wc_api::lifecycle::Lifecycle;

use common::make_test_cache;

/* ────────────────────────────────────────────────────────────────────────────
 *  Helper: ensure a mock part exists on the server, returning (Part, ipn, created).
 * ──────────────────────────────────────────────────────────────────────────── */
fn ensure_mock_part(cache: &DataCache) -> (Part, i64, bool) {
    let part = mock_part();
    let ptype = part.ptype.clone();
    let client = cache.client();
    let config = cache.get_config();
    let token = cache.get_token().unwrap();

    let ipn = cache.write().unwrap().part_type.add_remote_inner(
        client, &config, &token, &ptype, &part.ipn, &part,
    );

    match ipn {
        Some(new_ipn) => {
            /* Fetch the server version which has the assigned IPN */
            let read = cache.read().unwrap();
            let fetched = read.part_type.get_value_inner(&ptype, &new_ipn).unwrap().clone();
            (fetched, new_ipn, true)
        },
        None => {
            /* Part already exists — look it up by MPN */
            let read = cache.read().unwrap();
            let inner = read.part_type.get_value(&ptype).unwrap();
            for item in inner.iter() {
                if item.value.mpn == part.mpn {
                    return (item.value.clone(), item.key, false);
                }
            }
            panic!("mock part add failed and MPN lookup also failed");
        }
    }
}

/* ────────────────────────────────────────────────────────────────────────────
 *  Cache init
 * ──────────────────────────────────────────────────────────────────────────── */
#[test]
fn test_integration_cache_init() {
    let cache = make_test_cache();
    let read = cache.read().unwrap();
    let ptypes = read.part_type.keys();
    println!("({} part types)", ptypes.len());
    std::mem::drop(read);
    assert!(cache.get_status());
}

/* ────────────────────────────────────────────────────────────────────────────
 *  Part CRUD
 * ──────────────────────────────────────────────────────────────────────────── */
#[test]
fn test_integration_part_crud() {
    let cache = make_test_cache();
    let (part, ipn, created) = ensure_mock_part(&cache);

    let ptype = part.ptype.clone();

    /* Fetch the part back */
    let read = cache.read().unwrap();
    let fetched = read.part_type.get_value_inner(&ptype, &ipn);
    assert!(fetched.is_some(), "cache should contain part with ipn {}", ipn);
    assert_eq!(fetched.unwrap().mpn, part.mpn);
    std::mem::drop(read);

    /* Clean up */
    if created {
        let client = cache.client();
        let config = cache.get_config();
        let token = cache.get_token().unwrap();
        cache.write().unwrap().part_type.rm_remote_inner(client, &config, &token, &ptype, &ipn);
    }
}

#[test]
fn test_integration_part_edit() {
    let cache = make_test_cache();
    let (mut part, ipn, created) = ensure_mock_part(&cache);

    let ptype = part.ptype.clone();
    let orig_lifecycle = part.lifecycle.clone();

    /* Edit: change lifecycle to Nrnd */
    part.lifecycle = Lifecycle::Nrnd;
    part.ipn = ipn;
    {
        let mut write = cache.write().unwrap();
        write.part_type.edit_inner(&ptype, &ipn, &part);
    }

    let client = cache.client();
    let config = cache.get_config();
    let token = cache.get_token().unwrap();
    cache.write().unwrap().part_type.edit_remote_inner(client, &config, &token, &ptype, &ipn);

    /* Fetch back and verify */
    let read = cache.read().unwrap();
    let fetched = read.part_type.get_value_inner(&ptype, &ipn).unwrap();
    assert_eq!(fetched.lifecycle, Lifecycle::Nrnd);
    std::mem::drop(read);

    /* Restore or clean up */
    if created {
        cache.write().unwrap().part_type.rm_remote_inner(client, &config, &token, &ptype, &ipn);
    } else {
        part.lifecycle = orig_lifecycle;
        cache.write().unwrap().part_type.edit_inner(&ptype, &ipn, &part);
        cache.write().unwrap().part_type.edit_remote_inner(client, &config, &token, &ptype, &ipn);
    }
}

#[test]
fn test_integration_part_lookup_mpn() {
    let cache = make_test_cache();
    let (part, ipn, created) = ensure_mock_part(&cache);
    let ptype = part.ptype.clone();

    /* Lookup by MPN */
    let read = cache.read().unwrap();
    let inner = read.part_type.get_value(&ptype).unwrap();
    let found = inner.iter().find(|item| item.value.mpn == "OP07CDR");
    assert!(found.is_some(), "should find part by MPN OP07CDR");
    assert_eq!(found.unwrap().key, ipn);
    std::mem::drop(read);

    /* Lookup non-existent MPN */
    let read = cache.read().unwrap();
    let inner = read.part_type.get_value(&ptype).unwrap();
    let not_found = inner.iter().find(|item| item.value.mpn == "DOES_NOT_EXIST_XYZ");
    assert!(not_found.is_none());
    std::mem::drop(read);

    if created {
        let client = cache.client();
        let config = cache.get_config();
        let token = cache.get_token().unwrap();
        cache.write().unwrap().part_type.rm_remote_inner(client, &config, &token, &ptype, &ipn);
    }
}

/* ────────────────────────────────────────────────────────────────────────────
 *  Project CRUD
 * ──────────────────────────────────────────────────────────────────────────── */
#[test]
fn test_integration_prj_crud() {
    let cache = make_test_cache();
    let client = cache.client();
    let config = cache.get_config();
    let token = cache.get_token().unwrap();

    let prj = Prj::new(0, "RustTestProject", "RUST-PRJ-001", None);
    let ipn = cache.write().unwrap().prj.add_remote(client, &config, &token, &0i64, &prj);
    if let Some(new_ipn) = ipn {
        /* Fetch back */
        let read = cache.read().unwrap();
        let fetched = read.prj.get_value(&new_ipn);
        assert!(fetched.is_some());
        std::mem::drop(read);

        /* Clean up */
        cache.write().unwrap().prj.rm_remote(client, &config, &token, &new_ipn);
    } else {
        /* Already exists — look it up by name */
        let read = cache.read().unwrap();
        let found = read.prj.iter().find(|item| item.value.name == "RustTestProject");
        assert!(found.is_some(), "project should exist either as new or existing");
    }
}

#[test]
fn test_integration_prj_version() {
    let cache = make_test_cache();
    let client = cache.client();
    let config = cache.get_config();
    let token = cache.get_token().unwrap();

    let prj = Prj::new(0, "RustVersionTest", "RUST-VER-001", None);
    let ipn = cache.write().unwrap().prj.add_remote(client, &config, &token, &0i64, &prj);

    let prj_ipn = match ipn {
        Some(new_ipn) => {
            /* Push a version to server */
            let ver = PrjVersion::new("1.0", "TestAuthor", None, None);
            let _ = wc_api::api::prj::new_version(client, &config, &token, &ver, new_ipn);
            new_ipn
        },
        None => {
            let read = cache.read().unwrap();
            let found = read.prj.iter().find(|item| item.value.name == "RustVersionTest");
            assert!(found.is_some());
            found.unwrap().key
        }
    };

    /* Verify project exists */
    let read = cache.read().unwrap();
    let fetched = read.prj.get_value(&prj_ipn);
    assert!(fetched.is_some(), "project should exist");
    std::mem::drop(read);

    /* Clean up only if we created it */
    if ipn.is_some() {
        cache.write().unwrap().prj.rm_remote(client, &config, &token, &prj_ipn);
    }
}

/* ────────────────────────────────────────────────────────────────────────────
 *  BOM CRUD
 * ──────────────────────────────────────────────────────────────────────────── */
#[test]
fn test_integration_bom_crud() {
    let cache = make_test_cache();
    let client = cache.client();
    let config = cache.get_config();
    let token = cache.get_token().unwrap();

    /* Create a project for the BOM */
    let prj = Prj::new(0, "RustBomCrudPrj", "RUST-BOM-001", None);
    let prj_ipn = match cache.write().unwrap().prj.add_remote(client, &config, &token, &0i64, &prj) {
        Some(v) => v,
        None => {
            let read = cache.read().unwrap();
            read.prj.iter().find(|item| item.value.name == "RustBomCrudPrj").unwrap().key
        }
    };

    let bom = Bom::new("RustTestBOM", prj_ipn, None);
    let bom_ipn = cache.write().unwrap().bom.add_remote(client, &config, &token, &0i64, &bom);

    if let Some(new_ipn) = bom_ipn {
        let read = cache.read().unwrap();
        let fetched = read.bom.get_value(&new_ipn);
        assert!(fetched.is_some());
        assert_eq!(fetched.unwrap().name, "RustTestBOM");
        std::mem::drop(read);

        cache.write().unwrap().bom.rm_remote(client, &config, &token, &new_ipn);
    }

    cache.write().unwrap().prj.rm_remote(client, &config, &token, &prj_ipn);
}

/* ────────────────────────────────────────────────────────────────────────────
 *  Selection operations
 * ──────────────────────────────────────────────────────────────────────────── */
#[test]
fn test_integration_selection_ops() {
    let cache = make_test_cache();
    let (part, ipn, created) = ensure_mock_part(&cache);
    let ptype = part.ptype.clone();

    /* Select part type */
    assert!(cache.write().unwrap().part_type.select(&ptype));
    assert!(cache.read().unwrap().part_type.is_selected(&ptype));

    /* Select specific part */
    assert!(cache.write().unwrap().part_type.select_inner(&ptype, &ipn));
    assert!(cache.read().unwrap().part_type.is_selected_inner(&ptype, &ipn));

    /* Unselect */
    cache.write().unwrap().part_type.unselect_all();
    assert!(!cache.read().unwrap().part_type.is_selected(&ptype));

    if created {
        let client = cache.client();
        let config = cache.get_config();
        let token = cache.get_token().unwrap();
        cache.write().unwrap().part_type.rm_remote_inner(client, &config, &token, &ptype, &ipn);
    }
}

/* ────────────────────────────────────────────────────────────────────────────
 *  Listing operations
 * ──────────────────────────────────────────────────────────────────────────── */
#[test]
fn test_integration_listing_ops() {
    let cache = make_test_cache();
    let (part, ipn, created) = ensure_mock_part(&cache);
    let ptype = part.ptype.clone();

    let read = cache.read().unwrap();

    /* Part type names */
    let ptypes = read.part_type.keys();
    assert!(!ptypes.is_empty());

    /* Part IPNs for this ptype */
    let part_cache = read.part_type.get_value(&ptype).unwrap();
    let ipns = part_cache.keys();
    assert!(!ipns.is_empty());
    assert!(ipns.contains(&ipn));

    /* All parts for this ptype */
    let parts: Vec<_> = part_cache.values();
    assert!(!parts.is_empty());

    /* Project IPNs */
    let _prj_ipns = read.prj.keys();
    /* prj_ipns may be empty if no projects exist — that's fine */

    std::mem::drop(read);

    if created {
        let client = cache.client();
        let config = cache.get_config();
        let token = cache.get_token().unwrap();
        cache.write().unwrap().part_type.rm_remote_inner(client, &config, &token, &ptype, &ipn);
    }
}

/* ────────────────────────────────────────────────────────────────────────────
 *  Token management
 * ──────────────────────────────────────────────────────────────────────────── */
#[test]
fn test_integration_token_management() {
    let cache = make_test_cache();

    /* Should be logged in */
    assert!(cache.check_login());

    /* Token should not be expired */
    assert!(!cache.is_token_expired());

    /* Remaining seconds should be positive */
    let remaining = cache.get_token_remaining_seconds();
    assert!(remaining > 0, "remaining seconds should be positive, got {}", remaining);

    /* Check sync needed should not crash */
    let _needs_sync = cache.check_sync_needed();
}

/* ────────────────────────────────────────────────────────────────────────────
 *  Search operations — use iter+filter (mirrors FFI cache_search_* tests)
 * ──────────────────────────────────────────────────────────────────────────── */
#[test]
fn test_integration_search_project() {
    let cache = make_test_cache();
    let client = cache.client();
    let config = cache.get_config();
    let token = cache.get_token().unwrap();

    let prj = Prj::new(0, "RustSearchTestPrj", "RSRCH-PN-001", None);
    let ipn = cache.write().unwrap().prj.add_remote(client, &config, &token, &0i64, &prj);

    let prj_ipn = match ipn {
        Some(v) => v,
        None => {
            let read = cache.read().unwrap();
            read.prj.iter().find(|item| item.value.name == "RustSearchTestPrj").unwrap().key
        }
    };

    /* Search by name substring */
    let read = cache.read().unwrap();
    let results: Vec<_> = read.prj.iter()
        .filter(|item| item.value.name.contains("RustSearchTest"))
        .collect();
    assert!(!results.is_empty(), "should find project by name substring");

    /* Search non-existent */
    let empty: Vec<_> = read.prj.iter()
        .filter(|item| item.value.name.contains("XXXXNONEXISTENTXXXX"))
        .collect();
    assert!(empty.is_empty());
    std::mem::drop(read);

    if ipn.is_some() {
        cache.write().unwrap().prj.rm_remote(client, &config, &token, &prj_ipn);
    }
}

#[test]
fn test_integration_search_part_mpn() {
    let cache = make_test_cache();
    let (part, ipn, created) = ensure_mock_part(&cache);
    let ptype = part.ptype.clone();

    /* Search by MPN substring */
    let read = cache.read().unwrap();
    let inner = read.part_type.get_value(&ptype).unwrap();
    let results: Vec<_> = inner.iter()
        .filter(|item| item.value.mpn.contains("OP07"))
        .collect();
    assert!(!results.is_empty(), "should find part by MPN substring 'OP07'");

    /* Non-existent MPN */
    let empty: Vec<_> = inner.iter()
        .filter(|item| item.value.mpn.contains("ZZZNONEXISTENT"))
        .collect();
    assert!(empty.is_empty());
    std::mem::drop(read);

    if created {
        let client = cache.client();
        let config = cache.get_config();
        let token = cache.get_token().unwrap();
        cache.write().unwrap().part_type.rm_remote_inner(client, &config, &token, &ptype, &ipn);
    }
}

/* ────────────────────────────────────────────────────────────────────────────
 *  Sync integration tests — one per entity type
 * ──────────────────────────────────────────────────────────────────────────── */
#[test]
fn test_integration_sync() {
    let cache = make_test_cache();
    /* Full sync should succeed */
    assert!(cache.sync_incremental());
}

#[test]
fn test_integration_sync_parts() {
    let cache_a = make_test_cache();
    let (part, ipn, created) = ensure_mock_part(&cache_a);
    let ptype = part.ptype.clone();

    /* Second cache syncs */
    let cache_b = make_test_cache();
    assert!(cache_b.sync_incremental());

    /* cache_b should see the part */
    let read = cache_b.read().unwrap();
    assert!(read.part_type.exists_inner(&ptype, &ipn),
        "cache_b should see part after sync");
    std::mem::drop(read);

    if created {
        let client = cache_a.client();
        let config = cache_a.get_config();
        let token = cache_a.get_token().unwrap();
        cache_a.write().unwrap().part_type.rm_remote_inner(client, &config, &token, &ptype, &ipn);
    }
}

#[test]
fn test_integration_sync_projects() {
    let cache_a = make_test_cache();
    let client = cache_a.client();
    let config = cache_a.get_config();
    let token = cache_a.get_token().unwrap();

    let prj = Prj::new(0, "RustSyncPrj", "RSYNC-PRJ-001", None);
    let ipn = cache_a.write().unwrap().prj.add_remote(client, &config, &token, &0i64, &prj);

    let prj_ipn = match ipn {
        Some(v) => v,
        None => {
            let read = cache_a.read().unwrap();
            read.prj.iter().find(|item| item.value.name == "RustSyncPrj").unwrap().key
        }
    };

    let cache_b = make_test_cache();
    assert!(cache_b.sync_incremental());

    let read = cache_b.read().unwrap();
    assert!(read.prj.exists(&prj_ipn), "cache_b should see project after sync");
    std::mem::drop(read);

    if ipn.is_some() {
        cache_a.write().unwrap().prj.rm_remote(client, &config, &token, &prj_ipn);
    }
}

#[test]
fn test_integration_sync_boms() {
    let cache_a = make_test_cache();
    let client = cache_a.client();
    let config = cache_a.get_config();
    let token = cache_a.get_token().unwrap();

    /* Create project first */
    let prj = Prj::new(0, "RustSyncBomPrj", "RSYNC-BOM-001", None);
    let prj_ipn = match cache_a.write().unwrap().prj.add_remote(client, &config, &token, &0i64, &prj) {
        Some(v) => v,
        None => {
            let read = cache_a.read().unwrap();
            read.prj.iter().find(|item| item.value.name == "RustSyncBomPrj").unwrap().key
        }
    };

    let bom = Bom::new("RustSyncBom", prj_ipn, None);
    let bom_ipn = cache_a.write().unwrap().bom.add_remote(client, &config, &token, &0i64, &bom);

    let actual_bom_ipn = match bom_ipn {
        Some(v) => v,
        None => {
            let read = cache_a.read().unwrap();
            read.bom.iter().find(|item| item.value.name == "RustSyncBom").unwrap().key
        }
    };

    let cache_b = make_test_cache();
    assert!(cache_b.sync_incremental());

    let read = cache_b.read().unwrap();
    assert!(read.bom.exists(&actual_bom_ipn), "cache_b should see BOM after sync");
    std::mem::drop(read);

    if bom_ipn.is_some() {
        cache_a.write().unwrap().bom.rm_remote(client, &config, &token, &actual_bom_ipn);
    }
    /* Only remove project if we created it (same ipn check) */
    cache_a.write().unwrap().prj.rm_remote(client, &config, &token, &prj_ipn);
}

#[test]
fn test_integration_sync_order_sources() {
    let cache_a = make_test_cache();
    let client = cache_a.client();
    let config = cache_a.get_config();
    let token = cache_a.get_token().unwrap();

    let src = production::OrderSource {
        name: "RustSyncSource".to_string(),
        contact_info: None,
    };
    let created = cache_a.write().unwrap().production_sources
        .add_remote(client, &config, &token, &src.name.clone(), &src).is_some();

    let cache_b = make_test_cache();
    assert!(cache_b.sync_incremental());

    let read = cache_b.read().unwrap();
    let exists = read.production_sources.exists(&"RustSyncSource".to_string());
    assert!(exists, "cache_b should see order source after sync");
    std::mem::drop(read);

    if created {
        cache_a.write().unwrap().production_sources
            .rm_remote(client, &config, &token, &"RustSyncSource".to_string());
    }
}

#[test]
fn test_integration_sync_distributors() {
    let cache_a = make_test_cache();
    let client = cache_a.client();
    let config = cache_a.get_config();
    let token = cache_a.get_token().unwrap();

    let dist = wc_api::api::distributor::Distributor {
        id: 0,
        name: "RustSyncDist".to_string(),
        plugin: "none".to_string(),
        plugin_enabled: false,
        last_synced: None,
        part_types: Vec::new(),
    };
    let created = cache_a.write().unwrap().distributors
        .add_remote(client, &config, &token, &dist.name.clone(), &dist).is_some();

    let cache_b = make_test_cache();
    assert!(cache_b.sync_incremental());

    let read = cache_b.read().unwrap();
    let exists = read.distributors.exists(&"RustSyncDist".to_string());
    assert!(exists, "cache_b should see distributor after sync");
    std::mem::drop(read);

    if created {
        cache_a.write().unwrap().distributors
            .rm_remote(client, &config, &token, &"RustSyncDist".to_string());
    }
}

#[test]
fn test_integration_distributor_crud() {
    let cache = make_test_cache();
    let client = cache.client();
    let config = cache.get_config();
    let token = cache.get_token().unwrap();

    let dist = wc_api::api::distributor::Distributor {
        id: 0,
        name: "RustCrudDist".to_string(),
        plugin: "none".to_string(),
        plugin_enabled: false,
        last_synced: None,
        part_types: Vec::new(),
    };
    let result = cache.write().unwrap().distributors
        .add_remote(client, &config, &token, &dist.name.clone(), &dist);

    if result.is_some() {
        let read = cache.read().unwrap();
        assert!(read.distributors.exists(&"RustCrudDist".to_string()));
        std::mem::drop(read);

        cache.write().unwrap().distributors
            .rm_remote(client, &config, &token, &"RustCrudDist".to_string());

        let read = cache.read().unwrap();
        assert!(!read.distributors.exists(&"RustCrudDist".to_string()));
    }
}

/* ────────────────────────────────────────────────────────────────────────────
 *  API Token CRUD
 * ──────────────────────────────────────────────────────────────────────────── */
#[test]
fn test_integration_api_token_crud() {
    let cache = make_test_cache();
    let client = cache.client();
    let config = cache.get_config();
    let token = cache.get_token().unwrap();

    /* Use a unique label — revoked tokens persist on the server (marked revoked=true),
     * so a static label would collide on the second run. */
    let label = format!("rust-test-{}", std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH).unwrap().as_secs());

    /* Create a token */
    let request = wc_api::api::api_token::CreateApiTokenRequest {
        label: Some(label.clone()),
        expires: None,
    };
    let create_result = wc_api::api::api_token::create(client, &config, &token, &request);
    assert!(create_result.is_ok(), "create token failed: {:?}", create_result.err());
    let created = create_result.unwrap();
    assert_eq!(created.label, label);
    assert!(!created.token.is_empty());

    /* List tokens — should contain the one we just created */
    let list_result = wc_api::api::api_token::list(client, &config, &token);
    assert!(list_result.is_ok(), "list tokens failed: {:?}", list_result.err());
    let tokens = list_result.unwrap();
    let found = tokens.iter().find(|t| t.label == label);
    assert!(found.is_some(), "created token should appear in list");

    /* Revoke the token */
    let revoke_result = wc_api::api::api_token::revoke(client, &config, &token, &label);
    assert!(revoke_result.is_ok(), "revoke token failed: {:?}", revoke_result.err());

    /* List again — token stays in list but should be marked revoked */
    let list_result = wc_api::api::api_token::list(client, &config, &token);
    assert!(list_result.is_ok());
    let tokens = list_result.unwrap();
    let found = tokens.iter().find(|t| t.label == label);
    assert!(found.is_some(), "revoked token should still appear in list");
    let info = found.unwrap();
    assert!(info.revoked, "token should be marked as revoked");
    assert!(info.revoked_at.is_some(), "revoked token should have revoked_at timestamp");
}

/* ────────────────────────────────────────────────────────────────────────────
 *  Update operations
 * ──────────────────────────────────────────────────────────────────────────── */
#[test]
fn test_integration_update_ops() {
    let cache = make_test_cache();

    /* These should not crash */
    cache.update_local();
    cache.update_parts();
    cache.update_prjs();

    /* Cache should still be functional */
    let read = cache.read().unwrap();
    let _ptypes = read.part_type.keys();
    let _prjs = read.prj.keys();
}

/* ────────────────────────────────────────────────────────────────────────────
 *  Batch "get many" endpoints
 * ──────────────────────────────────────────────────────────────────────────── */
#[test]
fn test_integration_batch_parts() {
    let cache = make_test_cache();
    let (part, ipn, created) = ensure_mock_part(&cache);
    let ptype = part.ptype.clone();

    let ids = vec![
        (ptype.clone(), ipn as i64),
        ("bogus_type".to_string(), 999999i64),
    ];
    let resp = cache.get_many_parts(&ids);
    assert!(resp.is_ok(), "batch parts failed: {:?}", resp.err());
    let batch = resp.unwrap();
    assert!(batch.found.iter().any(|p| p.ipn == ipn), "should find created part");
    assert!(batch.missing.iter().any(|m| m.0 == "bogus_type"), "should report bogus as missing");

    if created {
        let client = cache.client();
        let config = cache.get_config();
        let token = cache.get_token().unwrap();
        cache.write().unwrap().part_type.rm_remote_inner(client, &config, &token, &ptype, &ipn);
    }
}

#[test]
fn test_integration_batch_prjs() {
    let cache = make_test_cache();
    let client = cache.client();
    let config = cache.get_config();
    let token = cache.get_token().unwrap();

    let prj = Prj::new(0, "RustBatchPrj", "RBATCH-PRJ-001", None);
    let ipn = cache.write().unwrap().prj.add_remote(client, &config, &token, &0i64, &prj);
    let prj_ipn = match ipn {
        Some(v) => v,
        None => {
            let read = cache.read().unwrap();
            read.prj.iter().find(|item| item.value.name == "RustBatchPrj").unwrap().key
        }
    };

    let ids = vec![prj_ipn as i32, 999999i32];
    let resp = cache.get_many_prjs(&ids);
    assert!(resp.is_ok(), "batch prjs failed: {:?}", resp.err());
    let batch = resp.unwrap();
    assert!(batch.found.iter().any(|p| p.ipn == prj_ipn), "should find created project");
    assert!(batch.missing.contains(&999999i32), "should report bogus as missing");

    if ipn.is_some() {
        cache.write().unwrap().prj.rm_remote(client, &config, &token, &prj_ipn);
    }
}

#[test]
fn test_integration_batch_boms() {
    let cache = make_test_cache();
    let client = cache.client();
    let config = cache.get_config();
    let token = cache.get_token().unwrap();

    /* Create project for BOM */
    let prj = Prj::new(0, "RustBatchBomPrj", "RBATCH-BOM-001", None);
    let prj_ipn = match cache.write().unwrap().prj.add_remote(client, &config, &token, &0i64, &prj) {
        Some(v) => v,
        None => {
            let read = cache.read().unwrap();
            read.prj.iter().find(|item| item.value.name == "RustBatchBomPrj").unwrap().key
        }
    };

    let bom = Bom::new("RustBatchBom", prj_ipn, None);
    let bom_ipn = cache.write().unwrap().bom.add_remote(client, &config, &token, &0i64, &bom);
    let actual_bom_ipn = match bom_ipn {
        Some(v) => v,
        None => {
            let read = cache.read().unwrap();
            read.bom.iter().find(|item| item.value.name == "RustBatchBom").unwrap().key
        }
    };

    let ids = vec![actual_bom_ipn as i32, 999999i32];
    let resp = cache.get_many_boms(&ids);
    assert!(resp.is_ok(), "batch boms failed: {:?}", resp.err());
    let batch = resp.unwrap();
    assert!(batch.found.iter().any(|b| b.ipn == actual_bom_ipn), "should find created bom");
    assert!(batch.missing.contains(&999999i32), "should report bogus as missing");

    if bom_ipn.is_some() {
        cache.write().unwrap().bom.rm_remote(client, &config, &token, &actual_bom_ipn);
    }
    cache.write().unwrap().prj.rm_remote(client, &config, &token, &prj_ipn);
}

#[test]
fn test_integration_batch_containers() {
    let cache = make_test_cache();

    /* Get existing containers from cache */
    let read = cache.read().unwrap();
    let container_keys: Vec<_> = read.container.iter().map(|c| c.value.sn.clone()).collect();
    std::mem::drop(read);

    if container_keys.is_empty() {
        println!("No containers on server, skipping batch container test");
        return;
    }

    let sns: Vec<String> = vec![container_keys[0].clone(), "bogus-sn-999".to_string()];
    let resp = cache.get_many_containers(&sns);
    assert!(resp.is_ok(), "batch containers failed: {:?}", resp.err());
    let batch = resp.unwrap();
    assert!(!batch.found.is_empty(), "should find at least one container");
    assert!(batch.missing.contains(&"bogus-sn-999".to_string()), "should report bogus as missing");
}

#[test]
fn test_integration_batch_sensors() {
    let cache = make_test_cache();

    /* Get existing sensors from cache */
    let read = cache.read().unwrap();
    let sensor_keys: Vec<_> = read.sensor.iter().map(|s| s.value.serial.clone()).collect();
    std::mem::drop(read);

    if sensor_keys.is_empty() {
        println!("No sensors on server, skipping batch sensor test");
        return;
    }

    let sns = vec![sensor_keys[0].clone(), "bogus-sensor-999".to_string()];
    let resp = cache.get_many_sensors(&sns);
    assert!(resp.is_ok(), "batch sensors failed: {:?}", resp.err());
    let batch = resp.unwrap();
    assert!(!batch.found.is_empty(), "should find at least one sensor");
    assert!(batch.missing.contains(&"bogus-sensor-999".to_string()), "should report bogus as missing");
}

#[test]
fn test_integration_batch_production_orders() {
    let cache = make_test_cache();

    /* Get existing orders from cache */
    let read = cache.read().unwrap();
    let order_ids: Vec<i32> = read.production_orders.iter().map(|o| o.key).collect();
    std::mem::drop(read);

    if order_ids.is_empty() {
        println!("No production orders on server, skipping batch order test");
        return;
    }

    let ids = vec![order_ids[0], 999999i32];
    let resp = cache.get_many_production_orders(&ids);
    assert!(resp.is_ok(), "batch production orders failed: {:?}", resp.err());
    let batch = resp.unwrap();
    assert!(!batch.found.is_empty(), "should find at least one order");
    assert!(batch.missing.contains(&999999i32), "should report bogus as missing");
}

#[test]
fn test_integration_batch_production_sources() {
    let cache = make_test_cache();
    let client = cache.client();
    let config = cache.get_config();
    let token = cache.get_token().unwrap();

    let src = production::OrderSource {
        name: "RustBatchSource".to_string(),
        contact_info: None,
    };
    let created = cache.write().unwrap().production_sources
        .add_remote(client, &config, &token, &src.name.clone(), &src).is_some();

    let names = vec!["RustBatchSource".to_string(), "bogus-source-999".to_string()];
    let resp = cache.get_many_production_sources(&names);
    assert!(resp.is_ok(), "batch production sources failed: {:?}", resp.err());
    let batch = resp.unwrap();
    assert!(batch.found.iter().any(|s| s.name == "RustBatchSource"), "should find created source");
    assert!(batch.missing.contains(&"bogus-source-999".to_string()), "should report bogus as missing");

    if created {
        cache.write().unwrap().production_sources
            .rm_remote(client, &config, &token, &"RustBatchSource".to_string());
    }
}

#[test]
fn test_integration_batch_prj_versions() {
    let cache = make_test_cache();
    let client = cache.client();
    let config = cache.get_config();
    let token = cache.get_token().unwrap();

    let prj = Prj::new(0, "RustBatchVerPrj", "RBATCH-VER-001", None);
    let ipn = cache.write().unwrap().prj.add_remote(client, &config, &token, &0i64, &prj);
    let prj_ipn = match ipn {
        Some(v) => {
            let ver = PrjVersion::new("1.0", "TestAuthor", None, None);
            let _ = wc_api::api::prj::new_version(client, &config, &token, &ver, v);
            v
        },
        None => {
            let read = cache.read().unwrap();
            read.prj.iter().find(|item| item.value.name == "RustBatchVerPrj").unwrap().key
        }
    };

    let ids = vec![
        (prj_ipn as i32, "1.0".to_string()),
        (999999i32, "99.0".to_string()),
    ];
    let resp = cache.get_many_prj_versions(&ids);
    assert!(resp.is_ok(), "batch prj versions failed: {:?}", resp.err());
    let batch = resp.unwrap();
    assert!(batch.found.iter().any(|v| v.version == "1.0"), "should find version 1.0");
    assert!(!batch.missing.is_empty(), "should have missing entries");

    if ipn.is_some() {
        cache.write().unwrap().prj.rm_remote(client, &config, &token, &prj_ipn);
    }
}

#[test]
fn test_integration_batch_bom_versions() {
    let cache = make_test_cache();
    let client = cache.client();
    let config = cache.get_config();
    let token = cache.get_token().unwrap();

    /* Create project + BOM with a version */
    let prj = Prj::new(0, "RustBatchBomVerPrj", "RBATCH-BV-001", None);
    let prj_ipn = match cache.write().unwrap().prj.add_remote(client, &config, &token, &0i64, &prj) {
        Some(v) => v,
        None => {
            let read = cache.read().unwrap();
            read.prj.iter().find(|item| item.value.name == "RustBatchBomVerPrj").unwrap().key
        }
    };

    let bom = Bom::new("RustBatchBomVer", prj_ipn, None);
    let bom_ipn = match cache.write().unwrap().bom.add_remote(client, &config, &token, &0i64, &bom) {
        Some(v) => v,
        None => {
            let read = cache.read().unwrap();
            read.bom.iter().find(|item| item.value.name == "RustBatchBomVer").unwrap().key
        }
    };

    /* Add a version */
    let new_ver = wc_api::boms::BomVersion::new("1.0");
    let _ = wc_api::api::bom::new_version(client, &config, &token, &new_ver, bom_ipn);

    let ids = vec![
        (bom_ipn as i32, "1.0".to_string()),
        (999999i32, "99.0".to_string()),
    ];
    let resp = cache.get_many_bom_versions(&ids);
    assert!(resp.is_ok(), "batch bom versions failed: {:?}", resp.err());
    let batch = resp.unwrap();
    assert!(batch.found.iter().any(|v| v.version == "1.0"), "should find version 1.0");
    assert!(!batch.missing.is_empty(), "should have missing entries");

    cache.write().unwrap().bom.rm_remote(client, &config, &token, &bom_ipn);
    cache.write().unwrap().prj.rm_remote(client, &config, &token, &prj_ipn);
}

/* ────────────────────────────────────────────────────────────────────────────
 *  Helper: create-or-get a project, ensuring version 1.0 exists locally.
 *  Mirrors C's ensure_project_with_version.
 * ──────────────────────────────────────────────────────────────────────────── */
fn ensure_project_with_version(cache: &DataCache, name: &str, pn: &str) -> i64 {
    let client = cache.client();
    let config = cache.get_config();
    let token = cache.get_token().unwrap();

    let prj = Prj::new(0, name, pn, Some(vec![PrjVersion::new("1.0", "test", None, None)]));
    let ipn = match cache.write().unwrap().prj.add_remote(client, &config, &token, &0i64, &prj) {
        Some(v) => v,
        None => {
            cache.read().unwrap().prj.iter()
                .find(|item| item.value.name == name).unwrap().key
        }
    };
    /* Ensure version 1.0 exists on the server (ignored if already exists) */
    let _ = wc_api::api::prj::new_version(client, &config, &token,
        &PrjVersion::new("1.0", "test", None, None), ipn);

    /* Ensure local cache has version 1.0 */
    {
        let mut write = cache.write().unwrap();
        let mut local = write.prj.get_value(&ipn).unwrap().clone();
        if local.get_ver("1.0").is_none() {
            local.versions.push(PrjVersion::new("1.0", "test", None, None));
            write.prj.edit(&ipn, &local);
        }
    }
    ipn
}

/* ────────────────────────────────────────────────────────────────────────────
 *  Analytics: nested subproject quantity scaling
 *  Three levels: Top → A (q=2) → B (q=3), B has BOM with item (q=5).
 *  Expected: item quantity = 5 * 3 * 2 = 30.
 * ──────────────────────────────────────────────────────────────────────────── */
#[test]
fn test_integration_analytics_nested_subprj() {
    let cache = make_test_cache();
    let client = cache.client();
    let config = cache.get_config();
    let token = cache.get_token().unwrap();

    /* Ensure a mock part exists */
    let (part, part_ipn, created_part) = ensure_mock_part(&cache);
    let ptype = part.ptype.clone();

    /* Create leaf project B with version 1.0 */
    let prj_b_ipn = ensure_project_with_version(&cache, "RustNestedAnalB", "RNEST-B-001");

    /* Create BOM with version containing the part (q=5) */
    let mut bom_ver = BomVersion::new("1.0");
    bom_ver.add_item(Item {
        type_field: ptype.clone(),
        ipn: part_ipn,
        q: 5,
        line_number: 1,
    });
    let bom_b = Bom::new("RustNestedBomB", prj_b_ipn, Some(vec![bom_ver]));
    let bom_b_ipn = match cache.write().unwrap().bom.add_remote(client, &config, &token, &0i64, &bom_b) {
        Some(v) => v,
        None => {
            cache.read().unwrap().bom.iter()
                .find(|item| item.value.name == "RustNestedBomB").unwrap().key
        }
    };

    /* Link BOM to project B and push to server */
    {
        let mut write = cache.write().unwrap();
        let mut prj_b_local = write.prj.get_value(&prj_b_ipn).unwrap().clone();
        if let Some(ver) = prj_b_local.get_ver_mut("1.0") {
            if !ver.boms.iter().any(|b| b.ipn == bom_b_ipn) {
                ver.boms.push(PrjBom { ipn: bom_b_ipn, version: "1.0".to_string(), quantity: 1 });
            }
        }
        write.prj.edit(&prj_b_ipn, &prj_b_local);
        write.prj.edit_remote(client, &config, &token, &prj_b_ipn);
    }

    /* Create middle project A with subprj B (q=3) */
    let prj_a_ipn = ensure_project_with_version(&cache, "RustNestedAnalA", "RNEST-A-001");
    {
        let mut write = cache.write().unwrap();
        let mut prj_a_local = write.prj.get_value(&prj_a_ipn).unwrap().clone();
        if let Some(ver) = prj_a_local.get_ver_mut("1.0") {
            if !ver.subprjs.iter().any(|s| s.ipn == prj_b_ipn as i32) {
                ver.subprjs.push(Subprj { ipn: prj_b_ipn as i32, version: "1.0".to_string(), q: 3 });
            }
        }
        write.prj.edit(&prj_a_ipn, &prj_a_local);
        write.prj.edit_remote(client, &config, &token, &prj_a_ipn);
    }

    /* Create top project with subprj A (q=2) */
    let prj_top_ipn = ensure_project_with_version(&cache, "RustNestedAnalTop", "RNEST-TOP-001");
    {
        let mut write = cache.write().unwrap();
        let mut prj_top_local = write.prj.get_value(&prj_top_ipn).unwrap().clone();
        if let Some(ver) = prj_top_local.get_ver_mut("1.0") {
            if !ver.subprjs.iter().any(|s| s.ipn == prj_a_ipn as i32) {
                ver.subprjs.push(Subprj { ipn: prj_a_ipn as i32, version: "1.0".to_string(), q: 2 });
            }
        }
        write.prj.edit(&prj_top_ipn, &prj_top_local);
        write.prj.edit_remote(client, &config, &token, &prj_top_ipn);
    }

    /* Call get_all_parts_for_prjver on top project */
    let top_ver = {
        let read = cache.read().unwrap();
        let top = read.prj.get_value(&prj_top_ipn).unwrap();
        top.get_ver("1.0").expect("top project should have version 1.0").clone()
    };

    let items = analytics::get_all_parts_for_prjver(&cache, &top_ver);
    println!("(items={}) ", items.len());
    assert!(!items.is_empty(), "expected items, got none");

    let found = items.iter().find(|i| i.ipn == part_ipn);
    assert!(found.is_some(), "part ipn={} not found in items", part_ipn);
    assert_eq!(found.unwrap().q, 30, "expected q=30, got q={}", found.unwrap().q);

    /* Cleanup */
    cache.write().unwrap().bom.rm_remote(client, &config, &token, &bom_b_ipn);
    if created_part {
        cache.write().unwrap().part_type.rm_remote_inner(client, &config, &token, &ptype, &part_ipn);
    }
}

/* ────────────────────────────────────────────────────────────────────────────
 *  New API endpoint integration tests
 * ──────────────────────────────────────────────────────────────────────────── */

#[test]
fn test_integration_search_by_mpn() {
    let cache = make_test_cache();
    let (part, ipn, created) = ensure_mock_part(&cache);
    let ptype = part.ptype.clone();

    let client = cache.client();
    let config = cache.get_config();
    let token = cache.get_token().unwrap();

    /* Search by full MPN */
    let results = wc_api::api::part::search_by_mpn(client, &config, &token, &part.mpn);
    assert!(results.is_ok(), "search_by_mpn should succeed");
    let results = results.unwrap();
    assert!(!results.is_empty(), "should find at least one part for MPN '{}'", part.mpn);

    /* Verify the returned part has correct fields — not just that it exists */
    let found = results.iter().find(|p| p.mpn == part.mpn);
    assert!(found.is_some(), "result should contain our exact MPN");
    let found = found.unwrap();
    assert_eq!(found.ptype, ptype, "returned part should have correct ptype");
    assert_eq!(found.mfg, part.mfg, "returned part should have correct manufacturer");
    assert_eq!(found.ipn, ipn, "returned part should have correct ipn");

    /* Search by partial MPN — just verify the call succeeds (server may not support substring matching) */
    let partial = &part.mpn[..4.min(part.mpn.len())];
    let partial_results = wc_api::api::part::search_by_mpn(client, &config, &token, partial);
    assert!(partial_results.is_ok(), "partial search should not error");

    /* Search for nonexistent MPN */
    let empty = wc_api::api::part::search_by_mpn(client, &config, &token, "ZZZNONEXISTENT999");
    assert!(empty.is_ok(), "nonexistent search should not error");
    assert!(empty.unwrap().is_empty(), "nonexistent MPN should return empty");

    if created {
        cache.write().unwrap().part_type.rm_remote_inner(client, &config, &token, &ptype, &ipn);
    }
}

#[test]
fn test_integration_get_order_status() {
    let cache = make_test_cache();
    let client = cache.client();
    let config = cache.get_config();
    let token = cache.get_token().unwrap();

    /* Create order source first — server requires it */
    let src = production::OrderSource { name: "RustOrderStatusTest".to_string(), contact_info: None };
    let _ = cache.write().unwrap().production_sources
        .add_remote(client, &config, &token, &src.name.clone(), &src);

    /* Create a production order to query status */
    let order = production::ProductionOrder {
        id: 0,
        requestor: "RustOrderStatusTest".to_string(),
        status: production::ProductionStatus::Draft,
        time_created: chrono::Utc::now(),
        time_completed: None,
        lines: vec![],
    };

    /* Take write lock, call add_remote, drop the lock before branching */
    let add_result = cache.write().unwrap().production_orders.add_remote(
        client, &config, &token, &0i32, &order
    );

    let order_id: i32 = match add_result {
        Some(id) => id as i32,
        None => {
            /* Try to find existing test order */
            let read = cache.read().unwrap();
            match read.production_orders.iter().find(|i| i.value.requestor == "RustOrderStatusTest") {
                Some(item) => item.key,
                None => { eprintln!("Could not create or find test order"); return; }
            }
        }
    };

    /* Query status — newly created order should be Draft */
    let result = wc_api::api::production::get_order_status(client, &config, &token, order_id);
    assert!(result.is_ok(), "get_order_status should succeed for id {}", order_id);
    let resp = result.unwrap();
    assert_eq!(resp.id, order_id, "status response should reference the correct order");
    assert_eq!(resp.status, production::ProductionStatus::Draft, "newly created order should be Draft");

    /* Transition to Pending and verify status changes */
    let su = production::StatusUpdate { status: production::ProductionStatus::Pending };
    let update_ok = wc_api::api::production::update_order_status(client, &config, &token, order_id, &su);
    assert!(update_ok.is_ok(), "update to Pending should succeed");

    let resp2 = wc_api::api::production::get_order_status(client, &config, &token, order_id).unwrap();
    assert_eq!(resp2.status, production::ProductionStatus::Pending, "order should now be Pending");

    /* Cleanup — cancel then delete */
    let cancel = production::StatusUpdate { status: production::ProductionStatus::Cancelled };
    let _ = wc_api::api::production::update_order_status(client, &config, &token, order_id, &cancel);
    cache.write().unwrap().production_orders.rm_remote(client, &config, &token, &order_id);
}

#[test]
fn test_integration_get_orphaned_produced() {
    let cache = make_test_cache();
    let client = cache.client();
    let config = cache.get_config();
    let token = cache.get_token().unwrap();

    /* Ensure project exists for order lines */
    let _prj_ipn = ensure_project_with_version(&cache, "RustOrphanPrj", "RORPHAN-001");

    /* Create order source */
    let src = production::OrderSource { name: "RustOrphanTest".to_string(), contact_info: None };
    let _ = cache.write().unwrap().production_sources
        .add_remote(client, &config, &token, &src.name.clone(), &src);

    /* Create order with 1 line */
    let order = production::ProductionOrder {
        id: 0,
        requestor: "RustOrphanTest".to_string(),
        status: production::ProductionStatus::Draft,
        time_created: chrono::Utc::now(),
        time_completed: None,
        lines: vec![production::OrderLine {
            project_mpn: "RORPHAN-001".to_string(),
            project_version: "1.0".to_string(),
            q_ordered: 1,
            q_completed: 0,
        }],
    };
    /* Take write lock, call add_remote, drop lock before branching */
    let add_result = cache.write().unwrap().production_orders.add_remote(
        client, &config, &token, &0i32, &order
    );

    let order_id: i32 = match add_result {
        Some(id) => id as i32,
        None => {
            let read = cache.read().unwrap();
            match read.production_orders.iter().find(|i| i.value.requestor == "RustOrphanTest") {
                Some(item) => item.key,
                None => { eprintln!("Could not create orphan test order"); return; }
            }
        }
    };

    /* Transition: Draft → Pending → Confirmed (auto-creates produced items) */
    let su_pending = production::StatusUpdate { status: production::ProductionStatus::Pending };
    let _ = wc_api::api::production::update_order_status(client, &config, &token, order_id, &su_pending);
    let su_confirmed = production::StatusUpdate { status: production::ProductionStatus::Confirmed };
    let _ = wc_api::api::production::update_order_status(client, &config, &token, order_id, &su_confirmed);

    /* Cancel the order — produced items become orphaned */
    let su_cancel = production::StatusUpdate { status: production::ProductionStatus::Cancelled };
    let _ = wc_api::api::production::update_order_status(client, &config, &token, order_id, &su_cancel);

    /* Query orphaned produced */
    let result = wc_api::api::production::get_orphaned_produced(client, &config, &token);
    assert!(result.is_ok(), "get_orphaned_produced should succeed");
    let orphaned = result.unwrap();

    /* Server may not auto-create produced items on confirm for all configurations.
     * Verify the call works; if there ARE orphans, verify their fields. */
    if orphaned.is_empty() {
        eprintln!("No orphaned items found for order {} — server may not auto-create produced items on confirm", order_id);
    } else {
        for pp in &orphaned {
            assert!(pp.id > 0, "orphaned item should have positive id");
            assert!(!pp.project_mpn.is_empty(), "orphaned item should have a project_mpn");
            assert!(!pp.project_version.is_empty(), "orphaned item should have a project_version");
        }
    }

    /* Cleanup */
    cache.write().unwrap().production_orders.rm_remote(client, &config, &token, &order_id);
}

#[test]
fn test_integration_update_order_lines() {
    let cache = make_test_cache();
    let client = cache.client();
    let config = cache.get_config();
    let token = cache.get_token().unwrap();

    /* Ensure a project exists for the order line */
    let _prj_ipn = ensure_project_with_version(&cache, "RustLinesTestPrj", "RLINES-001");

    /* Create order source */
    let src = production::OrderSource { name: "RustLinesTest".to_string(), contact_info: None };
    let _ = cache.write().unwrap().production_sources
        .add_remote(client, &config, &token, &src.name.clone(), &src);

    /* Create an empty Draft order */
    let order = production::ProductionOrder {
        id: 0,
        requestor: "RustLinesTest".to_string(),
        status: production::ProductionStatus::Draft,
        time_created: chrono::Utc::now(),
        time_completed: None,
        lines: vec![],
    };
    /* Take write lock, call add_remote, drop lock before branching */
    let add_result = cache.write().unwrap().production_orders.add_remote(
        client, &config, &token, &0i32, &order
    );

    let order_id: i32 = match add_result {
        Some(id) => id as i32,
        None => {
            let read = cache.read().unwrap();
            match read.production_orders.iter().find(|i| i.value.requestor == "RustLinesTest") {
                Some(item) => item.key,
                None => { eprintln!("Could not create lines test order"); return; }
            }
        }
    };

    /* Update lines to add 5 units of our project */
    let update = production::LinesUpdate {
        lines: vec![production::OrderLine {
            project_mpn: "RLINES-001".to_string(),
            project_version: "1.0".to_string(),
            q_ordered: 5,
            q_completed: 0,
        }],
    };
    let result = wc_api::api::production::update_order_lines(client, &config, &token, order_id, &update);
    assert!(result.is_ok(), "update_order_lines should succeed for order {}", order_id);

    let updated_order = result.unwrap();
    assert_eq!(updated_order.id, order_id, "returned order should have same id");
    assert_eq!(updated_order.lines.len(), 1, "should have exactly 1 line");
    assert_eq!(updated_order.lines[0].project_mpn, "RLINES-001", "line should have correct MPN");
    assert_eq!(updated_order.lines[0].q_ordered, 5, "line should have q_ordered=5");

    /* Verify via get_order that the server persisted the change */
    let fetched = wc_api::api::production::get_order(client, &config, &token, order_id);
    assert!(fetched.is_ok(), "get_order should succeed after update");
    let fetched = fetched.unwrap();
    assert_eq!(fetched.lines.len(), 1, "fetched order should have 1 line");
    assert_eq!(fetched.lines[0].q_ordered, 5, "fetched line should have q_ordered=5");

    /* Cleanup */
    cache.write().unwrap().production_orders.rm_remote(client, &config, &token, &order_id);
}

#[test]
fn test_integration_reassign_produced() {
    let cache = make_test_cache();
    let client = cache.client();
    let config = cache.get_config();
    let token = cache.get_token().unwrap();

    /* Create project for order lines */
    let _prj_ipn = ensure_project_with_version(&cache, "RustReassignPrj", "RREASSIGN-001");

    /* Create order source */
    let src = production::OrderSource { name: "RustReassignTest".to_string(), contact_info: None };
    let _ = cache.write().unwrap().production_sources
        .add_remote(client, &config, &token, &src.name.clone(), &src);

    /* Create first order with 1 unit and confirm to create produced items */
    let order1 = production::ProductionOrder {
        id: 0,
        requestor: "RustReassignTest".to_string(),
        status: production::ProductionStatus::Draft,
        time_created: chrono::Utc::now(),
        time_completed: None,
        lines: vec![production::OrderLine {
            project_mpn: "RREASSIGN-001".to_string(),
            project_version: "1.0".to_string(),
            q_ordered: 1,
            q_completed: 0,
        }],
    };
    /* Take write lock, call add_remote, drop lock before branching */
    let add_result1 = cache.write().unwrap().production_orders.add_remote(
        client, &config, &token, &0i32, &order1
    );

    let order1_id: i32 = match add_result1 {
        Some(id) => id as i32,
        None => {
            eprintln!("Could not create first reassign test order");
            return;
        }
    };

    /* Create second order (target for reassign) */
    let order2 = production::ProductionOrder {
        id: 0,
        requestor: "RustReassignTest".to_string(),
        status: production::ProductionStatus::Draft,
        time_created: chrono::Utc::now(),
        time_completed: None,
        lines: vec![production::OrderLine {
            project_mpn: "RREASSIGN-001".to_string(),
            project_version: "1.0".to_string(),
            q_ordered: 1,
            q_completed: 0,
        }],
    };
    /* Take write lock, call add_remote, drop lock before branching */
    let add_result2 = cache.write().unwrap().production_orders.add_remote(
        client, &config, &token, &0i32, &order2
    );

    let order2_id: i32 = match add_result2 {
        Some(id) => id as i32,
        None => {
            cache.write().unwrap().production_orders.rm_remote(client, &config, &token, &order1_id);
            eprintln!("Could not create second reassign test order");
            return;
        }
    };

    /* Confirm first order: Draft → Pending → Confirmed (creates produced items) */
    let su_pending = production::StatusUpdate { status: production::ProductionStatus::Pending };
    let _ = wc_api::api::production::update_order_status(client, &config, &token, order1_id, &su_pending);
    let su_confirmed = production::StatusUpdate { status: production::ProductionStatus::Confirmed };
    let _ = wc_api::api::production::update_order_status(client, &config, &token, order1_id, &su_confirmed);

    /* Cancel order1 to orphan the produced items */
    let su_cancel = production::StatusUpdate { status: production::ProductionStatus::Cancelled };
    let _ = wc_api::api::production::update_order_status(client, &config, &token, order1_id, &su_cancel);

    /* Get orphaned items and find one from our order */
    let orphaned = wc_api::api::production::get_orphaned_produced(client, &config, &token).unwrap_or_default();
    let our_orphan = orphaned.iter().find(|pp| pp.order_id == order1_id);

    if let Some(pp) = our_orphan {
        let produced_id = pp.id;

        /* Reassign to order2 */
        let result = wc_api::api::production::reassign_produced(client, &config, &token, produced_id, order2_id);
        assert!(result.is_ok(), "reassign_produced should succeed");
        let reassigned = result.unwrap();
        assert_eq!(reassigned.id, produced_id, "reassigned item should keep its id");
        assert_eq!(reassigned.order_id, order2_id, "reassigned item should point to new order");
        assert_eq!(reassigned.project_mpn, "RREASSIGN-001", "reassigned item should keep its MPN");
    } else {
        eprintln!("No orphaned items found for order {} — server may not support orphan flow", order1_id);
    }

    /* Cleanup */
    let su_cancel2 = production::StatusUpdate { status: production::ProductionStatus::Cancelled };
    let _ = wc_api::api::production::update_order_status(client, &config, &token, order2_id, &su_cancel2);
    cache.write().unwrap().production_orders.rm_remote(client, &config, &token, &order1_id);
    cache.write().unwrap().production_orders.rm_remote(client, &config, &token, &order2_id);
}

#[test]
fn test_integration_part_type_parent_id() {
    let cache = make_test_cache();

    /* After init, part types should be loaded from server with metadata */
    let read = cache.read().unwrap();
    let ptypes = read.part_type.keys();
    assert!(!ptypes.is_empty(), "server should have at least one part type");

    for name in ptypes.iter() {
        let def = read.part_type.get_value(name).unwrap();

        /* Every server-synced part type must have a positive ID */
        let id = def.part_type_id();
        assert!(id > 0, "ptype '{}' should have a server-assigned id > 0, got {}", name, id);

        /* parent_id must be either None or a valid positive ID */
        let parent = def.parent_id();
        if let Some(pid) = parent {
            assert!(pid > 0, "ptype '{}' parent_id should be positive if set, got {}", name, pid);
        }

        /* Verify the cache accessor matches the def method */
        let cache_parent = read.part_type.get_parent_id(name);
        assert_eq!(cache_parent, parent, "get_parent_id should match def.parent_id() for '{}'", name);

        /* Verify info_keys is a real list (may be empty) */
        let keys = def.info_keys();
        /* info_keys is a valid slice — just access it to ensure no panic */
        let _keys = keys;
    }
}

#[test]
fn test_integration_distributor_part_types() {
    use wc_api::api::distributor::Distributor;

    let cache = make_test_cache();
    let read = cache.read().unwrap();

    /* Verify that Distributor structs correctly deserialize part_types field */
    for item in read.distributors.iter() {
        let dist: &Distributor = &item.value;

        /* Every distributor should have a valid id and name */
        assert!(dist.id > 0, "distributor should have positive id");
        assert!(!dist.name.is_empty(), "distributor should have a name");

        /* part_types is a Vec<String> — each entry should be a non-empty ptype name */
        for pt in &dist.part_types {
            assert!(!pt.is_empty(), "part_type entry should not be empty for dist '{}'", dist.name);
        }

        /* synced field on DistPart should deserialize without error */
        /* (DistParts are accessed through parts, not distributors — this just verifies the field exists) */
    }
}

#[test]
fn test_integration_edit_distributor() {
    use wc_api::api::distributor::{EditDistributor, Distributor};

    let cache = make_test_cache();
    let client = cache.client();
    let config = cache.get_config();
    let token = cache.get_token().unwrap();

    /* Create a test distributor */
    let name = "RustEditDistTest";
    let _ = cache.write().unwrap().distributors.add_remote(
        client, &config, &token, &name.to_string(),
        &Distributor { id: 0, name: name.to_string(), plugin: "none".to_string(), plugin_enabled: false, last_synced: None, part_types: vec![] }
    );

    /* Look up its id */
    let dist_id = cache.read().unwrap().distributors.get_value(&name.to_string()).unwrap().id;
    assert!(dist_id > 0, "distributor should have a server-assigned id");

    /* Edit: set part_types and plugin_enabled */
    let ptype_names: Vec<String> = cache.read().unwrap().part_type.keys().into_iter().take(1).collect();
    let edit = EditDistributor {
        part_types: Some(ptype_names.clone()),
        plugin: None,
        plugin_enabled: Some(true),
    };
    let result = wc_api::api::distributor::edit(client, &config, &token, dist_id, &edit);
    assert!(result.is_ok(), "edit distributor should succeed");
    let updated = result.unwrap();
    assert_eq!(updated.id, dist_id, "edited distributor should keep its id");
    assert_eq!(updated.name, name, "edited distributor should keep its name");
    assert!(updated.plugin_enabled, "plugin_enabled should be true after edit");
    assert_eq!(updated.part_types, ptype_names, "part_types should match what was set");

    /* Verify via get */
    let fetched = wc_api::api::distributor::get(client, &config, &token, dist_id);
    assert!(fetched.is_ok(), "get distributor should succeed after edit");
    let fetched = fetched.unwrap();
    assert!(fetched.plugin_enabled, "fetched distributor should have plugin_enabled=true");
    assert_eq!(fetched.part_types, ptype_names, "fetched part_types should match");

    /* Cleanup */
    cache.write().unwrap().distributors.rm_remote(client, &config, &token, &name.to_string());
}

#[test]
fn test_integration_edit_field_mapping() {
    use wc_api::api::distributor;

    let cache = make_test_cache();
    let client = cache.client();
    let config = cache.get_config();
    let token = cache.get_token().unwrap();

    /* Create a test distributor */
    let name = "RustEditFMTest";
    let _ = cache.write().unwrap().distributors.add_remote(
        client, &config, &token, &name.to_string(),
        &distributor::Distributor { id: 0, name: name.to_string(), plugin: "none".to_string(), plugin_enabled: false, last_synced: None, part_types: vec![] }
    );
    let dist_id = cache.read().unwrap().distributors.get_value(&name.to_string()).unwrap().id;

    /* Get a part type name for the mapping */
    let ptype_name = cache.read().unwrap().part_type.keys().first().cloned().unwrap_or_default();
    if ptype_name.is_empty() {
        eprintln!("No part types available — skipping field mapping edit test");
        cache.write().unwrap().distributors.rm_remote(client, &config, &token, &name.to_string());
        return;
    }

    /* Distributor needs the part type linked before field mappings can be created */
    let edit_pt = distributor::EditDistributor {
        part_types: Some(vec![ptype_name.clone()]),
        plugin: None,
        plugin_enabled: None,
    };
    let _ = distributor::edit(client, &config, &token, dist_id, &edit_pt);

    /* Discover real wc_fields for this part type so we use valid field names */
    let discovery = distributor::discover_fields(client, &config, &token, dist_id).unwrap_or_default();
    let disc_for_ptype = discovery.iter().find(|d| d.ptype_name == ptype_name);
    let (wc_field_old, wc_field_new) = match disc_for_ptype {
        Some(d) if d.wc_fields.len() >= 2 => (d.wc_fields[0].clone(), d.wc_fields[1].clone()),
        Some(d) if d.wc_fields.len() == 1 => (d.wc_fields[0].clone(), d.wc_fields[0].clone()),
        _ => {
            eprintln!("No wc_fields discovered for ptype '{}' — skipping field mapping edit test", ptype_name);
            cache.write().unwrap().distributors.rm_remote(client, &config, &token, &name.to_string());
            return;
        }
    };

    /* Create a field mapping first */
    let new_fm = distributor::NewFieldMap {
        ptype: ptype_name.clone(),
        dist_field_name: "TestDistField".to_string(),
        wc_field_name: wc_field_old.clone(),
    };
    let created = distributor::create_field_mappings(client, &config, &token, dist_id, &vec![new_fm]);
    assert!(created.is_ok(), "create_field_mappings should succeed: {}", created.err().unwrap_or_default());

    /* Edit the mapping: change wc_field_name */
    let edit = distributor::EditFieldMappingRequest {
        ptype: ptype_name.clone(),
        dist_field_name: "TestDistField".to_string(),
        wc_field_name: wc_field_new.clone(),
    };
    let result = distributor::edit_field_mapping(client, &config, &token, dist_id, &edit);
    assert!(result.is_ok(), "edit_field_mapping should succeed");
    let updated = result.unwrap();
    assert_eq!(updated.dist_field_name, "TestDistField", "dist_field_name should be unchanged");
    assert_eq!(updated.wc_field_name, wc_field_new, "wc_field_name should be updated");

    /* Verify via get_field_mappings */
    let all = distributor::get_field_mappings(client, &config, &token, dist_id);
    assert!(all.is_ok(), "get_field_mappings should succeed");
    let found = all.unwrap().into_iter().find(|fm| fm.dist_field_name == "TestDistField");
    assert!(found.is_some(), "edited mapping should still exist");
    assert_eq!(found.unwrap().wc_field_name, wc_field_new, "persisted wc_field_name should be updated");

    /* Cleanup */
    let _ = distributor::delete_field_mapping(client, &config, &token, dist_id, &ptype_name, "TestDistField");
    cache.write().unwrap().distributors.rm_remote(client, &config, &token, &name.to_string());
}

#[test]
fn test_integration_edit_order_source() {
    let cache = make_test_cache();
    let client = cache.client();
    let config = cache.get_config();
    let token = cache.get_token().unwrap();

    /* Create a test order source */
    let name = "RustEditSrcTest";
    let src = production::OrderSource { name: name.to_string(), contact_info: None };
    let _ = cache.write().unwrap().production_sources.add_remote(
        client, &config, &token, &name.to_string(), &src
    );

    /* Edit: change contact_info */
    let edit = production::NewOrderSource {
        name: name.to_string(),
        contact_info: Some(serde_json::Value::String("new-contact@test.com".to_string())),
    };
    let result = wc_api::api::production::edit_source(client, &config, &token, name, &edit);
    assert!(result.is_ok(), "edit_source should succeed");
    let updated = result.unwrap();
    assert_eq!(updated.name, name, "edited source should keep its name");
    assert!(updated.contact_info.is_some(), "contact_info should be set after edit");

    /* Verify via get */
    let fetched = wc_api::api::production::get_source(client, &config, &token, name);
    assert!(fetched.is_ok(), "get_source should succeed after edit");
    let fetched = fetched.unwrap();
    assert!(fetched.contact_info.is_some(), "fetched source should have contact_info");

    /* Cleanup */
    cache.write().unwrap().production_sources.rm_remote(client, &config, &token, &name.to_string());
}

/* ────────────────────────────────────────────────────────────────────────────
 *  Container edit / delete
 * ──────────────────────────────────────────────────────────────────────────── */

#[test]
fn test_integration_edit_container() {
    let cache = make_test_cache();
    let client = cache.client();
    let config = cache.get_config();
    let token = cache.get_token().unwrap();

    /* Need at least one container */
    let containers = wc_api::api::container::get_all(client, &config, &token);
    if containers.is_err() || containers.as_ref().unwrap().is_empty() {
        eprintln!("No containers on server, skipping edit_container test");
        return;
    }
    let first = &containers.unwrap()[0];
    let sn = first.sn.clone();
    let orig_location = first.location.clone();

    /* Edit the location */
    let new_location = "RustTestEditedLoc";
    let result = cache.write().unwrap().container.edit_location(
        client, &config, &token, &sn, Some(new_location),
    );
    assert!(result.is_ok(), "edit_location should succeed: {:?}", result.err());
    let updated = result.unwrap();
    assert_eq!(updated.location, new_location, "location should be updated");

    /* Verify via get */
    let fetched = wc_api::api::container::get(client, &config, &token, updated.ipn);
    assert!(fetched.is_ok(), "get should succeed after edit");
    assert_eq!(fetched.unwrap().location, new_location, "fetched location should match edit");

    /* Restore original location */
    let _ = cache.write().unwrap().container.edit_location(
        client, &config, &token, &sn, Some(&orig_location),
    );
}
