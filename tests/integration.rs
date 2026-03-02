/// Integration tests for wc-api that require a running server.
/// Mirrors the CFFI integration tests in c_test/main.c.
/// Tests fail if the server is unavailable — that is expected.

mod common;

use wc_api::data::DataCache;
use wc_api::data::cache::{RemoteConnection, NestedCache, RemoteInner};
use wc_api::parts::{Part, mock_part};
use wc_api::prjs::{Prj, PrjVersion};
use wc_api::boms::Bom;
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
