#![allow(unused_assignments)]

use std::{ffi::c_char, ptr};

use crate::parts;
use crate::boms;
use crate::prjs;
use crate::invs;
use crate::data;
use crate::ffi_string;

#[no_mangle]
pub extern "C" fn new_cache(maxprjs: usize, maxboms: usize, maxinv: usize, maxptypes: usize ) -> *mut *mut data::DataCache {
    return Box::into_raw(Box::new(Box::into_raw(Box::new(data::DataCache::new(maxprjs, maxboms, maxinv, maxptypes)))));
}

#[no_mangle]
pub extern "C" fn free_cache( ptr: *mut *mut data::DataCache) -> bool{
    if ptr.is_null(){
        return false;
    }
    unsafe {
        let _ = Box::from_raw(ptr);
    }
    return true;
}

#[no_mangle]
pub extern "C" fn add_part_type( ptr: *mut *mut data::DataCache, name: *const c_char, maxparts: usize ) -> bool {
    if ptr.is_null() {
        return false;
    }
    
    let cache_ref: &mut data::DataCache;
    unsafe{
        cache_ref = &mut **ptr;
    }

    let name_str = ffi_string::const_cchar_to_string(name);
    cache_ref.new_part_type(name_str.as_str(), maxparts);
    
    return true;
}

#[no_mangle]
pub extern "C" fn rm_part_type( ptr: *mut *mut data::DataCache, name: *const c_char ) -> bool {
    if ptr.is_null() {
        return false;
    }
    
    let cache_ref: &mut data::DataCache;
    unsafe{
        cache_ref = &mut **ptr;
    }

    let name_str = ffi_string::const_cchar_to_string(name);
    cache_ref.rm_part_type(name_str.as_str());
    
    return true;
}

#[no_mangle]
pub extern "C" fn add_part( ptr: *mut *mut data::DataCache, ptype: *const c_char, part: *mut *mut parts::Part ) -> bool {
    if ptr.is_null() {
        return false;
    }

    if part.is_null() {
        return false;
    }
    
    let cache_ref: &mut data::DataCache;
    unsafe{
        cache_ref = &mut **ptr;
    }

    let part_ref: &mut parts::Part;
    unsafe{
        part_ref = &mut **part;
    }

    let ptype_str = ffi_string::const_cchar_to_string(ptype);
    cache_ref.add_part(ptype_str.as_str(), part_ref.clone());
    
    return true;
}

#[no_mangle]
pub extern "C" fn rm_part( ptr: *mut *mut data::DataCache, ptype: *const c_char, ipn: u64 ) -> bool {
    if ptr.is_null() {
        return false;
    }
    
    let cache_ref: &mut data::DataCache;
    unsafe{
        cache_ref = &mut **ptr;
    }

    let ptype_str = ffi_string::const_cchar_to_string(ptype);
    cache_ref.rm_part(ptype_str.as_str(), ipn);
    
    
    return true;
}

#[no_mangle]
pub extern "C" fn get_part( ptr: *mut *mut data::DataCache, ptype: *const c_char, ipn: u64 ) -> *mut *mut parts::Part {
    let part: parts::Part;

    if ptr.is_null() {
        return ptr::null_mut();
    }
    
    let cache_ref: &mut data::DataCache;
    unsafe{
        cache_ref = &mut **ptr;
    }

    let ptype_str = ffi_string::const_cchar_to_string(ptype);
    part = cache_ref.get_part(ptype_str.as_str(), ipn);
    
    return Box::into_raw(Box::new(Box::into_raw(Box::new(part))));
}

#[no_mangle]
pub extern "C" fn add_bom( ptr: *mut *mut data::DataCache, bom: *mut *mut boms::Bom ) -> bool {
    if ptr.is_null() {
        return false;
    }

    if bom.is_null() {
        return false;
    }
    
    let cache_ref: &mut data::DataCache;
    unsafe{
        cache_ref = &mut **ptr;
    }

    let bom_ref: &mut boms::Bom;
    unsafe{
        bom_ref = &mut **bom;
    }

    cache_ref.add_bom(bom_ref.clone());
    
    return true;
}

#[no_mangle]
pub extern "C" fn rm_bom( ptr: *mut *mut data::DataCache, ipn: u64 ) -> bool {
    if ptr.is_null() {
        return false;
    }
    
    let cache_ref: &mut data::DataCache;
    unsafe{
        cache_ref = &mut **ptr;
    }

    cache_ref.rm_bom(ipn);
    
    return true;
}

