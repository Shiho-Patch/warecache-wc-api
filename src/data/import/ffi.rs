#![allow(unused_assignments)]

use std::{ffi::c_char, ptr};
use crate::ffi_string;
// use super::*;
use crate::{data}; //, parts, boms};
use super::bom_csv::BomCsvLine;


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


/* ── BomCsvLine: parse-only CSV (no cache interaction) ───────────────────── */

#[no_mangle]
pub extern "C" fn parse_bom_csv_file(file: *mut c_char, lines_out: *mut *mut *mut *mut BomCsvLine, err_out: *mut *mut c_char) -> usize {
    if file.is_null() || lines_out.is_null() {
        return 0;
    }

    let file_str = ffi_string::const_cchar_to_string(file);

    match super::bom_csv::parse_csv_bom_lines(&file_str) {
        Ok(v) => {
            let (ptr, len) = ffi_string::vec_to_tptr(v);
            unsafe {
                *lines_out = ptr;
            }
            return len;
        },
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

#[no_mangle]
pub extern "C" fn bom_csv_line_get_mfg(ptr: *mut *mut BomCsvLine) -> *mut *mut c_char {
    if ptr.is_null() {
        return ptr::null_mut();
    }

    let line_ref: &mut BomCsvLine;
    unsafe {
        line_ref = &mut **ptr;
    }
    return ffi_string::string_to_cchar_ptr(line_ref.mfg.clone());
}

#[no_mangle]
pub extern "C" fn bom_csv_line_get_mpn(ptr: *mut *mut BomCsvLine) -> *mut *mut c_char {
    if ptr.is_null() {
        return ptr::null_mut();
    }

    let line_ref: &mut BomCsvLine;
    unsafe {
        line_ref = &mut **ptr;
    }
    return ffi_string::string_to_cchar_ptr(line_ref.mpn.clone());
}

#[no_mangle]
pub extern "C" fn bom_csv_line_get_ptype(ptr: *mut *mut BomCsvLine) -> *mut *mut c_char {
    if ptr.is_null() {
        return ptr::null_mut();
    }

    let line_ref: &mut BomCsvLine;
    unsafe {
        line_ref = &mut **ptr;
    }
    return ffi_string::string_to_cchar_ptr(line_ref.ptype.clone());
}

#[no_mangle]
pub extern "C" fn bom_csv_line_get_quantity(ptr: *mut *mut BomCsvLine) -> i64 {
    if ptr.is_null() {
        return 0;
    }

    let line_ref: &mut BomCsvLine;
    unsafe {
        line_ref = &mut **ptr;
    }
    return line_ref.quantity;
}

#[no_mangle]
pub extern "C" fn bom_csv_line_get_line_number(ptr: *mut *mut BomCsvLine) -> i64 {
    if ptr.is_null() {
        return 0;
    }

    let line_ref: &mut BomCsvLine;
    unsafe {
        line_ref = &mut **ptr;
    }
    return line_ref.line_number;
}

#[no_mangle]
pub extern "C" fn free_bom_csv_line_vec(ptr: *mut *mut *mut BomCsvLine, len: usize) -> bool {
    if ptr.is_null() {
        return false;
    }

    return ffi_string::free_vec(ptr, len);
}


#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_bom_csv_line_getters_null() {
        let null_ptr: *mut *mut BomCsvLine = ptr::null_mut();
        assert!(bom_csv_line_get_mfg(null_ptr).is_null());
        assert!(bom_csv_line_get_mpn(null_ptr).is_null());
        assert!(bom_csv_line_get_ptype(null_ptr).is_null());
        assert_eq!(bom_csv_line_get_quantity(null_ptr), 0);
        assert_eq!(bom_csv_line_get_line_number(null_ptr), 0);
    }

    #[test]
    fn test_parse_bom_csv_file_null() {
        let mut lines_out: *mut *mut *mut BomCsvLine = ptr::null_mut();
        let mut err_out: *mut c_char = ptr::null_mut();
        let result = parse_bom_csv_file(ptr::null_mut(), &mut lines_out, &mut err_out);
        assert_eq!(result, 0);
    }

    #[test]
    fn test_free_bom_csv_line_vec_null() {
        assert!(!free_bom_csv_line_vec(ptr::null_mut(), 0));
    }
}
