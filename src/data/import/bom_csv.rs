// use serde::{Serialize, Deserialize};
// use rust_decimal::prelude::*;
// use csv;
use super::*;

use crate::{boms, data::{RemoteConnection, search::FuzzySearch, DataCache}}; //, cache::RemoteInner}, parts};


/// Parse csv line into bom item line
fn parse_fields(cache: &DataCache, line_src: CsvLine) -> Result<boms::Item, String> {

    /* Required fields */
    let mut mfg: String = "".into();
    let mut mpn: String = "".into();
    let mut ptype: String = "".into();
    let mut quantity: i64 = 0;
    let mut line = line_src.clone();


    for (key, value) in line.clone().into_iter() {
        match key.as_str() {
            "MFG" => {
                mfg = value;
                line.remove(&key);
            },
            "MPN" => {
                mpn = value;
                line.remove(&key);
            },
            "Type" => {
                ptype = value;
                line.remove(&key);
            },
            "Quantity" => {
                quantity = match value.parse() {
                    Ok(v) => v,
                    Err(e) => return Err(format!("Error: {}", e))
                };
                line.remove(&key);
            },
            _ => {}
        }
    }

    if mfg == "" {
        return Err("Missing Manufacturer Name".to_string())
    } 
    if mpn == "" {
        return Err("Missing Manufacturer Part Number".to_string())
    }
    if ptype == "" {
        return Err("Missing Part Type".to_string())
    }  
    if quantity == 0 {
        return Err("Quantity set to zero".to_string())
    }


    /* Fields have been filled out, can continue */

    let read_lock = cache.read().unwrap();

    /* Determine if part type exists */
    if !read_lock.part_type.exists(&ptype) {
        return Err(format!("Part type {} does not exist", ptype))
    }

    /* Check that part exists */
    let ipn = match read_lock.part_type.find_ipn_from_mpn(&ptype, &mpn) {
        Some(v) => v,
        // None => return Err(format!("Could not find part with part type, MPN: {} | {}", ptype, mpn))
        None => panic!("Could not find part with part type, MPN: {} | {}", ptype, mpn)
    };

    Ok(
        boms::Item {
            type_field: ptype,
            ipn: ipn,
            q: quantity,
            line_number: 0,
        }
    )
    
}


/// Create new bom from CSV import
/// Rquires name and version to be specified
pub fn import_csv_bom(cache: &mut DataCache, name: &str, version: &str, file: &str, project_ipn: i64) -> Result<i64, String> {

    let lines = super::csv_to_hash(file);
    let mut bom_version = boms::BomVersion::new(version);

    for line in lines.into_iter() {
        let item = match parse_fields(&cache, line) {
            Ok(v) => v,
            Err(e) => return Err(e)
        };

        bom_version.add_item(item);

    }

    let bom_search = cache.read().unwrap().bom.search(name);
    let bom;
    let ipn;
    if bom_search.len() == 1 {
        /* BOM was found */
        bom = bom_search[0].clone();
        ipn = bom.ipn;
    }
    else if bom_search.len() == 0 {
        /* BOM wasn't found, can create new one */
        bom = boms::Bom::new(name, project_ipn, Some(vec![bom_version]));
        ipn = 0;
    }
    else {
        /* Too many choices, return error */
        return Err(format!("Cannot find the correct bom for name: {}", name))
    }

    let config = cache.read().unwrap().config.clone();
    let token = match cache.read().unwrap().token.clone() {
        Some(t) => t,
        None => return Err("Not logged in".to_string())
    };

    /* Add to cache */
    let mut write_lock = cache.write().unwrap();
    match write_lock.bom.add_remote(&config, &token, &ipn, &bom) {
        Some(v) => return Ok(v),
        None => return Err("Could not add bom to cache".to_string())
    }
}

/// Add new BOM version to existing BOM
pub fn import_csv_bom_version(cache: &mut DataCache, name: &str, version: &str, file: &str) -> Result<(), String> {
    /* Get bom from name */
    let bom_search = cache.read().unwrap().bom.search(name);
    
    if bom_search.len() != 1 {
        return Err("Issue with finding specific bom to add version to".to_string())
    }

    let ipn = bom_search[0].ipn;

    let lines = super::csv_to_hash(file);
    let mut bom_version = boms::BomVersion::new(version);

    for line in lines.into_iter() {
        let item = match parse_fields(&cache, line) {
            Ok(v) => v,
            Err(e) => return Err(e)
        };

        bom_version.add_item(item);

    }

    let config = cache.read().unwrap().config.clone();
    let token = match cache.read().unwrap().token.clone() {
        Some(t) => t,
        None => return Err("Not logged in".to_string())
    };
    let mut write_lock = cache.write().unwrap();
    /* Add to cache */
    if write_lock.bom.add_version_remote(&config, &token, &ipn, &bom_version) {
        return Ok(())
    }
    else {
        return Err("Could not add bom to cache".to_string())
    }

}
