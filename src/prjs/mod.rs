#![allow(unused_parens)]
#![allow(unused_braces)]

pub mod ffi;

use std::hash::Hash;
use std::fmt::Display;
use std:: time::SystemTime;
use chrono::{TimeZone, Utc};
use serde::{Serialize, Deserialize};
use serde_json;

#[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Prj {
    pub name: String,
    pub ipn: u64,
    pub pn: String,
    pub time_created: u64,
    pub time_mod: u64,
    pub versions: Vec<PrjVersion>,
}

impl Display for Prj {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let fmt_time_created = Utc.timestamp_opt( self.time_created as i64, 0).unwrap().to_rfc2822();
        let fmt_time_mod = Utc.timestamp_opt( self.time_mod as i64, 0).unwrap().to_rfc2822();

        
        write!( f, "{{ ipn: {}, name: {}, pn: {}, time created: {}, time modified: {}, versions:[", &self.ipn, &self.name, &self.pn, fmt_time_created, fmt_time_mod )?;
        for ver in &self.versions {
            write!(f, "{},", &ver)?;
        }
        write!(f, "]}}")
    }
}

// impl Hash for Prj {
//     fn hash<H: std::hash::Hasher>(&self, state: &mut H) {
        
//     }
// }


#[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]

#[serde(rename_all = "camelCase")]
#[serde(rename = "PrjVersion")]
pub struct PrjVersion {
    pub version: String,
    pub author: String,
    pub time_created: u64,
    pub boms: Vec<PrjBom>,
    pub subprjs: Vec<Subprj>,
}


impl PrjVersion {
    pub fn new( version: &str, author: &str, boms: Option<Vec<PrjBom>>, subprjs: Option<Vec<Subprj>> ) -> Self {
        let current_time = SystemTime::now().duration_since(SystemTime::UNIX_EPOCH).unwrap().as_secs();
        let boms_check;
        let subprjs_check;
        if Option::is_some(&boms) {
            boms_check = boms.unwrap();
        }
        else {
            boms_check = Vec::new();
        }
        if Option::is_some(&subprjs) {
            subprjs_check = subprjs.unwrap();
        }
        else {
            subprjs_check = Vec::new();
        }


        let new_version = Self{
            version: version.to_string(),
            author: author.to_string(),
            time_created: current_time,
            boms: boms_check,
            subprjs: subprjs_check
        };

        return new_version;
    }

    pub fn add_bom( &mut self, bom: PrjBom ) {
        self.boms.push(bom);
    }

    pub fn rm_bom( &mut self, ipn: u64, version: &str ) {
        self.boms.retain( |x| (x.ipn != ipn)&&(x.version != version) );        
    }

    pub fn add_subprj( &mut self, subprj: Subprj ) {
        self.subprjs.push(subprj);
    }

    pub fn rm_subprj( &mut self, ipn: u64, version: &str ) {
        self.subprjs.retain( |x| (x.ipn != ipn)&&(x.version != version) );        
    }

    pub fn get_total_subprjs( &self ) -> usize {
        return self.subprjs.len();
    }

    pub fn get_subprj_from_idx( &self, idx: usize) -> Subprj {
        return self.subprjs[idx].clone();
    }

    pub fn get_subprj_from_ipn( &self, ipn: u64 ) -> Subprj {
        return self.subprjs.iter().find( |v| v.ipn == ipn).unwrap().clone();
    }

}

