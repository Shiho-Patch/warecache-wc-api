#![allow(unused_assignments)]
#![allow(unused_imports)]

use std::{ffi::c_char};
use crate::ffi_string;
use crate::{ data, sensors, containers, parts, prjs, boms};

#[no_mangle]
pub extern "C" fn get_all_parts_for_prjver( ptr: *mut *mut data::DataCache, prj: *mut *mut prjs::Prj, version: *const c_char, items: *mut *mut *mut boms::Item) -> usize {
    if ptr.is_null() || prj.is_null() || version.is_null() || items.is_null() {
        return 0;
    }

    let ver_string = ffi_string::const_cchar_to_string(version);

    let cache_ref: &mut data::DataCache;
    unsafe{
        cache_ref = &mut **ptr;
    }

    let prj_ref: &mut prjs::Prj;
    unsafe{
        prj_ref = &mut **prj;
    }

    let prj_version = match prj_ref.get_ver(&ver_string) {
        Some(v) => v,
        None => return 0
    };

    let item_vec = super::get_all_parts_for_prjver(cache_ref, &prj_version);

    let retval = ffi_string::vec_to_dptr::<boms::Item>(item_vec);
    unsafe {
        *items = retval.0;
    }
    return retval.1;
}

// #[no_mangle]
// pub extern "C" fn cache_prj_get_optimal_cost(ptr: *mut *mut data::DataCache, prj: *mut *mut prjs::Prj, version: *const c_char, q: u64) -> f64{
//     if ptr.is_null() || prj.is_null() || version.is_null() || q == 0 {
//         return 0.0;
//     }

//     let ver_string = ffi_string::const_cchar_to_string(version);

//     let cache_ref: &mut data::DataCache;
//     unsafe{
//         cache_ref = &mut **ptr;
//     }

//     let prj_ref: &mut prjs::Prj;
//     unsafe{
//         prj_ref = &mut **prj;
//     }

//     let prj_version = match prj_ref.get_ver(&ver_string) {
//         Some(v) => v,
//         None => return 0.0
//     };

//     match super::get_prj_optimal_cost(&cache_ref, &prj_version, q) {
//         Ok(v) => v,
//         Err(_e) => 0.0
//     }
// }

#[no_mangle]
pub extern "C" fn cache_prj_get_cost(ptr: *mut *mut data::DataCache, prj: *mut *mut prjs::Prj, version: *const c_char, q: u64) -> f64{
    if ptr.is_null() || prj.is_null() || version.is_null() || q == 0 {
        return 0.0;
    }

    let ver_string = ffi_string::const_cchar_to_string(version);

    let cache_ref: &mut data::DataCache;
    unsafe{
        cache_ref = &mut **ptr;
    }

    let prj_ref: &mut prjs::Prj;
    unsafe{
        prj_ref = &mut **prj;
    }

    let prj_version = match prj_ref.get_ver(&ver_string) {
        Some(v) => v,
        None => return 0.0
    };

    match super::get_prj_cost(&cache_ref, &prj_version, q) {
        Ok(v) => v,
        Err(_e) => 0.0
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
#[repr(C)]
pub struct PartQuantity {
    part: *mut *mut parts::Part,
    quantity: u64
}

impl PartialOrd for PartQuantity {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        self.part.partial_cmp(&other.part)
    }
}

impl Ord for PartQuantity {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        self.part.cmp(&other.part)
    }
}

impl From<(parts::Part, u64)> for PartQuantity {
    fn from(value: (parts::Part, u64)) -> Self {
        Self { part: Box::into_raw(Box::new(Box::into_raw(Box::new(value.0)))), quantity: value.1 }
    }
}


#[no_mangle]
pub extern "C" fn get_prj_insufficient_stock( ptr: *mut *mut data::DataCache, prj: *mut *mut prjs::Prj, version: *const c_char, q: u64, parts: *mut *mut PartQuantity) -> usize {
    if ptr.is_null() || prj.is_null() || version.is_null() || parts.is_null() {
        return 0;
    }

    let ver_string = ffi_string::const_cchar_to_string(version);

    let cache_ref: &mut data::DataCache;
    unsafe{
        cache_ref = &mut **ptr;
    }

    let prj_ref: &mut prjs::Prj;
    unsafe{
        prj_ref = &mut **prj;
    }

    let prj_version = match prj_ref.get_ver(&ver_string) {
        Some(v) => v,
        None => return 0
    };


    let item_vec = match super::get_prj_insufficient_stock(cache_ref, &prj_version, q) {
        Ok(v) => v,
        Err(_e) => return 0
    };

    let part_quantity = item_vec.iter().map(|x| PartQuantity::from(x.clone())).collect();

    let retval = ffi_string::vec_to_ptr::<PartQuantity>(part_quantity);
    unsafe {
        *parts = retval.0;
    }
    return retval.1;
}

#[no_mangle]
pub extern "C" fn get_ptype_parts_lifecycle( ptr: *mut *mut data::DataCache, ptype: *const c_char, parts: *mut *mut *mut parts::Part, status: parts::PartStatus ) -> usize {
    if ptr.is_null() || ptype.is_null() {
        return 0;
    }

    let ptype_string = ffi_string::const_cchar_to_string(ptype);

    let cache_ref: &mut data::DataCache;
    unsafe{
        cache_ref = &mut **ptr;
    }

    let part_vec = match super::get_ptype_parts_lifecycle(cache_ref, &ptype_string, status) {
        Ok(v) => v,
        Err(_e) => return 0
    };

    let retval = ffi_string::vec_to_dptr::<parts::Part>(part_vec);
    if !parts.is_null() {
        unsafe {
            *parts = retval.0;
        }
    }
    return retval.1;

}

#[no_mangle]
pub extern "C" fn cache_get_prj_part_for_lifecycle(ptr: *mut *mut data::DataCache, prj: *mut *mut prjs::Prj, version: *const c_char, parts: *mut *mut *mut parts::Part, status: parts::PartStatus ) -> i64 {
    if ptr.is_null() || prj.is_null() || version.is_null() {
        return -1;
    }

    let ver_string = ffi_string::const_cchar_to_string(version);

    let cache_ref: &mut data::DataCache;
    unsafe{
        cache_ref = &mut **ptr;
    }

    let prj_ref: &mut prjs::Prj;
    unsafe{
        prj_ref = &mut **prj;
    }

    let prj_version = match prj_ref.get_ver(&ver_string) {
        Some(v) => v,
        None => return -2
    };


    let part_vec = match super::get_prj_part_for_lifecycle(cache_ref, &prj_version, status) {
        Ok(v) => v,
        Err(_e) => return -3
    };

    let retval = ffi_string::vec_to_dptr::<parts::Part>(part_vec);
    if !parts.is_null() {
        unsafe {
            *parts = retval.0;
        }
    }
    return retval.1.try_into().unwrap();
}