#[no_mangle]
pub extern "C" fn get_bom( ptr: *mut *mut data::DataCache, ipn: u64 ) -> *mut *mut boms::Bom {
    let bom: boms::Bom;

    if ptr.is_null() {
        return ptr::null_mut();
    }
    
    let cache_ref: &mut data::DataCache;
    unsafe{
        cache_ref = &mut **ptr;
    }

    bom = cache_ref.get_bom(ipn);
    
    return Box::into_raw(Box::new(Box::into_raw(Box::new(bom))));
}

#[no_mangle]
pub extern "C" fn add_prj( ptr: *mut *mut data::DataCache, prj: *mut *mut prjs::Prj ) -> bool {
    if ptr.is_null() {
        return false;
    }

    if prj.is_null() {
        return false;
    }
    
    let cache_ref: &mut data::DataCache;
    unsafe{
        cache_ref = &mut **ptr;
    }

    let prj_ref: &mut prjs::Prj;
    unsafe{
        prj_ref = &mut **prj;
    }

    cache_ref.add_prj(prj_ref.clone());
    
    return true;
}

#[no_mangle]
pub extern "C" fn get_all_toplevel_prj( ptr: *mut *mut data::DataCache, mut prjs: *mut *mut Vec<prjs::Prj>, len: *mut usize ) -> bool {
    if ptr.is_null() || prjs.is_null() {
        return false;
    }

    let cache_ref: &mut data::DataCache;
    unsafe{
        cache_ref = &mut **ptr;
    }

    let mut tmp_vec: Vec<prjs::Prj> = cache_ref.get_all_toplevel_prj();
    tmp_vec.shrink_to_fit();
    unsafe {
        *len = tmp_vec.len();
    }
    /* Save the vector to an outside pointer */
    prjs = Box::into_raw(Box::new(Box::into_raw(Box::new(tmp_vec))));
    
    return true;
}

/// Free the toplevel project vector
#[no_mangle]
pub extern "C" fn free_toplevel_prj_vec( ptr: *mut *mut Vec<prjs::Prj> ) -> bool {
    if ptr.is_null() {
        return false;
    }
    unsafe {
        let vector = Box::from_raw(ptr);
        let _ = Box::from_raw(*vector);
    }
    return true;
}


#[no_mangle]
pub extern "C" fn rm_prj( ptr: *mut *mut data::DataCache, ipn: u64 ) -> bool {
    if ptr.is_null() {
        return false;
    }
    
    let cache_ref: &mut data::DataCache;
    unsafe{
        cache_ref = &mut **ptr;
    }

    cache_ref.rm_prj(ipn);
    
    return true;
}

#[no_mangle]
pub extern "C" fn get_prj( ptr: *mut *mut data::DataCache, ipn: u64 ) -> *mut *mut prjs::Prj {
    let prj: prjs::Prj;

    if ptr.is_null() {
        return ptr::null_mut();
    }
    
    let cache_ref: &mut data::DataCache;
    unsafe{
        cache_ref = &mut **ptr;
    }

    prj = cache_ref.get_prj(ipn);
    
    return Box::into_raw(Box::new(Box::into_raw(Box::new(prj))));
}

#[no_mangle]
pub extern "C" fn add_inv( ptr: *mut *mut data::DataCache, inv: *mut *mut invs::Inv ) -> bool {
    if ptr.is_null() {
        return false;
    }

    if inv.is_null() {
        return false;
    }
    
    let cache_ref: &mut data::DataCache;
    unsafe{
        cache_ref = &mut **ptr;
    }

    let inv_ref: &mut invs::Inv;
    unsafe{
        inv_ref = &mut **inv;
    }

    cache_ref.add_inv(inv_ref.clone());
    
    return true;
}

#[no_mangle]
pub extern "C" fn rm_inv( ptr: *mut *mut data::DataCache, name: *const c_char ) -> bool {
    if ptr.is_null() {
        return false;
    }
    
    let cache_ref: &mut data::DataCache;
    unsafe{
        cache_ref = &mut **ptr;
    }

    let name_str = ffi_string::const_cchar_to_string(name);

    cache_ref.rm_inv(name_str.as_str());
    
    return true;
}

#[no_mangle]
pub extern "C" fn get_inv( ptr: *mut *mut data::DataCache, name: *const c_char ) -> *mut *mut invs::Inv {
    let inv: invs::Inv;

    if ptr.is_null() {
        return ptr::null_mut();
    }
    
    let cache_ref: &mut data::DataCache;
    unsafe{
        cache_ref = &mut **ptr;
    }

    let name_str = ffi_string::const_cchar_to_string(name);

    inv = cache_ref.get_inv(name_str.as_str());
    
    return Box::into_raw(Box::new(Box::into_raw(Box::new(inv))));
}