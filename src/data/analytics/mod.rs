#![allow(unused_imports)]

use super::*;
use crate::{sensors, containers, parts, prjs, boms};
use rust_decimal::prelude::*;
use std::{collections::{BTreeSet, HashSet}, iter::FromIterator};

pub mod ffi;
pub mod data_conversion;
pub use data_conversion::*;

pub fn get_all_parts_for_prjver(cache: &DataCache, prj: &prjs::PrjVersion) -> Vec<boms::Item> {

    let mut total_items: Vec<boms::Item> = vec![];

    for subprj in prj.subprjs.iter() {
        let subprj_q = subprj.q;
        let p = match prjs::PrjVersion::from_cache(&subprj, cache) {
            Some(v) => v,
            None => {
                println!("Issue getting project version from cache: {}:{}", subprj.ipn, subprj.version);
                return vec![]
            }
        };

        let mut sub_items = get_all_parts_for_prjver(cache, &p);
        for item in sub_items.iter_mut() {
            item.q *= subprj_q as i64;
        }
        total_items.extend(sub_items);
    }

    /* Add BOMs from this project too */
    let prj_bvec = boms::BomVersion::from_cache_vec(&prj.boms, cache);
    for b in prj_bvec.into_iter() {
        total_items.extend(b.items);
    }

    /* Filter out BOM items that duplicate a subproject (project-linked part
     * whose prj_ipn matches an existing subproject IPN) */
    let subprj_ipns: HashSet<i64> = prj.subprjs.iter()
        .map(|s| s.ipn as i64).collect();

    if !subprj_ipns.is_empty() {
        total_items.retain(|item| {
            if let Some(part) = parts::Part::from_cache(item, cache) {
                if let Some(pipn) = part.prj_ipn {
                    if subprj_ipns.contains(&pipn) {
                        eprintln!("[wc-api] analytics: skipping BOM item {}:{} — already included as subproject (prj_ipn={})",
                            item.type_field, item.ipn, pipn);
                        return false;
                    }
                }
            }
            true
        });
    }

    /* Combine duplicates */
    let mut items: Vec<boms::Item> = total_items.clone();
    items.sort_by(|a, b| (&a.type_field, &a.ipn).cmp(&(&b.type_field, &b.ipn)));
    items.dedup_by(|a, b| (a.type_field == b.type_field) && (a.ipn == b.ipn) );

    /* Make sure that the quantities are updated for each item */
    for item in items.iter_mut() {
        let duplicates: Vec<boms::Item> = total_items.iter_mut()
            .filter(|x| (x.type_field == item.type_field) && (x.ipn == item.ipn) )
            .map(|x| x.clone())
            .collect();
        let mut q = 0;
        for p in duplicates.iter() {
            q += p.q;
        }
        item.q = q;
    }


    return items;
}

/// Build a composite Bom that flattens all subproject BOMs into a single BomVersion.
/// Items are deduplicated and quantities scaled by subproject multipliers.
pub fn get_composite_bom_for_prjver(cache: &DataCache, prj: &prjs::PrjVersion) -> boms::Bom {
    let items = get_all_parts_for_prjver(cache, prj);
    let mut ver = boms::BomVersion::new("composite");
    for item in items {
        ver.add_item(item);
    }
    boms::Bom::new("Composite", 0, Some(vec![ver]))
}

