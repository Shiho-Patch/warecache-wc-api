// use serde::{Serialize, Deserialize};
use rust_decimal::prelude::*;
use super::*;
// use csv;


use crate::{data::{cache::RemoteInner, DataCache}, parts};


fn parse_fields(ptype: &str, line_src: CsvLine) -> Result<parts::Part, String> {
    let mut status  = crate::lifecycle::Lifecycle::Unknown;
    let mut mfg: String = "".into();
    let mut mpn: String = "".into();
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
            "Lifecycle" => {
                status = value.into();
                line.remove(&key);
            },
            _ => {}
        }
    }
    let mut part = parts::Part::new(0, 0, status, ptype.to_string(), mfg, mpn);

    /* Add distributor information */
    for (key, value) in line.clone().into_iter().filter(|x| x.0.ends_with(":PN") ) {
        let key_split: Vec<&str> = key.split(':').collect();
        let dist_name = key_split[0];
        let dist = parts::DistPart::new(dist_name, &value);
        part.add_dist(dist_name, dist);
        line.remove(&key);
    }

    /* Add remaining information */
    for (key, value) in line.into_iter() {
        let key_split: Vec<&str> = key.split(':').collect();

        if value.len() > 1 {
            if key_split.len() == 3 && key_split[1] == "Cost" {
                let dist_name = key_split[0];
                let q = key_split[2].parse().unwrap();
                if value[1..] != "".to_string() {
                    let price = Decimal::from_str(&value[1..]).unwrap().to_f64().unwrap();
                    part.add_dist_price(dist_name, price, q );
                }
            }
            else if key_split.len() == 1 {
                /* Add info field */
                if value != "".to_string() {
                    part.add_info(&key, &value);
                }
            }
        }
    }
    return Ok(part);
}

/// Import parts of specific type to database
pub fn import_csv_parts(cache: &mut DataCache, ptype: &str, file: &str) -> Result<Vec<i64>, String> {
    let mut ipns = vec![];
    /* Check that part type exists */
    let ptype_string: String = ptype.to_string();
    if !cache.read().unwrap().part_type.exists(&ptype_string) {
        let _ = cache.write().unwrap().part_type.new_ptype(ptype, Vec::new(), None);
    }

    let lines = super::csv_to_hash(file)?;

    let client = cache.client();
    let config = cache.read().unwrap().config.clone();
    let token = match cache.read().unwrap().token.clone() {
        Some(t) => t,
        None => return Err("Not logged in".to_string())
    };
    let mut write_lock = cache.write().unwrap();
    for line in lines.into_iter() {
        let p = parse_fields(ptype, line).unwrap();
        /* Check if part exists in database */
        match write_lock.part_type.find_ipn_from_mpn(ptype, &p.mpn) {
            Some(_) => {},
            None => {
                let ipn = match write_lock.part_type.add_remote_inner(client, &config, &token, &ptype_string, &p.ipn, &p) {
                    Some(v) => v,
                    None => {
                        return Err(format!("Could not add part to database: {}:{}", ptype, p.mpn ));
                    }
                };
                ipns.push(ipn);
            }
        };
    }
    return Ok(ipns);
}
