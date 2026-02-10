#![allow(unused_imports)]

use super::*;
use crate::{sensors, containers, parts, prjs, boms};
use rust_decimal::prelude::*;
use std::{collections::BTreeSet, iter::FromIterator};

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

        if p.subprjs.len() > 0 {
            total_items.extend(get_all_parts_for_prjver(cache, &p));
        }

        /* Get boms from subproject */
        let sp_bvec = boms::BomVersion::from_cache_vec(&p.boms, cache);
        for b in sp_bvec.iter() {
            let mut adjusted_bom = b.clone();
            for item in adjusted_bom.items.iter_mut() {
                item.q *= subprj_q as i64;
            }
            // boms.push(adjusted_bom);
            total_items.extend(adjusted_bom.items);
        }
    }

    /* Add BOMs from this project too */
    let prj_bvec = boms::BomVersion::from_cache_vec(&prj.boms, cache);
    for b in prj_bvec.into_iter() {
        total_items.extend(b.items);
    }

    /* Combine duplicates */
    let mut items: Vec<boms::Item> = total_items.clone();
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


// #[cfg(test)]
// mod tests{
//     use super::*;

//     fn setup_cache() -> DataCache {
//         let mock_config = api::config::mock_config();
//         let maxprjs = 10;
//         let maxboms = 10;
//         let maxptypes = 10;
//         return DataCache::new(mock_config, maxprjs, maxboms, maxptypes);
//     }


//     #[test]
//     fn test_get_all_parts_for_prj(){

//         /* Setup data cache */
//         let mut dc = setup_cache();


//         /* Create mock parts */
//         let part = parts::mock_part();

//     }

// }
