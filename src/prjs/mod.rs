#![allow(unused_parens)]
#![allow(unused_braces)]

pub mod ffi;

use std:: time::SystemTime;
use serde::{Serialize, Deserialize};
use serde_json;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Prj {
    pub name: String,
    pub ipn: u64,
    pub pn: String,
    pub time_created: u64,
    pub time_mod: u64,
    pub versions: Vec<Version>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]

#[serde(rename_all = "camelCase")]
#[serde(rename = "PrjVersion")]
pub struct Version {
    pub version: String,
    pub author: String,
    pub time_created: u64,
    pub boms: Vec<PrjBom>,
    pub subprjs: Vec<Subprj>,
}


impl Version {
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

}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PrjBom {
    pub ipn: u64,
    pub version: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]

#[serde(rename_all = "camelCase")]
pub struct Subprj {
    pub ipn: u64,
    pub version: String,
    pub q: u64,
}


impl Prj {
    pub fn from_json( s: &String) -> Prj {
        let root: Vec<Prj> = serde_json::from_str( s ).unwrap();
        let p: Prj = root[0].clone();
        return p;
    }
    pub fn to_json(self: &Prj) -> String {
        return serde_json::to_string( &self ).unwrap();
    }

    pub fn new( ipn: u64, name: &str, pn: &str, vers: Option<Vec<Version>> ) -> Self {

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

    pub fn add_ver( self: &mut Self, ver: Version ){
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

    pub fn add_mult_ver( self: &mut Self, vers: &mut Vec<Version>){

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
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct NewPrj {
    pub name: String,
    pub pn: String,
    pub time_created: u64,
    pub versions: Vec<Version>,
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