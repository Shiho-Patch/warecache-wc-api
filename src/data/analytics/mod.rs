#![allow(unused_imports)]

use super::*;
use crate::{sensors, containers, parts, prjs, boms};
use rust_decimal::prelude::*;

pub mod ffi;
pub mod data_conversion;
pub use data_conversion::*;

pub fn get_all_parts_for_prjver(cache: &DataCache, prj: &prjs::PrjVersion) -> Vec<boms::Item> {

    let mut total_items: Vec<boms::Item> = vec![];

    for subprj in prj.subprjs.clone().into_iter() {
        let subprj_q = subprj.q;
        let p = match prjs::PrjVersion::from_cache(&subprj, cache) {
            Some(v) => v,
            None => return vec![]
        };

        if p.subprjs.len() > 0 {
            total_items.extend(get_all_parts_for_prjver(cache, &p));
        }

        /* Get boms from subproject */
        // let mut boms: Vec<boms::BomVersion> = vec![];

        let sp_bvec = boms::BomVersion::from_cache_vec(&p.boms, cache);
        for b in sp_bvec.into_iter() {
            let mut adjusted_bom = b.clone();
            for item in adjusted_bom.items.iter_mut() {
                item.q *= subprj_q;
            }
            // boms.push(adjusted_bom);
            total_items.extend(b.items);
        }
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
        for p in duplicates.into_iter() {
            q += p.q;
        }
        item.q = q;
    }


    return items;
}

/// Returns a vector of parts that have insufficient quantities, with the difference in amount that is required to fulfil the amount to make
pub fn get_prj_insufficient_stock(cache: &DataCache, prj: &prjs::PrjVersion, q: u64) -> Result<Vec<(parts::Part, u64)>, String> {
    let items = get_all_parts_for_prjver(cache, prj);
    let mut insufficient_parts: Vec<(parts::Part, u64)> = vec![];
    for item in items.into_iter() {
        let part = match parts::Part::from_cache(&item, cache) {
            Some(p) => p,
            None => return Err(format!("Missing part: {}:{}", item.type_field, item.ipn))
        };
        let part_quantity = match cache.get_part_all_sensor_quantity(&part.ptype, part.ipn) {
            Some(v) => v,
            None => return Err(format!("Could not get quantity for part: {}:{}", &part.ptype, &part.ipn))
        };
        if part_quantity < (item.q * q) {
            let to_order = (item.q * q)  - part_quantity;
            insufficient_parts.push((part, to_order));
        }
    }

    return Ok(insufficient_parts);
}

/// Determine the total cost of a project, with optimal values from distributors. Quantity is multiple
/// of projects to order
pub fn get_prj_optimal_cost(cache: &DataCache, prj: &prjs::PrjVersion, q: u64) -> Result<f64, String> {
    let items = get_all_parts_for_prjver(cache, prj);
    let mut total_cost = Decimal::from(0);
    for item in items.into_iter() {
        let part = match parts::Part::from_cache(&item, cache) {
            Some(p) => p,
            None => return Err(format!("Missing part: {}:{}", item.type_field, item.ipn))
        };
        let total_q = item.q * q;

        let cost = match part.get_best_pb(total_q) {
            Some(v) => match Decimal::from_f64(v){
                Some(x) => x,
                None => return Err(format!("Could not convert float to decimal type: {}", v))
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