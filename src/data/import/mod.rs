// use serde::{Serialize, Deserialize};
use std::{collections::HashMap};

pub mod part_csv;
pub mod bom_csv;
pub mod ffi;

/// Create csv line into hashmap
pub type CsvLine = HashMap<String, String>;
// pub struct CsvLine(HashMap<String, String>);

pub fn csv_to_hash(file: &str) -> Result<Vec<CsvLine>, String> {
    let mut lines: Vec<CsvLine> = vec![];
    let mut reader = csv::Reader::from_path(file)
        .map_err(|e| format!("Failed to open CSV file '{}': {}", file, e))?;
    for result in reader.deserialize() {
        let line: CsvLine = result
            .map_err(|e| format!("Failed to parse CSV line: {}", e))?;
        lines.push(line);
    }
    return Ok(lines);
}

// pub trait CsvImport {
//     fn import(cache: &mut DataCache, ptype: &str, file: &str) -> Self;
// }
