#![allow(unused_parens)]
#![allow(unused_braces)]

pub mod ffi;

use std:: time::SystemTime;
use serde::{Serialize, Deserialize};
use serde_json;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Bom {
    pub name: String,
    pub ipn: u64,
    pub time_created: u64,
    pub time_mod: u64,
    pub versions: Vec<Version>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[serde(rename = "BomVersion")]
pub struct Version {
    pub version: String,
    pub time_created: u64,
    pub items: Vec<Item>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Item {
    #[serde(rename = "type")]
    pub type_field: String,
    pub ipn: u64,
    pub q: u64,
}

impl Version {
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

    pub fn rm_item( &mut self, ipn: u64) {
        self.items.retain( |x| x.ipn != ipn );        
    }

}

impl Bom {
    pub fn from_json( s: &String) -> Bom {
        let root: Vec<Bom> = serde_json::from_str( s ).unwrap();
        let b: Bom = root[0].clone();
        return b;
    }
    pub fn to_json(self: &Bom) -> String {
        return serde_json::to_string( &self ).unwrap();
    }

    pub fn new( ipn: u64, name: &str, vers: Option<Vec<Version>> ) -> Self {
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

    pub fn add_ver( mut self, ver: Version ) -> Self {
        let current_time = SystemTime::now().duration_since(SystemTime::UNIX_EPOCH).unwrap().as_secs();

        /* Update the modified time */
        self.time_mod = current_time;
        self.versions.push( ver );
        self
    }

    pub fn add_mult_ver( mut self, vers: &mut Vec<Version>) -> Self {
        let current_time = SystemTime::now().duration_since(SystemTime::UNIX_EPOCH).unwrap().as_secs();

        /* Update the modified time */
        self.time_mod = current_time;
        self.versions.append( vers );
        self
    }

    pub fn rm_ver( mut self, ver: &str) ->  Self {
        let current_time = SystemTime::now().duration_since(SystemTime::UNIX_EPOCH).unwrap().as_secs();

        /* Update the modified time */
        self.time_mod = current_time;
        self.versions.retain( |x| x.version != ver );   
        self     
    }

}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct NewBom {
    pub name: String,
    pub versions: Vec<Version>,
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