/// Returns a vector of parts that have insufficient quantities, with the difference in amount that is required to fulfil the amount to make
pub fn get_prj_insufficient_stock(cache: &DataCache, prj: &prjs::PrjVersion, q: i64) -> Result<Vec<(parts::Part, i64)>, String> {
    let items = get_all_parts_for_prjver(cache, prj);
    let mut insufficient_parts: Vec<(parts::Part, i64)> = vec![];
    for item in items.iter() {
        let part = match parts::Part::from_cache(&item, cache) {
            Some(p) => p,
            None => return Err(format!("Missing part: {}:{}", item.type_field, item.ipn))
        };
        let part_quantity = match cache.get_part_all_sensor_quantity(&part.ptype, part.ipn) {
            Some(v) => v,
            None => return Err(format!("Database error, could not get quantity for part: {}:{}", &part.ptype, &part.ipn))
        };
        let (_dist_moq, moq) = match part.get_moq(){
            Some(v) => v,
            None => return Err(format!("No distributor information for part: {}:{}", part.ptype, part.ipn))
        };
        let total_q = item.q * q;
        let difference = total_q - part_quantity;
        if (difference != 0) && (part_quantity < total_q) {
            if difference < moq {
                insufficient_parts.push((part, moq));
            }
            else {
                let to_order;
                if moq == 1 {
                    to_order = difference;
                }
                else {
                    /* Need to determine multiple of MOQ to order */
                    let moq_div = difference / moq;
                    let moq_mod = difference % moq;
                    if moq_mod != 0 {
                        to_order = (moq_div + 1 ) * moq;
                    }
                    else {
                        to_order = moq_div * moq;
                    }
                }
                insufficient_parts.push((part, to_order));
            }
        }
    }

    insufficient_parts.sort();

    // insufficient_parts.sort_by(|a, b| {
    //     if a.0.ptype == b.0.ptype {
    //         a.0.ipn.cmp(&b.0.ipn)
    //     }
    //     else {
    //         a.0.ptype.cmp(&b.0.ptype)
    //     }
    // });
    return Ok(insufficient_parts);
}

/// Determine the total cost of a project, with optimal values from distributors. Quantity is multiple
/// of projects to order
/// TODO: Need to determine optimal BOM to order from, as not clear how to provide information at the moment
pub fn get_prj_optimal_cost(cache: &DataCache, prj: &prjs::PrjVersion, q: i64) -> Result<f64, String> {
    let items = get_all_parts_for_prjver(cache, prj);
    let mut total_cost = Decimal::from(0);
    for item in items.iter() {
        let part = match parts::Part::from_cache(&item, cache) {
            Some(p) => p,
            None => return Err(format!("Missing part: {}:{}", item.type_field, item.ipn))
        };
        let total_q = item.q * q;

        let cost = match part.get_best_pb(total_q) {
            Some(v) => {
                let (price, _q) = v;
                match Decimal::from_f64(price){
                    Some(x) => x,
                    None => return Err(format!("Could not convert float to decimal type: {}", price))
                }
            },
            None => return Err(format!("Did not find distributor information for pricing for part: {}:{}", &part.ptype, part.ipn))
        };
        total_cost += cost;
    }

    let cost_float = match Decimal::to_f64(&total_cost) {
        Some(v) => v,
        None => return Err(format!("Could not convert total cost to float: {}", total_cost))
    };

    return Ok(cost_float);
}

/// Determine the total cost of a project, with optimal values from distributors. Quantity is multiple
/// of projects to order
/// TODO: Need to determine optimal BOM to order from, as not clear how to provide information at the moment
pub fn get_prj_optimal_unit_cost(cache: &DataCache, prj: &prjs::PrjVersion, q: i64) -> Result<f64, String> {
    let items = get_all_parts_for_prjver(cache, prj);
    let mut total_cost = Decimal::from(0);
    for item in items.iter() {
        let part = match parts::Part::from_cache(&item, cache) {
            Some(p) => p,
            None => return Err(format!("Missing part: {}:{}", item.type_field, item.ipn))
        };
        let total_q = item.q * q;

        let cost = match part.get_best_pb(total_q) {
            Some(v) => {
                let (price, _q) = v;
                match Decimal::from_f64(price){
                    Some(x) => x,
                    None => return Err(format!("Could not convert float to decimal type: {}", price))
                }
            },
            None => return Err(format!("Did not find distributor information for pricing for part: {}:{}", &part.ptype, part.ipn))
        };
        total_cost += cost;
    }

    let q_dec = match Decimal::from_i64(q) {
        Some(v) => v,
        None => return Err(format!("Could not convert quantity {} to decimal type", q))
    };

    let unit_cost_dec = total_cost / q_dec;

    let cost_float = match Decimal::to_f64(&unit_cost_dec) {
        Some(v) => v,
        None => return Err(format!("Could not convert per unit cost to float: {}", unit_cost_dec))
    };

    return Ok(cost_float);
}