impl Display for PrjVersion {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{{ version: {}, author: {}, time_created: {}, boms: [", &self.version, &self.author, &self.time_created)?;
        for bom in &self.boms{
            write!(f, "{}, ", &bom)?;
        } 
        write!(f, "], subprjs: [" )?;
        for subprj in &self.subprjs {
            write!(f, "{}, ", &subprj)?;
        }
        write!(f, "] }}")
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PrjBom {
    pub ipn: u64,
    pub version: String,
}

impl Display for PrjBom {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{{ipn: {}, version: {}}}", &self.ipn, &self.version )
    }
}


#[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]

#[serde(rename_all = "camelCase")]
pub struct Subprj {
    pub ipn: u64,
    pub version: String,
    pub q: u64,
}

impl Display for Subprj {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{{ipn: {}, version: {}, quantity: {}}}", &self.ipn, &self.version, &self.q )
    }
}

impl Prj {
    pub fn from_json( s: &String) -> Result<Prj, String> {
        let root: Vec<Prj> = match serde_json::from_str( s ){
            Ok(v) => v,
            Err(e) =>{
                return Err(e.to_string());
            }
        };
        let p: Prj = root[0].clone();
        return Ok(p);
    }
    pub fn to_json(self: &Prj) -> String {
        let mut vector:Vec<Prj> = Vec::new();
        vector.push(self.clone());
        return serde_json::to_string( &vector ).unwrap();    
    }

    pub fn new( ipn: u64, name: &str, pn: &str, vers: Option<Vec<PrjVersion>> ) -> Self {

        /* New project, therefore the current time and the modified time are the same */
        let current_time = SystemTime::now().duration_since(SystemTime::UNIX_EPOCH).unwrap().as_secs();

        match vers {
            Some(v) => {
                Self {
                    ipn: ipn,
                    pn: pn.to_string(),
                    time_created: current_time,
                    time_mod: current_time,
                    name: name.to_string(),
                    versions: v.clone()
                }
            },
            None => {
                Self {
                    ipn: ipn,
                    pn: pn.to_string(),
                    time_created: current_time,
                    time_mod: current_time,
                    name: name.to_string(),
                    versions: Vec::new()
                }
            }
        }
    }

    pub fn add_ver( self: &mut Self, ver: PrjVersion ){
        let mut version = ver;
        let current_time = SystemTime::now().duration_since(SystemTime::UNIX_EPOCH).unwrap().as_secs();

        /* Update the modified time */
        self.time_mod = current_time;

        /* If no time has been specified, then get the current system time */
        if version.time_created == 0 {
            version.time_created = current_time;
        }

        self.versions.push( version );
    }

    pub fn add_mult_ver( self: &mut Self, vers: &mut Vec<PrjVersion>){

        let current_time = SystemTime::now().duration_since(SystemTime::UNIX_EPOCH).unwrap().as_secs();

        /* Update the modified time */
        self.time_mod = current_time;

        self.versions.append( vers )
    }

    pub fn rm_ver( self: &mut Self, ver: &str) {

        let current_time = SystemTime::now().duration_since(SystemTime::UNIX_EPOCH).unwrap().as_secs();

        /* Update the modified time */
        self.time_mod = current_time;

        self.versions.retain( |x| x.version != ver );        
    }

    pub fn get_ver( self: &mut Self, ver: &str) -> PrjVersion {
        return self.versions.iter().find( |v| v.version == ver).unwrap().clone();
    }

}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct NewPrj {
    pub name: String,
    pub pn: String,
    pub time_created: u64,
    pub versions: Vec<PrjVersion>,
}

impl From<NewPrj> for Prj {
    fn from(p: NewPrj) -> Self {
        if ( p.versions.len() > 0 ){
            Prj::new( 0, &p.name, &p.pn, Some(p.versions) )
        }
        else {
            Prj::new( 0, &p.name, &p.pn, None )
        }
    }
}

/// Create a mock project for testing
pub fn mock_prj() -> Prj{
    let bom = PrjBom {
        ipn: 4356,
        version: String::from("4.5.6")
    };
    let subprj = Subprj {
        ipn: 13458,
        version: String::from("6.2.1"),
        q: 2
    };
    let version = PrjVersion::new("1.2.3", "John Doe", Some(vec![bom]), Some(vec![subprj]));
    Prj::new(12345, "Test Project", "20-1000-0001", Some(vec![version]) )
}