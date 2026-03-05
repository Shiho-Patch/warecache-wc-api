#![allow(unused_assignments)]
#![allow(unused_imports)]

use std::{ffi::c_char};
use crate::ffi_string;
use crate::{ data, sensors, containers, parts, prjs, boms};

#[no_mangle]
pub extern "C" fn get_all_parts_for_prjver( ptr: *mut *mut data::DataCache, prj: *mut *mut prjs::Prj, version: *const c_char, items: *mut *mut *mut *mut boms::Item) -> usize {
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

    let retval = ffi_string::vec_to_tptr::<boms::Item>(item_vec);
    unsafe {
        *items = retval.0;
    }
    return retval.1;
}

#[no_mangle]
pub extern "C" fn get_composite_bom_for_prjver( ptr: *mut *mut data::DataCache, prj: *mut *mut prjs::Prj, version: *const c_char) -> *mut *mut boms::Bom {
    if ptr.is_null() || prj.is_null() || version.is_null() {
        return std::ptr::null_mut();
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
        None => return std::ptr::null_mut()
    };

    let bom = super::get_composite_bom_for_prjver(cache_ref, &prj_version);
    Box::into_raw(Box::new(Box::into_raw(Box::new(bom))))
}

#[no_mangle]
pub extern "C" fn cache_prj_get_optimal_cost(ptr: *mut *mut data::DataCache, prj: *mut *mut prjs::Prj, version: *const c_char, q: u64) -> f64{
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

    match super::get_prj_optimal_cost(&cache_ref, &prj_version, q as i64) {
        Ok(v) => v,
        Err(_e) => 0.0
    }
}

#[no_mangle]
pub extern "C" fn cache_prj_get_optimal_unit_cost(ptr: *mut *mut data::DataCache, prj: *mut *mut prjs::Prj, version: *const c_char, q: u64) -> f64{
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

    match super::get_prj_optimal_unit_cost(&cache_ref, &prj_version, q as i64) {
        Ok(v) => v,
        Err(_e) => 0.0
    }
}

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

    match super::get_prj_cost(&cache_ref, &prj_version, q as i64) {
        Ok(v) => v,
        Err(_e) => 0.0
    }
}

#[no_mangle]
pub extern "C" fn cache_prj_get_unit_cost(ptr: *mut *mut data::DataCache, prj: *mut *mut prjs::Prj, version: *const c_char, q: u64) -> f64{
    if ptr.is_null() || prj.is_null() || version.is_null() || q == 0 {
        return 0.0;
    }

    let ver_string = ffi_string::const_cchar_to_string(version).clone();

    let cache_ref: &mut data::DataCache;
    unsafe{
        cache_ref = &mut **ptr;
    }

    let prj_ref: &mut prjs::Prj;
    unsafe{
        prj_ref = &mut **prj;
    }

    let prj_version = match prj_ref.get_ver(&ver_string.clone()) {
        Some(v) => v,
        None => return 0.0
    };

    match super::get_prj_unit_cost(&cache_ref, &prj_version, q as i64) {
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
        unsafe {
            (**self.part).partial_cmp(&(**other.part))
        }
    }
}

impl Ord for PartQuantity {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        unsafe {
            (**self.part).cmp(&(**other.part))
        }
    }
}

impl From<&(parts::Part, i64)> for PartQuantity {
    fn from(value: &(parts::Part, i64)) -> Self {
        Self { part: Box::into_raw(Box::new(Box::into_raw(Box::new(value.0.clone())))), quantity: value.1 as u64 }
    }
}

#[no_mangle]
pub extern "C" fn free_partquantity( ptr: *mut PartQuantity) -> bool {
    if ptr.is_null() {
        return false;
    }
    else {
        unsafe {
            let data = Box::from_raw(ptr);
            return parts::ffi::free_part((*data).part);
        }
    }    
}

#[no_mangle]
pub extern "C" fn free_vec_partquantity( ptr: *mut *mut PartQuantity, len: usize) -> bool {
    if ptr.is_null() {
        return false;
    }
    else {
        unsafe {
            if (*ptr).is_null() {
                return false;
            }
            let vec = Vec::from_raw_parts(*ptr, len, len);
            for p in vec.iter() {
                if !parts::ffi::free_part(p.part){
                    return false;
                }
            }
            let _ = ptr;
        }
        return true;
    }    
}