/// Determine the total cost of a project, with optimal values from distributors. Quantity is multiple
/// of projects to order
pub fn get_prj_cost(cache: &DataCache, prj: &prjs::PrjVersion, q: i64) -> Result<f64, String> {
    let items = get_all_parts_for_prjver(cache, prj);
    let mut total_cost = Decimal::from(0);
    for item in items.iter() {
        let part = match parts::Part::from_cache(&item, cache) {
            Some(p) => p,
            None => return Err(format!("Missing part: {}:{}", item.type_field, item.ipn))
        };
        let total_q = item.q * q;

        let cost = match part.get_pb(total_q) {
            Some(v) => {
                match Decimal::from_f64(v){
                    Some(x) => x,
                    None => return Err(format!("Could not convert float to decimal type: {}", v))
                }
            },
            None => return Err(format!("Did not find distributor information for pricing for part: {}:{}", &part.ptype, part.ipn))
        };
        total_cost += cost;
    }

    let cost_float = match Decimal::to_f64(&total_cost) {
        Some(v) => v,
        None => return Err(format!("Could not convert total cost to float: {}", total_cost))
    };

    return Ok(cost_float);

}

/// Determine the unit cost of a project, with optimal values from distributors. Quantity is multiple
/// of projects to order
pub fn get_prj_unit_cost(cache: &DataCache, prj: &prjs::PrjVersion, q: i64) -> Result<f64, String> {
    let items = get_all_parts_for_prjver(cache, prj);
    let mut total_cost = Decimal::from(0);
    for item in items.iter() {
        let part = match parts::Part::from_cache(&item, cache) {
            Some(p) => p,
            None => return Err(format!("Missing part: {}:{}", item.type_field, item.ipn))
        };
        let total_q = item.q * q;

        let cost = match part.get_pb(total_q) {
            Some(v) => {
                match Decimal::from_f64(v){
                    Some(x) => x,
                    None => return Err(format!("Could not convert float to decimal type: {}", v))
                }
            },
            None => return Err(format!("Did not find distributor information for pricing for part: {}:{}", &part.ptype, part.ipn))
        };
        total_cost += cost;
    }

    std::mem::drop(items);

    let q_dec = match Decimal::from_i64(q) {
        Some(v) => v,
        None => return Err(format!("Could not convert quantity {} to decimal type", q))
    };

    let unit_cost_dec = total_cost / q_dec;

    let cost_float = match Decimal::to_f64(&unit_cost_dec) {
        Some(v) => v,
        None => return Err(format!("Could not convert per unit cost to float: {}", unit_cost_dec))
    };

    return Ok(cost_float);

}

/// Get all parts of a specific part type with a certain lifecycle status
pub fn get_ptype_parts_lifecycle(cache: &DataCache, ptype: &str, status: crate::lifecycle::Lifecycle ) -> Result<Vec<parts::Part>, String> {
    let read_lock = cache.read().unwrap();
    let part_type = match read_lock.part_type.get_value(&ptype.to_string()) {
        Some(v) => v,
        None => return Err(format!("Part type: {} does not exist.", ptype))
    };

    let parts = part_type.values().iter()
        .filter(|x| x.lifecycle == status )
        .map(|x| x.clone())
        .collect::<Vec<parts::Part>>();

    return Ok(parts);
}

/// Get number of parts that are in a specific lifecycle
pub fn get_ptype_parts_lifecycle_len(cache: &DataCache, ptype: &str, status: crate::lifecycle::Lifecycle ) -> Result<usize, String> {
    let parts = get_ptype_parts_lifecycle(cache, ptype, status)?;
    return Ok(parts.len());
}

/// Find all parts with a given distributor name
pub fn get_parts_from_dist(cache: &DataCache, dist_name: &str) -> Vec<parts::Part> {
    let mut total_parts = vec![];
    for ptype in cache.read().unwrap().part_type.iter() {
        let parts = ptype.value.values().iter()
            .filter(|x| x.get_dist(dist_name).is_some() )
            .map(|x| x.clone())
            .collect::<Vec<parts::Part>>();
        total_parts.extend(parts);
    }

    return total_parts;
}

