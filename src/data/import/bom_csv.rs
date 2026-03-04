// use serde::{Serialize, Deserialize};
// use rust_decimal::prelude::*;
// use csv;
use super::*;

use crate::{boms, data::{RemoteConnection, search::FuzzySearch, DataCache}}; //, cache::RemoteInner}, parts};


/// Raw CSV line data — no cache interaction, no IPN resolution.
/// Used by the wizard UI to populate form fields for user editing before save.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub struct BomCsvLine {
    pub line_number: i64,
    pub mfg: String,
    pub mpn: String,
    pub ptype: String,
    pub quantity: i64,
}

/// Parse a CSV file into raw BomCsvLine entries.
/// Skips DNP lines. Does NOT access DataCache or resolve IPNs.
pub fn parse_csv_bom_lines(file: &str) -> Result<Vec<BomCsvLine>, String> {
    let lines = super::csv_to_hash(file)?;
    let mut result: Vec<BomCsvLine> = Vec::new();

    for (idx, line_src) in lines.into_iter().enumerate() {
        let mut mfg: String = "".into();
        let mut mpn: String = "".into();
        let mut ptype: String = "".into();
        let mut quantity: i64 = 0;
        let mut dnp: bool = false;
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
                        Err(e) => return Err(format!("CSV line {}: bad quantity: {}", idx + 1, e))
                    };
                    line.remove(&key);
                },
                "DNP" => {
                    if value == "DNP" {
                        dnp = true;
                    }
                    line.remove(&key);
                },
                _ => {}
            }
        }

        /* Skip DNP parts */
        if dnp {
            continue;
        }

        if mfg == "" {
            return Err(format!("CSV line {}: Missing Manufacturer Name", idx + 1))
        }
        if mpn == "" {
            return Err(format!("CSV line {}: Missing Manufacturer Part Number", idx + 1))
        }
        if ptype == "" {
            return Err(format!("CSV line {}: Missing Part Type", idx + 1))
        }

        result.push(BomCsvLine {
            line_number: (idx + 1) as i64,
            mfg,
            mpn,
            ptype,
            quantity,
        });
    }

    Ok(result)
}


