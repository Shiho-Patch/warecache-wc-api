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