/// Find related parts in the cache for a given info field
pub fn get_related_part( cache: &DataCache, ptype: &str, key: &str, val: &str ) -> Result<Vec<parts::Part>, String> {
    let read_lock = cache.read().unwrap();
    let part_type = match read_lock.part_type.get_value(&ptype.to_string()) {
        Some(v) => v,
        None => return Err(format!("Part type: {} does not exist.", ptype))
    };

    /* Filter out parts that have the same value for a specific info field */
    let parts = part_type.values().iter()
        .filter(|x| {
            match x.get_info(key) {
                Some(v) => *v == val.to_string(),
                None => false
            }
        })
        .map(|x| x.clone())
        .collect::<Vec<parts::Part>>();

    return Ok(parts);
}

/// Returns a vector of parts that have a specific lifecycle
pub fn get_prj_part_for_lifecycle(cache: &DataCache, prj: &prjs::PrjVersion, status: crate::lifecycle::Lifecycle ) -> Result<Vec<parts::Part>, String> {
    let items = get_all_parts_for_prjver(cache, prj);
    // let len = items.len();
    let mut parts: Vec<parts::Part> = vec![];
    for item in items.iter() {
        let part = match parts::Part::from_cache(&item, cache) {
            Some(p) => p,
            None => {
                println!("Missing part: {}:{}", item.type_field, item.ipn);
                return Err(format!("Missing part: {}:{}", item.type_field, item.ipn))
            }
        };
        if part.lifecycle == status {
            parts.push(part);
        }
    }

    return Ok(parts);
}

/// Search in project bom for specific part
pub fn is_part_in_prj_bom(cache: &DataCache, prjbom: &prjs::PrjBom, part: &parts::Part ) -> bool {
    let bom = match boms::BomVersion::from_cache(prjbom, cache) {
        Some(v) => v,
        None => return false
    };

    let ptype = part.ptype.clone();
    let ipn = part.ipn;

    let part_vec: Vec<&boms::Item> = bom.items.iter().filter(|x| {
        (x.type_field == ptype) && (x.ipn == ipn)
    }).collect();
    
    return part_vec.len() > 0;
}

/// Get all projects that contain a part. Only checks latest versions, may need
/// another function to check old versions too
pub fn get_all_prj_for_part(cache: &DataCache, part: &parts::Part ) -> Vec<prjs::Prj> {
    let mut found_prjs = vec![];
    for prj in cache.read().unwrap().prj.values().iter() {
        let mut found = false;
        if let Some(version) = prj.get_latest_ver() {
            /* Find if contained in boms */
            for bom in version.boms {
                if is_part_in_prj_bom(cache, &bom, part) {
                    found = true;
                    break;
                }
            }
        }
        if found {
            found_prjs.push(prj.clone());
        }
    }

    return found_prjs;
}


#[cfg(test)]
mod tests {
    use super::*;
    use crate::api;

    fn setup_cache() -> DataCache {
        let mock_config = api::config::mock_config();
        return DataCache::new(&mock_config, 10, 10, 10);
    }

    /// Helper: create a boms::Item referencing a part
    fn make_item(ptype: &str, ipn: i64, q: i64, line: i64) -> boms::Item {
        boms::Item {
            type_field: ptype.to_string(),
            ipn,
            q,
            line_number: line,
        }
    }

    /// Helper: create a Bom with one version containing the given items
    fn make_bom(ipn: i64, name: &str, project_ipn: i64, ver: &str, items: Vec<boms::Item>) -> boms::Bom {
        let mut bv = boms::BomVersion::new(ver);
        for item in items {
            bv.add_item(item);
        }
        let mut bom = boms::Bom::new(name, project_ipn, Some(vec![bv]));
        bom.ipn = ipn;
        bom
    }

    /// Helper: create a Prj with one version
    fn make_prj(ipn: i64, name: &str, ver: &str, bom_refs: Vec<prjs::PrjBom>, subprjs: Vec<prjs::Subprj>) -> prjs::Prj {
        let pv = prjs::PrjVersion::new(ver, "test", Some(bom_refs), Some(subprjs));
        prjs::Prj::new(ipn, name, "PN", Some(vec![pv]))
    }

