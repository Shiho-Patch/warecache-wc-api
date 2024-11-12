#![allow(unused_parens)]
#![allow(unused_braces)]

pub mod ffi;

use serde::{Serialize, Deserialize};
use std::collections::HashMap;
use serde_with::serde_as;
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
        //panic!("Was not able to find sutible price break");
        return 0.0;

    }

    pub fn new( pn: &str ) -> Self {
        Self {
            //name: name.to_string(),
            pn: pn.to_string(),
            price: Vec::new()
        }
    }

    pub fn add_price( self: &mut Self, price: f64, q: u64) {
        let p = Price {
            price: price,
            q: q
        };
        self.price.push(p);
    }

    pub fn get_price( self: &Self, q: u64) -> Option<f64> {
        match self.price.iter().find(|pb| pb.q == q) {
            Some(v) => Some(v.price),
            None => None
        }
    }

    pub fn rm_price( self: &mut Self, q: u64) {
        self.price.retain( |x| x.q != q );        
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
    Obsolete,
    MaxStatus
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
            // Maximum number of status elements
            PartStatus::MaxStatus => 5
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

impl NewPart {
    pub fn to_json(self: &Self) -> String {
        let mut vector:Vec<NewPart> = Vec::new();
        vector.push(self.clone());
        return serde_json::to_string( &vector ).unwrap();
    }
}



#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[serde_as]

pub struct Part {
    pub ipn: u64,               /* Internal Part Number */
    pub q: u64,                 /* Quantity available */

    #[serde_as(as = "u64")]
    #[serde(rename="lstatus")]
    pub status: PartStatus,     /* Current part status */
    pub ptype: String,          /* Part Type */
    pub mpn: String,            /* Manufacturer Part Number */
    pub mfg: String,            /* Manufacturer Name */

    /* Distributor List */
    //#[serde_as(as = "serde_with::VecSkipError<Dist>")]
    #[serde_as(as = "Vec<Dist>")]
    pub dist: HashMap<String, Dist>,

    /* Information Fields */
    //#[serde_as(as = "serde_with::MapSkipError<String, String>")]
    #[serde_as(as = "Map<String, String>")]
    pub info: HashMap<String, String>,

    //#[serde_as(as = "serde_with::VecSkipError<Inv>")]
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

impl Into<NewPart> for Part {
    fn into(self) -> NewPart {
        NewPart {
            mpn:    self.mpn,
            mfg:    self.mfg,
            q:      self.q,
            status: self.status.into(),
            info:   self.info,
            dist:   self.dist,
            inv:    self.inv
        }
    }
}



impl Part{
    pub fn from_json( s: &String) -> Result<Part, String> {
        let root:Vec<Part> = match serde_json::from_str( s ){
            Ok(v) => v,
            Err(e) => {
                return Err(e.to_string());
            }
        };
        let p: Part = root[0].clone();
        return Ok(p);
    }
    pub fn to_json(self: &Self) -> String {
        let mut vector:Vec<Part> = Vec::new();
        vector.push(self.clone());
        return serde_json::to_string( &vector ).unwrap();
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

    pub fn get_all_info( self: &mut Self ) -> Vec<String>{
        let mut all: Vec<String> = Vec::new();
        for info in self.info.keys() {
            all.push( info.clone() );
        }
        return all;
    }

    pub fn add_dist( self: &mut Self, name: &str, dist: Dist ) {
        self.dist.insert( name.to_string(), dist );
    }

    pub fn rm_dist( self: &mut Self, dist: &str) {
        self.info.remove( dist );     
    }

    pub fn add_inv( self: &mut Self, inv: Inv ) {
        self.inv.push( inv );
    }

    pub fn rm_inv( self: &mut Self, loc: u64) {
        self.inv.retain( |x| x.id != loc );        
    }

    pub fn add_dist_price( self: &mut Self, name: &str, price: f64, q: u64 ) {
        let mut dist = self.dist[name].clone();
        dist.add_price(price, q);
        /* Remove old dist and add new one back in */
        self.rm_dist(name);
        self.add_dist(name, dist);
    }

    pub fn rm_dist_price( self: &mut Self, name: &str, q: u64 ) {
        let mut dist = self.dist[name].clone();
        dist.rm_price(q);
        /* Remove old dist and add new one back in */
        self.rm_dist(name);
        self.add_dist(name, dist);
    }

}

/// Only used for creating a mock part to use for testing
pub fn mock_part() -> Part {
    let ipn = 100;
    let q = 321;
    let status = PartStatus::Prod;
    let ptype = String::from("opamp");
    let mfg = String::from("Texas Instruments");
    let mpn = String::from("OP07");

    let digikey = Dist {
        pn: String::from("296-14626-6-ND"),
        price: Vec::from([
            Price { price: 0.38, q: 1},
            Price { price: 0.263, q: 10},
            Price { price: 0.2344, q: 25},
            Price { price: 0.2024, q: 100},
            Price { price: 0.18724, q: 250},
            Price { price: 0.17806, q: 500},
            Price { price: 0.17051, q: 1000},
        ])
    };

    let inv_loc = Inv{
        id: 1,
        q: 25
    };

    let mut part = Part::new(ipn, q, status, ptype, mfg, mpn);

    part.add_dist("DigiKey", digikey);
    part.add_info("GBP", "600 kHz");
    part.add_info("Input Bias Current", "1.8 nA");
    part.add_info("Input Voltage Offset", "60 µV");
    part.add_info("Package", "8-SOIC");
    part.add_inv(inv_loc);
    return part;
}



#[cfg(test)]
mod tests{
    use super::*;
    #[test]
    fn json_serialize(){
        let ipn = 100;
        let q = 321;
        let status = PartStatus::Prod;
        let ptype = String::from("opamp");
        let mfg = String::from("Texas Instruments");
        let mpn = String::from("OP07");

        let digikey = Dist {
            pn: String::from("296-14626-6-ND"),
            price: Vec::from([
                Price { price: 0.38, q: 1},
                Price { price: 0.263, q: 10},
                Price { price: 0.2344, q: 25},
                Price { price: 0.2024, q: 100},
                Price { price: 0.18724, q: 250},
                Price { price: 0.17806, q: 500},
                Price { price: 0.17051, q: 1000},
            ])
        };

        let inv_loc = Inv{
            id: 1,
            q: 25
        };

        let mut part = Part::new(ipn, q, status, ptype, mfg, mpn);

        part.add_dist("DigiKey", digikey);
        part.add_info("GBP", "600 kHz");
        part.add_info("Input Bias Current", "1.8 nA");
        part.add_info("Input Voltage Offset", "60 µV");
        part.add_info("Package", "8-SOIC");
        part.add_inv(inv_loc);

        let json = part.clone().to_json();
        let dut = Part::from_json(&json).unwrap();

        assert_eq!(dut, part);
    }

    #[test]
    fn json_deserialize(){
        let json = "[{\"ipn\":0,\"q\":123,\"lstatus\":\"prod\",\"ptype\":\"opamp\",\"mpn\":\"OP07BRZ\",\"mfg\":\"Analog Devices\",\"dist\":{\"DigiKey\":{\"pn\":\"296-14626-6-ND\",\"price\":[{\"price\":0.38,\"pbreak\":1},{\"price\":0.263,\"pbreak\":10},{\"price\":0.2344,\"pbreak\":25},{\"price\":0.2024,\"pbreak\":100},{\"price\":0.18724,\"pbreak\":250},{\"price\":0.17806,\"pbreak\":500},{\"price\":0.17051,\"pbreak\":1000}]}},\"info\":{\"GBP\":\"600 kHz\",\"Input Voltage Offset\":\"60 µV\",\"Input Bias Current\":\"1.8 nA\",\"Package\":\"8-SOIC\"},\"inv\":[{\"id\":1,\"q\":123}]}]".to_string();
        let dut = Part::from_json(&json).unwrap();
        assert_eq!(dut.q, 123);
    }


}