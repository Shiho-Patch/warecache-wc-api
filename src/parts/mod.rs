#![allow(unused_parens)]
#![allow(unused_braces)]

pub mod ffi;

use std:: time::SystemTime;
use serde::{Serialize, Deserialize};
use std::collections::HashMap;
use serde_with::serde_as;
use serde_repr::*;
use serde_json;
use rust_decimal::prelude::*;


#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
 #[serde(rename_all = "camelCase")]
 pub struct Info {
    #[serde(rename = "$key$")]
    pub key: String,
    pub val: String
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Price {
    pub price: f64,  /* Fancy float for price data*/
    #[serde(rename = "pbreak")]
    pub q: u64                     /* Quantity to reach price break */
}

 #[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Dist {
    //pub name: String,                   /* Name of Distributor*/
    pub pn: String,                     /* Distrubutor Part Number */
    pub price: Vec<Price>     /* Part price breaks from distributor */
}

impl Dist {
    /* Input the quantity to get the price break of, return value
     * with the cost for that amount */
    pub fn calc_price_break(self: &Dist, q: u64) -> f64 {
        for pb in self.price.iter() {
            if ( q <= pb.q ){
                let q_dec = Decimal::from(q);
                let price_break = Decimal::from_f64(pb.price).unwrap();
                let price = q_dec * price_break;
                return Decimal::to_f64( &price ).unwrap();
            }
        }
        panic!("Was not able to find sutible price break");

    }

    pub fn new( pn: &str ) -> Self {
        Self {
            //name: name.to_string(),
            pn: pn.to_string(),
            price: Vec::new()
        }
    }

 }

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Inv {
    pub id: u64,
    pub q: u64,
//    pub name: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[repr(u64)]
#[serde(rename_all = "camelCase")]
pub enum PartStatus {
    Unknown,
    Prod,
    Nrnd,
    LastTimeBuy,
    Obsolete
}

impl From<u64> for PartStatus {
    fn from(value: u64) -> Self {
        match value {
            1 => PartStatus::Prod,
            2 => PartStatus::Nrnd,
            3 => PartStatus::LastTimeBuy,
            4 => PartStatus::Obsolete,
            _ => PartStatus::Unknown
        }
    }
}

impl Into<u64> for PartStatus {
    fn into(self) -> u64 {
        match self {
            PartStatus::Prod => 1,
            PartStatus::Nrnd => 2,
            PartStatus::LastTimeBuy => 3,
            PartStatus::Obsolete => 4,
            PartStatus::Unknown => 0,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde_as]
#[serde(rename_all = "camelCase")]
pub struct NewPart {
    pub q: u64,                 /* Quantity available */
    #[serde(rename="lstatus")]
    pub status: u64,            /* Current part status */
    pub mpn: String,            /* Manufacturer Part Number */
    pub mfg: String,            /* Manufacturer Name */

    //pub dist: Vec<Dist>,    /* Distributor List */
    #[serde_as(as = "Vec<Dist>")]
    pub dist: HashMap<String, Dist>,

    //#[serde_as(as = "KeyValueMap<_>")]
    //pub info: Vec<Info>,        /* Information Fields */
    #[serde_as(as = "Map<String, String>")]
    pub info: HashMap<String, String>,

    pub inv: Vec<Inv>           /* Inventory Locations */
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde_as]
#[serde(rename_all = "camelCase")]
pub struct Part {
    pub ipn: u64,               /* Internal Part Number */
    pub q: u64,                 /* Quantity available */

    #[serde_as(as = "u64")]
    #[serde(rename="lstatus")]
    pub status: PartStatus,     /* Current part status */
    // #[serde(rename = "type")]
    pub ptype: String,          /* Part Type */
    pub mpn: String,            /* Manufacturer Part Number */
    pub mfg: String,            /* Manufacturer Name */

    //pub dist: Vec<Dist>,    /* Distributor List */
    #[serde_as(as = "Vec<Dist>")]
    pub dist: HashMap<String, Dist>,

    //#[serde_as(as = "KeyValueMap<_>")]
    //pub info: Vec<Info>,        /* Information Fields */
    #[serde_as(as = "Map<String, String>")]
    pub info: HashMap<String, String>,

    pub inv: Vec<Inv>           /* Inventory Locations */
}

impl From<NewPart> for Part {
    fn from(p: NewPart) -> Self {
        Self{
            ipn:    0,
            mpn:    p.mpn,
            mfg:    p.mfg,
            ptype:  "".to_string(),
            q:      p.q,
            status: p.status.into(),
            info:   p.info,
            dist:   p.dist,
            inv:    p.inv
        }
    }
}

impl Part{
    pub fn from_json( s: &String) -> Option<Part> {
        let root:Vec<Part> = match serde_json::from_str( s ){
            Ok(v) => v,
            Err(e) => {
                //debug!("Returned data: {}", s);
                //error!("Could not parse string into json for part: {}", e);
                return None;
            }
        };
        let p: Part = root[0].clone();
        return Some(p);
    }
    pub fn to_json(self: Self) -> String {
        return serde_json::to_string( &self ).unwrap();
    }

    pub fn new( ipn: u64, 
                q: u64, 
                status: PartStatus, 
                ptype: String, 
                mfg: String, 
                mpn: String,
              ) -> Self {
        Self {
            ipn: ipn,
            ptype: ptype,
            q: q,
            status: status,
            mfg: mfg,
            mpn: mpn,
            info: HashMap::new(),
            //dist: Vec::new(),
            dist: HashMap::new(),
            inv: Vec::new()
        }
    }
    pub fn add_info( self: &mut Self, k: &str, v: &str ) {
        self.info.insert( k.to_string(), v.to_string() );
    }

    pub fn rm_info( self: &mut Self, k: &str ) {
        self.info.remove( k );
    }

    pub fn add_dist( self: &mut Self, name: &str, dist: Dist ) {
        self.dist.insert( name.to_string(), dist );
    }

    pub fn rm_dist( self: &mut Self, dist: &str) {
        self.info.remove( dist );     
    }

    pub fn add_inv( self: &mut Self, dist: Inv ) {
        self.inv.push( dist );
    }

    pub fn rm_inv( self: &mut Self, loc: u64) {
        self.inv.retain( |x| x.id != loc );        
    }

}