    #[test]
    fn test_get_all_parts_flat() {
        let dc = setup_cache();
        let part = parts::mock_part();
        dc.write().unwrap().part_type.add_inner(&"opamp".to_string(), &100, &part);

        let bom = make_bom(10, "bom1", 1, "1.0", vec![
            make_item("opamp", 100, 5, 1),
            make_item("opamp", 100, 3, 2),
        ]);
        dc.write().unwrap().bom.add(&10_i64, &bom);

        let prj = make_prj(1, "flat_prj", "1.0",
            vec![prjs::PrjBom { ipn: 10, version: "1.0".to_string(), quantity: 1 }],
            vec![],
        );
        dc.write().unwrap().prj.add(&1_i64, &prj);

        let ver = prj.get_ver("1.0").unwrap();
        let items = get_all_parts_for_prjver(&dc, &ver);

        assert_eq!(items.len(), 1, "duplicate items should be merged");
        assert_eq!(items[0].q, 8, "quantities should be summed: 5 + 3 = 8");
    }

    #[test]
    fn test_get_all_parts_with_subproject() {
        let dc = setup_cache();
        let part = parts::mock_part();
        dc.write().unwrap().part_type.add_inner(&"opamp".to_string(), &100, &part);

        /* Subproject B has a BOM with item X (q=5) */
        let bom_b = make_bom(20, "bom_b", 2, "1.0", vec![
            make_item("opamp", 100, 5, 1),
        ]);
        dc.write().unwrap().bom.add(&20_i64, &bom_b);

        let prj_b = make_prj(2, "prj_b", "1.0",
            vec![prjs::PrjBom { ipn: 20, version: "1.0".to_string(), quantity: 1 }],
            vec![],
        );
        dc.write().unwrap().prj.add(&2_i64, &prj_b);

        /* Project A references B as subproject with q=2 */
        let prj_a = make_prj(1, "prj_a", "1.0",
            vec![],
            vec![prjs::Subprj { ipn: 2, version: "1.0".to_string(), q: 2 }],
        );
        dc.write().unwrap().prj.add(&1_i64, &prj_a);

        let ver = prj_a.get_ver("1.0").unwrap();
        let items = get_all_parts_for_prjver(&dc, &ver);

        assert_eq!(items.len(), 1);
        assert_eq!(items[0].q, 10, "5 * 2 = 10");
    }

    #[test]
    fn test_get_all_parts_nested_subprojects() {
        let dc = setup_cache();
        let part = parts::mock_part();
        dc.write().unwrap().part_type.add_inner(&"opamp".to_string(), &100, &part);

        /* B has a BOM with item X (q=5) */
        let bom_b = make_bom(30, "bom_b", 3, "1.0", vec![
            make_item("opamp", 100, 5, 1),
        ]);
        dc.write().unwrap().bom.add(&30_i64, &bom_b);

        let prj_b = make_prj(3, "prj_b", "1.0",
            vec![prjs::PrjBom { ipn: 30, version: "1.0".to_string(), quantity: 1 }],
            vec![],
        );
        dc.write().unwrap().prj.add(&3_i64, &prj_b);

        /* A references B (q=3) */
        let prj_a = make_prj(2, "prj_a", "1.0",
            vec![],
            vec![prjs::Subprj { ipn: 3, version: "1.0".to_string(), q: 3 }],
        );
        dc.write().unwrap().prj.add(&2_i64, &prj_a);

        /* Top references A (q=2) */
        let prj_top = make_prj(1, "prj_top", "1.0",
            vec![],
            vec![prjs::Subprj { ipn: 2, version: "1.0".to_string(), q: 2 }],
        );
        dc.write().unwrap().prj.add(&1_i64, &prj_top);

        let ver = prj_top.get_ver("1.0").unwrap();
        let items = get_all_parts_for_prjver(&dc, &ver);

        assert_eq!(items.len(), 1);
        assert_eq!(items[0].q, 30, "5 * 3 * 2 = 30");
    }