/// Parse csv line into bom item line
fn parse_fields(cache: &DataCache, line_src: CsvLine) -> Result<boms::Item, String> {

    /* Required fields */
    let mut mfg: String = "".into();
    let mut mpn: String = "".into();
    let mut ptype: String = "".into();
    let mut quantity: i64 = 0;
    let mut dnp: bool = false;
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
            "DNP" => {
                if value == "DNP" {
                    dnp = true;
                }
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
    /* DNP part, skip */
    if dnp {
        return Ok(
            boms::Item {
                type_field: ptype,
                ipn: 0,
                q: 0,
                line_number: 0,
            }
        )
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
        None => return Err(format!("Could not find part with part type, MPN: {} | {}", ptype, mpn))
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

    let lines = super::csv_to_hash(file)?;
    let mut bom_version = boms::BomVersion::new(version);
    let mut seen = std::collections::BTreeSet::new();

    for (idx, line) in lines.into_iter().enumerate() {
        let mut item = match parse_fields(&cache, line) {
            Ok(v) => v,
            Err(e) => return Err(e)
        };

        /* Skip DNP parts */
        if item.q == 0 {
            continue;
        }

        let key = (item.type_field.clone(), item.ipn);
        if !seen.insert(key.clone()) {
            return Err(format!("Duplicate part in CSV line {}: {} | IPN {}", idx + 1, key.0, key.1));
        }

        item.line_number = (idx + 1) as i64;
        bom_version.add_item(item);

    }

    let bom_search = cache.read().unwrap().bom.search(name);
    let new_ipn;

    if bom_search.len() == 1 {
        /* BOM was found, use existing IPN */
        new_ipn = bom_search[0].ipn;
    }
    else if bom_search.len() == 0 {
        /* BOM wasn't found, create shell first (without version) */
        let bom = boms::Bom::new(name, project_ipn, None);

        let client = cache.client();
        let config = cache.read().unwrap().config.clone();
        let token = match cache.read().unwrap().token.clone() {
            Some(t) => t,
            None => return Err("Not logged in".to_string())
        };

        new_ipn = match cache.write().unwrap().bom.add_remote(client, &config, &token, &0, &bom) {
            Some(v) => v,
            None => return Err("Could not add bom to cache".to_string())
        };
    }
    else {
        /* Too many choices, return error */
        return Err(format!("Cannot find the correct bom for name: {}", name))
    }

    /* Send the version with items to the server */
    let client = cache.client();
    let config = cache.read().unwrap().config.clone();
    let token = match cache.read().unwrap().token.clone() {
        Some(t) => t,
        None => return Err("Not logged in".to_string())
    };

    match cache.write().unwrap().bom.add_version_remote(client, &config, &token, &new_ipn, &bom_version) {
        Ok(false) => return Err("Could not update local cache after adding bom version".to_string()),
        Err(e) => return Err(e),
        _ => {}
    }

    Ok(new_ipn)
}

/// Add new BOM version to existing BOM
pub fn import_csv_bom_version(cache: &mut DataCache, name: &str, version: &str, file: &str) -> Result<(), String> {
    /* Get bom from name */
    let bom_search = cache.read().unwrap().bom.search(name);
    
    if bom_search.len() != 1 {
        return Err("Issue with finding specific bom to add version to".to_string())
    }

    let ipn = bom_search[0].ipn;

    let lines = super::csv_to_hash(file)?;
    let mut bom_version = boms::BomVersion::new(version);
    let mut seen = std::collections::BTreeSet::new();

    for (idx, line) in lines.into_iter().enumerate() {
        let mut item = match parse_fields(&cache, line) {
            Ok(v) => v,
            Err(e) => return Err(e)
        };

        /* Skip DNP parts */
        if item.q == 0 {
            continue;
        }

        let key = (item.type_field.clone(), item.ipn);
        if !seen.insert(key.clone()) {
            return Err(format!("Duplicate part in CSV line {}: {} | IPN {}", idx + 1, key.0, key.1));
        }

        item.line_number = (idx + 1) as i64;
        bom_version.add_item(item);

    }

    let client = cache.client();
    let config = cache.read().unwrap().config.clone();
    let token = match cache.read().unwrap().token.clone() {
        Some(t) => t,
        None => return Err("Not logged in".to_string())
    };
    let mut write_lock = cache.write().unwrap();
    /* Add to cache */
    match write_lock.bom.add_version_remote(client, &config, &token, &ipn, &bom_version) {
        Ok(true) => return Ok(()),
        Ok(false) => return Err("Could not update local cache after adding bom version".to_string()),
        Err(e) => return Err(e),
    }

}


#[cfg(test)]
mod tests {
    use super::*;

    fn fixture(name: &str) -> String {
        let manifest_dir = env!("CARGO_MANIFEST_DIR");
        format!("{}/tests/fixtures/{}", manifest_dir, name)
    }

    #[test]
    fn test_parse_csv_bom_lines_basic() {
        let result = parse_csv_bom_lines(&fixture("bom_basic.csv")).unwrap();

        assert_eq!(result.len(), 2);
        assert_eq!(result[0].line_number, 1);
        assert_eq!(result[0].mfg, "Acme");
        assert_eq!(result[0].mpn, "R100K");
        assert_eq!(result[0].ptype, "resistor");
        assert_eq!(result[0].quantity, 10);
        assert_eq!(result[1].line_number, 2);
        assert_eq!(result[1].mfg, "Texas Instruments");
        assert_eq!(result[1].mpn, "LM358");
        assert_eq!(result[1].ptype, "opamp");
        assert_eq!(result[1].quantity, 5);
    }

    #[test]
    fn test_parse_csv_bom_lines_skips_dnp() {
        let result = parse_csv_bom_lines(&fixture("bom_with_dnp.csv")).unwrap();

        assert_eq!(result.len(), 2);
        assert_eq!(result[0].mpn, "R100K");
        assert_eq!(result[1].mpn, "LM358");
        /* Line numbers reflect original CSV position, skipped DNP line leaves gap */
        assert_eq!(result[0].line_number, 1);
        assert_eq!(result[1].line_number, 3);
    }

    #[test]
    fn test_parse_csv_bom_lines_missing_fields() {
        let result = parse_csv_bom_lines(&fixture("bom_missing_type.csv"));

        assert!(result.is_err());
        assert!(result.unwrap_err().contains("Missing Part Type"));
    }

    #[test]
    fn test_parse_csv_bom_lines_bad_quantity() {
        let result = parse_csv_bom_lines(&fixture("bom_bad_quantity.csv"));

        assert!(result.is_err());
        assert!(result.unwrap_err().contains("bad quantity"));
    }

    #[test]
    fn test_parse_csv_bom_lines_empty() {
        let result = parse_csv_bom_lines(&fixture("bom_empty.csv")).unwrap();

        assert_eq!(result.len(), 0);
    }

    #[test]
    fn test_parse_csv_bom_lines_bad_file() {
        let result = parse_csv_bom_lines("/nonexistent/file.csv");

        assert!(result.is_err());
        assert!(result.unwrap_err().contains("Failed to open CSV file"));
    }
}