#[no_mangle]
pub extern "C" fn get_prj_insufficient_stock( ptr: *mut *mut data::DataCache, prj: *mut *mut prjs::Prj, version: *const c_char, q: u64, parts: *mut *mut PartQuantity) -> i64 {
    if ptr.is_null() || prj.is_null() || version.is_null() || parts.is_null() {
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


    let item_vec = match super::get_prj_insufficient_stock(cache_ref, &prj_version, q as i64) {
        Ok(v) => v,
        Err(_e) => return -3
    };

    let part_quantity = item_vec.iter().map(|x| PartQuantity::from(x)).collect();

    // let mut part_quantity: Vec<PartQuantity> = vec![];
    // for item in item_vec.iter() {
    //     part_quantity.push( PartQuantity::from(item.clone()) )
    // }
    
    let retval = ffi_string::vec_to_ptr::<PartQuantity>(part_quantity);
    unsafe {
        *parts = retval.0;
    }
    return retval.1.try_into().unwrap();
}

#[no_mangle]
pub extern "C" fn get_ptype_parts_lifecycle( ptr: *mut *mut data::DataCache, ptype: *const c_char, parts: *mut *mut *mut *mut parts::Part, status: crate::lifecycle::Lifecycle ) -> usize {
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

    let retval = ffi_string::vec_to_tptr::<parts::Part>(part_vec);
    if !parts.is_null() {
        unsafe {
            *parts = retval.0;
        }
    }
    return retval.1;

}

#[no_mangle]
pub extern "C" fn cache_get_prj_part_for_lifecycle(ptr: *mut *mut data::DataCache, prj: *mut *mut prjs::Prj, version: *const c_char, parts: *mut *mut *mut *mut parts::Part, status: crate::lifecycle::Lifecycle ) -> i64 {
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

    if parts.is_null() {
        return part_vec.len().try_into().unwrap();
    }

    let retval = ffi_string::vec_to_tptr::<parts::Part>(part_vec);
    unsafe {
        *parts = retval.0;
    }

    return retval.1.try_into().unwrap();
}

#[no_mangle]
pub extern "C" fn get_all_prj_for_part( ptr: *mut *mut data::DataCache, part: *mut *mut parts::Part, prjs: *mut *mut *mut *mut prjs::Prj) -> usize {
    if ptr.is_null() || part.is_null() || prjs.is_null() {
        return 0;
    }

    let cache_ref: &mut data::DataCache;
    unsafe{
        cache_ref = &mut **ptr;
    }

    let part_ref: &mut parts::Part;
    unsafe{
        if (*part).is_null(){
            return 0;
        }
        part_ref = &mut **part;
    }

    let prj_vec = super::get_all_prj_for_part(cache_ref, part_ref);

    let retval = ffi_string::vec_to_tptr::<prjs::Prj>(prj_vec);
    unsafe {
        *prjs = retval.0;
    }
    return retval.1;
}

#[no_mangle]
pub extern "C" fn cache_get_distributor_names( ptr: *mut *mut data::DataCache, names: *mut *mut *mut c_char ) -> usize {
    if ptr.is_null() || names.is_null() {
        return 0;
    }

    let cache_ref: &data::DataCache;
    unsafe {
        cache_ref = & **ptr;
    }

    let dist_names = cache_ref.read().unwrap().distributors.keys();

    let retval = ffi_string::string_vec_to_cchar_ptr(dist_names);
    unsafe {
        *names = retval.0;
    }
    return retval.1;
}

#[no_mangle]
pub extern "C" fn cache_get_parts_from_dist( ptr: *mut *mut data::DataCache, dist_name: *const c_char, parts_out: *mut *mut *mut *mut parts::Part ) -> usize {
    if ptr.is_null() || dist_name.is_null() || parts_out.is_null() {
        return 0;
    }

    let cache_ref: &data::DataCache;
    unsafe {
        cache_ref = & **ptr;
    }

    let name_str = ffi_string::const_cchar_to_string(dist_name);
    let part_vec = super::get_parts_from_dist(cache_ref, &name_str);

    let retval = ffi_string::vec_to_tptr::<parts::Part>(part_vec);
    unsafe {
        *parts_out = retval.0;
    }
    return retval.1;
}