    #[test]
    fn test_get_all_parts_dedup() {
        let dc = setup_cache();
        let part = parts::mock_part();
        dc.write().unwrap().part_type.add_inner(&"opamp".to_string(), &100, &part);

        /* Two separate BOMs both containing opamp:100 */
        let bom1 = make_bom(10, "bom1", 1, "1.0", vec![
            make_item("opamp", 100, 4, 1),
        ]);
        let bom2 = make_bom(11, "bom2", 1, "1.0", vec![
            make_item("opamp", 100, 6, 1),
        ]);
        dc.write().unwrap().bom.add(&10_i64, &bom1);
        dc.write().unwrap().bom.add(&11_i64, &bom2);

        let prj = make_prj(1, "dedup_prj", "1.0",
            vec![
                prjs::PrjBom { ipn: 10, version: "1.0".to_string(), quantity: 1 },
                prjs::PrjBom { ipn: 11, version: "1.0".to_string(), quantity: 1 },
            ],
            vec![],
        );
        dc.write().unwrap().prj.add(&1_i64, &prj);

        let ver = prj.get_ver("1.0").unwrap();
        let items = get_all_parts_for_prjver(&dc, &ver);

        assert_eq!(items.len(), 1, "same part from two BOMs should be deduped");
        assert_eq!(items[0].q, 10, "4 + 6 = 10");
    }

    #[test]
    fn test_get_all_parts_subproject_and_own_bom() {
        let dc = setup_cache();
        let part = parts::mock_part();
        dc.write().unwrap().part_type.add_inner(&"opamp".to_string(), &100, &part);

        /* Subproject B has item X (q=3) */
        let bom_b = make_bom(20, "bom_b", 2, "1.0", vec![
            make_item("opamp", 100, 3, 1),
        ]);
        dc.write().unwrap().bom.add(&20_i64, &bom_b);

        let prj_b = make_prj(2, "prj_b", "1.0",
            vec![prjs::PrjBom { ipn: 20, version: "1.0".to_string(), quantity: 1 }],
            vec![],
        );
        dc.write().unwrap().prj.add(&2_i64, &prj_b);

        /* Top project has own BOM with item X (q=1) AND subproject B (q=2) */
        let bom_top = make_bom(10, "bom_top", 1, "1.0", vec![
            make_item("opamp", 100, 1, 1),
        ]);
        dc.write().unwrap().bom.add(&10_i64, &bom_top);

        let prj_top = make_prj(1, "prj_top", "1.0",
            vec![prjs::PrjBom { ipn: 10, version: "1.0".to_string(), quantity: 1 }],
            vec![prjs::Subprj { ipn: 2, version: "1.0".to_string(), q: 2 }],
        );
        dc.write().unwrap().prj.add(&1_i64, &prj_top);

        let ver = prj_top.get_ver("1.0").unwrap();
        let items = get_all_parts_for_prjver(&dc, &ver);

        assert_eq!(items.len(), 1, "same part should be deduped across own BOM and subproject");
        assert_eq!(items[0].q, 7, "1 + (3 * 2) = 7");
    }

    #[test]
    fn test_get_prj_cost_with_subproject() {
        let dc = setup_cache();
        let part = parts::mock_part();
        dc.write().unwrap().part_type.add_inner(&"opamp".to_string(), &100, &part);

        /* Subproject B has item (q=5) */
        let bom_b = make_bom(20, "bom_b", 2, "1.0", vec![
            make_item("opamp", 100, 5, 1),
        ]);
        dc.write().unwrap().bom.add(&20_i64, &bom_b);

        let prj_b = make_prj(2, "prj_b", "1.0",
            vec![prjs::PrjBom { ipn: 20, version: "1.0".to_string(), quantity: 1 }],
            vec![],
        );
        dc.write().unwrap().prj.add(&2_i64, &prj_b);

        /* Top references B (q=2) → total item q = 10 */
        let prj_top = make_prj(1, "prj_top", "1.0",
            vec![],
            vec![prjs::Subprj { ipn: 2, version: "1.0".to_string(), q: 2 }],
        );
        dc.write().unwrap().prj.add(&1_i64, &prj_top);

        let ver = prj_top.get_ver("1.0").unwrap();

        /* get_prj_cost with q=1: total_q = 10 * 1 = 10.
         * mock_part DigiKey price break at qty 10 = $0.263/ea.
         * calc_price_break(10) = 10 * 0.263 = 2.63 */
        let cost = get_prj_cost(&dc, &ver, 1).unwrap();
        assert!((cost - 2.63).abs() < 0.01, "cost should be ~2.63, got {}", cost);

        let opt_cost = get_prj_optimal_cost(&dc, &ver, 1).unwrap();
        assert!(opt_cost > 0.0, "optimal cost should be positive, got {}", opt_cost);
    }

