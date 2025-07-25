#![allow(unused_parens)]
#![allow(unused_braces)]

pub mod ffi;
use crate::data::search::FuzzySearch;
use std::time::SystemTime;
use serde::{Serialize, Deserialize};
use serde_json;

//#[repr(C)]
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Bom {
    pub name: String,
    pub ipn: u64,
    pub time_created: u64,
    pub time_mod: u64,
    pub versions: Vec<BomVersion>,
}

/// cbindgen:rename="BomVersion"
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[serde(rename = "BomVersion")]
pub struct BomVersion {
    pub version: String,
    pub time_created: u64,
    pub items: Vec<Item>,
}

#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Item {
    #[serde(rename = "type")]
    pub type_field: String,
    pub ipn: u64,
    pub q: u64,
}

impl BomVersion {
    pub fn new( ver: &str ) -> Self {
        let current_time = SystemTime::now().duration_since(SystemTime::UNIX_EPOCH).unwrap().as_secs();

        Self {
            version: ver.to_string(),
            items: Vec::new(),
            time_created: current_time,
        }
    }

    pub fn init( &mut self, items: &mut [Item] ) {
        self.items = items.to_vec();
    }

    pub fn add_item( &mut self, item: Item ) {
        self.items.push(item);
    }

    pub fn edit_item( &mut self, item: Item ) {
        for i in &mut self.items {
            if ( i.ipn == item.ipn) {
                i.ipn = item.ipn;
                i.q = item.q;
                i.type_field = item.type_field.clone();
            }
        }
    }

    pub fn rm_item( &mut self, ptype: &str, ipn: u64) {
        self.items.retain( |x| (x.ipn != ipn)&&(x.type_field != ptype) );
    }

    pub fn get_total_items( &self ) -> usize {
        return self.items.len();
    }

    /* Get the item at specified index */
    pub fn get_item_from_idx( &self, idx: usize ) -> Item {
        return self.items[idx].clone();
    }

    /* Get item from ipn */
    pub fn get_item_from_ipn( &self, ipn: u64 ) -> Item {
        return self.items.iter().find( |v| v.ipn == ipn).unwrap().clone();
    }

}

impl Bom {
    pub fn from_json( s: &String) -> Result<Bom, String> {
        let root: Vec<Bom> = match serde_json::from_str( s ){
            Ok(v) => v,
            Err(e) =>{
                return Err(e.to_string());
            }
        };
        let b: Bom = root[0].clone();
        return Ok(b);
    }
    pub fn to_json(self: &Bom) -> String {
        let mut vector:Vec<Bom> = Vec::new();
        vector.push(self.clone());
        return serde_json::to_string( &vector ).unwrap();
    }

    pub fn new( ipn: u64, name: &str, vers: Option<Vec<BomVersion>> ) -> Self {
        let current_time = SystemTime::now().duration_since(SystemTime::UNIX_EPOCH).unwrap().as_secs();

        match vers {
            Some(v) => {
                Self {
                    ipn: ipn,
                    time_created: current_time,
                    time_mod: current_time,
                    name: name.to_string(),
                    versions: v.clone()
                }
            },
            None => {
                Self {
                    ipn: ipn,
                    time_created: current_time,
                    time_mod: current_time,
                    name: name.to_string(),
                    versions: Vec::new()
                }
            }
        }
    }

    pub fn add_ver( self: &mut Self, ver: BomVersion ) {
        let current_time = SystemTime::now().duration_since(SystemTime::UNIX_EPOCH).unwrap().as_secs();

        /* Update the modified time */
        self.time_mod = current_time;
        self.versions.push( ver );
    }

    pub fn add_mult_ver( self: &mut Self, vers: &mut Vec<BomVersion>) {
        let current_time = SystemTime::now().duration_since(SystemTime::UNIX_EPOCH).unwrap().as_secs();

        /* Update the modified time */
        self.time_mod = current_time;
        self.versions.append( vers );
    }

    pub fn rm_ver( self: &mut Self, ver: &str) {
        let current_time = SystemTime::now().duration_since(SystemTime::UNIX_EPOCH).unwrap().as_secs();

        /* Update the modified time */
        self.time_mod = current_time;
        self.versions.retain( |x| x.version != ver );
    }

    pub fn get_ver( self: &Self, ver: &str) -> Option<BomVersion> {
        self.versions.iter().find( |v| v.version == ver).cloned()
    }

    pub fn get_ver_mut( self: &mut Self, ver: &str) -> Option<&mut BomVersion> {
        self.versions.iter_mut().find( |v| v.version == ver)
    }

    pub fn get_latest_ver( self: &mut Self ) -> Option<BomVersion> {
        match self.versions.iter().max_by_key(|v| v.time_created ) {
            Some(v) => Some(v.clone()),
            None => None
        }
    }

    pub fn get_latest_ver_name( self: &mut Self ) -> Option<String> {
        match self.versions.iter().max_by_key(|v| v.time_created ) {
            Some(v) => Some(v.version.clone()),
            None => None
        }
    }

    pub fn get_version_names( self: &Self ) -> Option<Vec<String>> {
        let version_names: Vec<String> = self.versions.iter().map(|v| v.version.clone() ).collect();
        if version_names.len() == 0 {
            return None;
        }
        else {
            return Some(version_names);
        }
    }

}

pub fn mock_bom() -> Bom {
    let item = Item {
        ipn: 8673,
        type_field: String::from("Opamp"),
        q: 30
    };
    let mut version = BomVersion::new("Electrical");
    version.add_item(item);
    Bom::new(12345, "Electrical", Some(vec![version]))
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct NewBom {
    pub name: String,
    pub versions: Vec<BomVersion>,
}

impl From<NewBom> for Bom {
    fn from(b: NewBom) -> Self {
        if ( b.versions.len() > 0 ){
            Bom::new( 0, &b.name, Some(b.versions) )
        }
        else {
            Bom::new( 0, &b.name, None )
        }
    }
}

impl Into<NewBom> for Bom {
    fn into(self) -> NewBom {
        NewBom {
            name: self.name,
            versions: self.versions
        }
    }
}

struct SearchBomVersion<'a>(&'a str);

impl<'a> From<&'a str> for SearchBomVersion<'a> {
    fn from(value: &'a str) -> Self {
        SearchBomVersion {
            0: &value
        }
    }
}

impl<'a> Into<&'a str> for SearchBomVersion<'a> {
    fn into(self) -> &'a str {
        self.0
    }
}

/// Search for bom version inside bom
impl FuzzySearch<SearchBomVersion<'_>, BomVersion> for Bom {
    fn search( self: &Self, query: &SearchBomVersion ) -> Vec<BomVersion> {
        self.versions.iter()
            .filter(|x| x.version.contains(&query.0) )
            .map(|x| x.clone())
            .collect::<Vec<BomVersion>>()
    }
}
