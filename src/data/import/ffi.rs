#![allow(unused_assignments)]

use std::{ffi::c_char, ptr};
use crate::ffi_string;
use super::*;
use crate::{data, parts, boms};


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

    let _ = super::part_csv::import_csv_parts(cache_ref, &ptype_str, &file_str);

    /* Leaving commented out, unless needed */
    // std::mem::drop(ptype_str);
    // std::mem::drop(file_str);

    return true;
}