    #[test]
    fn test_get_all_parts_filters_subproject_linked_bom_item() {
        let dc = setup_cache();
        let part = parts::mock_part();
        dc.write().unwrap().part_type.add_inner(&"opamp".to_string(), &100, &part);

        /* Subproject B has a BOM with part (q=3) */
        let bom_b = make_bom(20, "bom_b", 2, "1.0", vec![
            make_item("opamp", 100, 3, 1),
        ]);
        dc.write().unwrap().bom.add(&20_i64, &bom_b);

        let prj_b = make_prj(2, "prj_b", "1.0",
            vec![prjs::PrjBom { ipn: 20, version: "1.0".to_string(), quantity: 1 }],
            vec![],
        );
        dc.write().unwrap().prj.add(&2_i64, &prj_b);

        /* Auto-created part for project B (prj_ipn = 2) */
        let mut prj_part = parts::Part::new(500, 0, crate::lifecycle::Lifecycle::Production, "assembly".to_string(), "Acme".to_string(), "PRJ-B".to_string());
        prj_part.prj_ipn = Some(2);
        prj_part.prj_version = Some("1.0".to_string());
        dc.write().unwrap().part_type.add_inner(&"assembly".to_string(), &500, &prj_part);

        /* Top project has subprj B (q=2) AND a BOM item for B's auto-created part (q=1) */
        let bom_top = make_bom(10, "bom_top", 1, "1.0", vec![
            make_item("assembly", 500, 1, 1),
        ]);
        dc.write().unwrap().bom.add(&10_i64, &bom_top);

        let prj_top = make_prj(1, "prj_top", "1.0",
            vec![prjs::PrjBom { ipn: 10, version: "1.0".to_string(), quantity: 1 }],
            vec![prjs::Subprj { ipn: 2, version: "1.0".to_string(), q: 2 }],
        );
        dc.write().unwrap().prj.add(&1_i64, &prj_top);

        let ver = prj_top.get_ver("1.0").unwrap();
        let items = get_all_parts_for_prjver(&dc, &ver);

        /* The auto-created part (assembly:500) should be filtered out.
         * Only the expanded subproject items should remain: opamp:100 with q = 3 * 2 = 6 */
        assert_eq!(items.len(), 1, "only the expanded subproject part should remain");
        assert_eq!(items[0].type_field, "opamp");
        assert_eq!(items[0].ipn, 100);
        assert_eq!(items[0].q, 6, "3 * 2 = 6 from subproject expansion");
    }

    #[test]
    fn test_get_composite_bom_for_prjver() {
        let dc = setup_cache();
        let part = parts::mock_part();
        dc.write().unwrap().part_type.add_inner(&"opamp".to_string(), &100, &part);

        let bom_b = make_bom(20, "bom_b", 2, "1.0", vec![
            make_item("opamp", 100, 5, 1),
        ]);
        dc.write().unwrap().bom.add(&20_i64, &bom_b);

        let prj_b = make_prj(2, "prj_b", "1.0",
            vec![prjs::PrjBom { ipn: 20, version: "1.0".to_string(), quantity: 1 }],
            vec![],
        );
        dc.write().unwrap().prj.add(&2_i64, &prj_b);

        let prj_top = make_prj(1, "prj_top", "1.0",
            vec![],
            vec![prjs::Subprj { ipn: 2, version: "1.0".to_string(), q: 2 }],
        );
        dc.write().unwrap().prj.add(&1_i64, &prj_top);

        let ver = prj_top.get_ver("1.0").unwrap();
        let composite = get_composite_bom_for_prjver(&dc, &ver);

        assert_eq!(composite.name, "Composite");
        assert_eq!(composite.versions.len(), 1);
        assert_eq!(composite.versions[0].version, "composite");
        assert_eq!(composite.versions[0].items.len(), 1);
        assert_eq!(composite.versions[0].items[0].ipn, 100);
        assert_eq!(composite.versions[0].items[0].q, 10, "5 * 2 = 10");
    }
}
