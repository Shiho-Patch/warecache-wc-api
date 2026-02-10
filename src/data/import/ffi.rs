#![allow(unused_assignments)]

use std::{ffi::c_char};
use crate::ffi_string;
// use super::*;
use crate::{data}; //, parts, boms};


#[no_mangle]
pub extern "C" fn import_part_csv(ptr: *mut *mut data::DataCache, ptype: *mut c_char, file: *mut c_char ) -> bool {
    if ptr.is_null() || file.is_null() || ptype.is_null() {
        return false;
    }

    let cache_ref: &mut data::DataCache;
    unsafe {
        cache_ref = &mut **ptr;
    }

    let file_str = ffi_string::const_cchar_to_string(file);
    let ptype_str = ffi_string::const_cchar_to_string(ptype);

    match super::part_csv::import_csv_parts(cache_ref, &ptype_str, &file_str) {
        Ok(_) => return true,
        Err(e) => {
            eprintln!("[wc-api] import_csv_parts failed: {}", e);
            return false;
        }
    }
}

#[no_mangle]
pub extern "C" fn import_bom_csv(ptr: *mut *mut data::DataCache, name: *mut c_char, version: *mut c_char, file: *mut c_char, project_ipn: i32, err_out: *mut *mut c_char ) -> u64 {
    if ptr.is_null() || file.is_null() || version.is_null() || name.is_null() {
        return 0;
    }

    let cache_ref: &mut data::DataCache;
    unsafe {
        cache_ref = &mut **ptr;
    }

    let file_str = ffi_string::const_cchar_to_string(file);
    let name_str = ffi_string::const_cchar_to_string(name);
    let version_str = ffi_string::const_cchar_to_string(version);

    match super::bom_csv::import_csv_bom(cache_ref, &name_str, &version_str, &file_str, project_ipn as i64) {
        Ok(v) => return v as u64,
        Err(e) => {
            if !err_out.is_null() {
                unsafe {
                    *err_out = ffi_string::string_to_cchar(e);
                }
            }
            return 0;
        }
    }
}
