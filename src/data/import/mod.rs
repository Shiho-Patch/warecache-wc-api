use serde::{Serialize, Deserialize};
use std::{collections::HashMap, str::FromStr};

pub mod part_csv;
pub mod bom_csv;
pub mod ffi;

/// Create csv line into hashmap
pub type CsvLine = HashMap<String, String>;
// pub struct CsvLine(HashMap<String, String>);

pub fn csv_to_hash(file: &str) -> Vec<CsvLine> {
    let mut lines: Vec<CsvLine> = vec![];
    let mut reader = csv::Reader::from_path(file).unwrap();
    for result in reader.deserialize() {
        let line: CsvLine = result.unwrap();
        lines.push(line);
    }
    return lines;
}

// pub trait CsvImport {
//     fn import(cache: &mut DataCache, ptype: &str, file: &str) -> Self;
// }
