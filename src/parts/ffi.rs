use std::{ffi::c_char, ptr};
use crate::parts;
use crate::lifecycle::Lifecycle;
use crate::ffi_string;
use rust_decimal::prelude::ToPrimitive;

#[no_mangle]
pub extern "C" fn new_part(
        //part: *mut *mut parts::Part,
        q: u64,
        status: u64,
        mpn: *const c_char,
        mfg: *const c_char,
        ptype: *const c_char,
    ) -> *mut *mut parts::Part {

    if mpn.is_null() || mfg.is_null() || ptype.is_null() {
        return std::ptr::null_mut();
    }

    let part: *mut *mut parts::Part;

    let mfg_string = ffi_string::const_cchar_to_string(mfg);
    let mpn_string = ffi_string::const_cchar_to_string(mpn);
    let ptype_string = ffi_string::const_cchar_to_string(ptype);

    let part_data = parts::Part::new(
        0,
        q as i64,
        (status as i64).into(),
        ptype_string,
        mfg_string,
        mpn_string
    );

    part =  Box::into_raw(Box::new(Box::into_raw(Box::new(part_data))));
    return part;
}

#[no_mangle]
pub extern "C" fn free_part( ptr: *mut *mut parts::Part  ) -> bool {
    if ptr.is_null() {
        return false;
    }
    unsafe {
        let reference = Box::from_raw(ptr);
        if (*reference).is_null() {
            return false;
        }
        else {
            let _ = Box::from_raw(*reference);
        }
    }
    return true;
}

#[no_mangle]
pub extern "C" fn free_part_vec( ptr: *mut *mut *mut parts::Part, len: usize ) -> bool {
    if ptr.is_null() {
        return false;
    }

    return ffi_string::free_vec(ptr, len);
}

/* Serialize the part */
#[no_mangle]
pub extern "C" fn part_to_json( ptr: *mut *mut parts::Part, string: *mut *mut c_char ) -> usize {
    unsafe {
        if ptr.is_null() || (*ptr).is_null() {
            return 0;
        }
    }
    let tmp_string;
    unsafe {
        let ptrcpy = (**ptr).clone();
        tmp_string = parts::Part::to_json(&ptrcpy);
    }
    let cstring = std::ffi::CString::new(tmp_string).unwrap();


    let length = cstring.as_bytes_with_nul().len();

    if string.is_null() {
        return 0;
    }
    unsafe {
        *string = cstring.into_raw();
    }

    return length;
}

/// Convert from JSON to part struct
#[no_mangle]
pub extern "C" fn part_from_json( json: *mut *mut c_char ) -> *mut *mut parts::Part {
    let json_string = ffi_string::cchar_ptr_to_string( json );

    match parts::Part::from_json(&json_string){
        Ok(part) => Box::into_raw(Box::new(Box::into_raw(Box::new(part)))),
        Err(e) => {
            print!("JSON Parsing failed: {}", e);
            Box::into_raw(Box::new(ptr::null_mut()))
        }
    }
}

/// Get ipn for part
#[no_mangle]
pub extern "C" fn part_get_ipn( ptr: *mut *mut parts::Part) -> u64 {
    if ptr.is_null() {
        return 0;
    }

    let part_ref: &mut parts::Part;
    unsafe{
        part_ref = &mut **ptr;
    }
    return part_ref.ipn as u64;
}

/// Set ipn for part
#[no_mangle]
pub extern "C" fn part_set_ipn( ptr: *mut *mut parts::Part, ipn: u64) -> bool {
    if ptr.is_null() {
        return false;
    }

    let part_ref: &mut parts::Part;
    unsafe{
        part_ref = &mut **ptr;
    }
    part_ref.ipn = ipn as i64;
    return true;
}

/// Get part satus for part
#[no_mangle]
pub extern "C" fn part_get_status( ptr: *mut *mut parts::Part) -> Lifecycle {
    if ptr.is_null() {
        return Lifecycle::Unknown;
    }

    let part_ref: &mut parts::Part;
    unsafe{
        part_ref = &mut **ptr;
    }
    return part_ref.lifecycle.clone();
}

/// Set part status for part
#[no_mangle]
pub extern "C" fn part_set_status( ptr: *mut *mut parts::Part, status: Lifecycle) -> bool {
    if ptr.is_null() {
        return false;
    }

    let part_ref: &mut parts::Part;
    unsafe{
        part_ref = &mut **ptr;
    }
    part_ref.lifecycle = status;
    return true;
}

/// Get ptype for part
#[no_mangle]
pub extern "C" fn part_get_ptype( ptr: *mut *mut parts::Part) -> *mut *mut c_char {
    if ptr.is_null() {
        return ptr::null_mut();
    }

    let part_ref: &mut parts::Part;
    unsafe{
        part_ref = &mut **ptr;
    }
    return ffi_string::string_to_cchar_ptr(part_ref.ptype.clone());
}

/// Set ptype for part
#[no_mangle]
pub extern "C" fn part_set_ptype( ptr: *mut *mut parts::Part, ptype: *mut *mut c_char) -> bool {
    if ptr.is_null() {
        return false;
    }

    let part_ref: &mut parts::Part;
    unsafe{
        part_ref = &mut **ptr;
    }

    part_ref.ptype = ffi_string::cchar_ptr_to_string(ptype);
    return true;
}

/// Get mfg for part
#[no_mangle]
pub extern "C" fn part_get_mfg( ptr: *mut *mut parts::Part) -> *mut *mut c_char {
    if ptr.is_null() {
        return ptr::null_mut();
    }

    let part_ref: &mut parts::Part;
    unsafe{
        part_ref = &mut **ptr;
    }
    return ffi_string::string_to_cchar_ptr(part_ref.mfg.clone());
}

/// Set mfg for part
#[no_mangle]
pub extern "C" fn part_set_mfg( ptr: *mut *mut parts::Part, mfg: *mut *mut c_char) -> bool {
    if ptr.is_null() {
        return false;
    }

    let part_ref: &mut parts::Part;
    unsafe{
        part_ref = &mut **ptr;
    }

    part_ref.mfg = ffi_string::cchar_ptr_to_string(mfg);
    return true;
}

/// Get ptype for part
#[no_mangle]
pub extern "C" fn part_get_mpn( ptr: *mut *mut parts::Part) -> *mut *mut c_char {
    if ptr.is_null() {
        return ptr::null_mut();
    }

    let part_ref: &mut parts::Part;
    unsafe{
        part_ref = &mut **ptr;
    }
    return ffi_string::string_to_cchar_ptr(part_ref.mpn.clone());
}

/// Set mpn for part
#[no_mangle]
pub extern "C" fn part_set_mpn( ptr: *mut *mut parts::Part, mpn: *mut *mut c_char) -> bool {
    if ptr.is_null() {
        return false;
    }

    let part_ref: &mut parts::Part;
    unsafe{
        part_ref = &mut **ptr;
    }

    part_ref.mpn = ffi_string::cchar_ptr_to_string(mpn);
    return true;
}


/// Add info field to part
#[no_mangle]
pub extern "C" fn part_add_info( ptr: *mut *mut parts::Part, k: *const c_char, v: *const c_char) -> bool {
    if ptr.is_null() {
        return false;
    }

    let part_ref: &mut parts::Part;
    unsafe{
        part_ref = &mut **ptr;
    }
    let k_str = ffi_string::const_cchar_to_string(k);
    let v_str= ffi_string::const_cchar_to_string(v);

    //parts::Part::add_info(part_ref, k_str.as_str(), v_str.as_str());
    part_ref.add_info(k_str.as_str(), v_str.as_str());
    return true;
}

#[no_mangle]
pub extern "C" fn part_rm_info( ptr: *mut *mut parts::Part, k: *const c_char) -> bool {
    if ptr.is_null() {
        return false;
    }

    let part_ref: &mut parts::Part;
    unsafe{
        part_ref = &mut **ptr;
    }
    let k_str = ffi_string::const_cchar_to_string(k);

    parts::Part::rm_info(part_ref, k_str.as_str());
    return true;
}

#[no_mangle]
pub extern "C" fn part_get_info_val( ptr: *mut *mut parts::Part, k: *const c_char) -> *mut *mut c_char {
    if ptr.is_null() {
        return ptr::null_mut();
    }

    let part_ref: &mut parts::Part;
    unsafe{
        part_ref = &mut **ptr;
    }
    let k_str =ffi_string::const_cchar_to_string(k);
    match part_ref.get_info(&k_str) {
        Some(v) => ffi_string::string_to_cchar_ptr(v.to_string()),
        None => ptr::null_mut()
    }
}

#[no_mangle]
pub extern "C" fn part_get_info_keys( ptr: *mut *mut parts::Part, keys: *mut *mut *mut c_char) -> usize {
    if ptr.is_null() || keys.is_null() {
        return 0;
    }

    let part_ref: &mut parts::Part;
    unsafe{
        part_ref = &mut **ptr;
    }

    let key_strings = part_ref.get_all_info_keys();

    let retval = ffi_string::string_vec_to_cchar_ptr(key_strings);
    unsafe {
        *keys = retval.0;
    }
    return retval.1;

}

/// Get number of distributors available
#[no_mangle]
pub extern "C" fn part_info_get_len(ptr: *mut *mut parts::Part) -> usize {
    if ptr.is_null() {
        return 0;
    }

    let part_ref: &mut parts::Part;
    unsafe{
        part_ref = &mut **ptr;
    }

    return part_ref.info.len();

}

/// Add distributor to part
#[no_mangle]
pub extern "C" fn part_add_dist( ptr: *mut *mut parts::Part, name: *const c_char, pn: *const c_char) -> bool {
    if ptr.is_null() {
        return false;
    }

    let part_ref: &mut parts::Part;
    unsafe{
        part_ref = &mut **ptr;
    }
    let name_str = ffi_string::const_cchar_to_string(name);
    let pn_str = ffi_string::const_cchar_to_string(pn);
    let new_dist = parts::DistPart::new(name_str.as_str(), pn_str.as_str());

    parts::Part::add_dist(part_ref, name_str.as_str(), new_dist);
    return true;
}

/// Remove distributor from part
#[no_mangle]
pub extern "C" fn part_rm_dist( ptr: *mut *mut parts::Part, name: *const c_char) -> bool {
    if ptr.is_null() {
        return false;
    }

    let part_ref: &mut parts::Part;
    unsafe{
        part_ref = &mut **ptr;
    }
    let name_str = ffi_string::const_cchar_to_string(name);

    parts::Part::rm_dist(part_ref, name_str.as_str());
    return true;
}

/* Add new price break to part */
#[no_mangle]
pub extern "C" fn part_dist_add_pb( ptr: *mut *mut parts::Part, name: *const c_char, price: f64, q: u64) -> bool {
    if ptr.is_null() {
        return false;
    }

    let part_ref: &mut parts::Part;
    unsafe{
        part_ref = &mut **ptr;
    }
    let name_str = ffi_string::const_cchar_to_string(name);


    part_ref.add_dist_price(name_str.as_str(), price, q as i64);

    return true;
}

/// Remove price break to part
#[no_mangle]
pub extern "C" fn part_dist_rm_pb( ptr: *mut *mut parts::Part, name: *const c_char, q: u64) -> bool {
    if ptr.is_null() {
        return false;
    }

    let part_ref: &mut parts::Part;
    unsafe{
        part_ref = &mut **ptr;
    }
    let name_str = ffi_string::const_cchar_to_string(name);


    part_ref.rm_dist_price(name_str.as_str(), q as i64);

    return true;
}

/// Get distributor price break info
#[no_mangle]
pub extern "C" fn part_dist_get_pb( ptr: *mut *mut parts::Part, name: *const c_char, q: u64) -> f64 {
    if ptr.is_null() {
        return 0.0;
    }

    let part_ref: &mut parts::Part;
    unsafe{
        part_ref = &mut **ptr;
    }
    let name_str = ffi_string::const_cchar_to_string(name);

    let dist = match part_ref.dist.get(name_str.as_str()) {
        Some(v) => v,
        None => return 0.0
    };
    match dist.get_price(q as i64){
        Some(v) => return v.to_f64().unwrap_or(0.0),
        None => return 0.0
    }

}

/// Get number of distributors available
#[no_mangle]
pub extern "C" fn part_dist_get_len(ptr: *mut *mut parts::Part) -> usize {
    if ptr.is_null() {
        return 0;
    }

    let part_ref: &mut parts::Part;
    unsafe{
        part_ref = &mut **ptr;
    }

    return part_ref.dist.len();

}

/// Get array of distributor names available
#[no_mangle]
pub extern "C" fn part_dist_get_names(ptr: *mut *mut parts::Part) -> *mut *mut c_char {
    if ptr.is_null() {
        return ptr::null_mut();
    }

    let part_ref: &mut parts::Part;
    unsafe{
        part_ref = &mut **ptr;
    }

    //let dist_names: Vec<*mut c_char> = part_ref.dist.iter().map(|x| std::ffi::CString::new(x.0.clone()).unwrap().into_raw() ).collect();
    // dist_names.shrink_to_fit();
    // return dist_names.as_mut_ptr();

    let dist_names = part_ref.dist.iter().map(|x| x.0.clone()).collect();

    return ffi_string::string_vec_to_cchar_ptr(dist_names).0;

}

/// Get distributor part number
#[no_mangle]
pub extern "C" fn part_get_dist_pn( ptr: *mut *mut parts::Part, dist_name: *const c_char) -> *mut *mut c_char {
    if ptr.is_null() {
        return ptr::null_mut();
    }

    let part_ref: &mut parts::Part;
    unsafe{
        part_ref = &mut **ptr;
    }
    let dist_name_str =ffi_string::const_cchar_to_string(dist_name);

    let dist = match part_ref.dist.get(&dist_name_str) {
        Some(v) => v.clone(),
        None => return ptr::null_mut()
    };
    return ffi_string::string_to_cchar_ptr(dist.dist_pn.clone());
}

/// Get distributor price break lengths
#[no_mangle]
pub extern "C" fn part_get_dist_pb_len( ptr: *mut *mut parts::Part, dist_name: *const c_char) -> usize{
    if ptr.is_null() {
        return 0;
    }

    let part_ref: &mut parts::Part;
    unsafe{
        part_ref = &mut **ptr;
    }
    let dist_name_str =ffi_string::const_cchar_to_string(dist_name);

    let dist = match part_ref.dist.get(&dist_name_str) {
        Some(v) => v.clone(),
        None => return 0
    };
    return dist.prices.len();
}

/// Get array of distributor price break quantities
#[no_mangle]
pub extern "C" fn part_dist_get_pb_quantities(ptr: *mut *mut parts::Part, dist_name: *const c_char, q: *mut *mut u64) -> usize {
    if ptr.is_null() || q.is_null() {
        return 0;
    }

    let part_ref: &mut parts::Part;
    unsafe{
        part_ref = &mut **ptr;
    }
    let dist_name_str =ffi_string::const_cchar_to_string(dist_name);
    let dist = match part_ref.dist.get(&dist_name_str) {
        Some(v) => v.clone(),
        None => return 0
    };
    let pb_prices: Vec<u64> = dist.get_quantities().into_iter().map(|x| x as u64).collect();

    let retval = ffi_string::vec_to_ptr::<u64>(pb_prices);
    unsafe {
        *q = retval.0;
    }
    return retval.1;

}



// Inv type removed - part_add_inv, part_rm_inv, part_get_inv_q removed

#[deprecated]
#[no_mangle]
pub extern "C" fn part_get_q( ptr: *mut *mut parts::Part) -> u64 {
    if ptr.is_null() {
        return 0;
    }

    let part_ref: &mut parts::Part;
    unsafe{
        part_ref = &mut **ptr;
    }

    return part_ref.q as u64;
}

/// Get minmum order quantity for specific distributor
#[no_mangle]
pub extern "C" fn part_dist_get_moq(ptr: *mut *mut parts::Part, dist_name: *const c_char) -> u64 {
    if ptr.is_null() || dist_name.is_null() {
        return 0;
    }

    let part_ref: &mut parts::Part;
    unsafe{
        part_ref = &mut **ptr;
    }
    let dist_name_str =ffi_string::const_cchar_to_string(dist_name);
    let dist = match part_ref.dist.get(&dist_name_str) {
        Some(v) => v.clone(),
        None => return 0
    };
    return dist.calc_moq() as u64
}

/// Get minimum order quantity for all distributors. Return distributor name and the quantity required
#[no_mangle]
pub extern "C" fn part_get_moq(ptr: *mut *mut parts::Part, dist_name: *mut *mut c_char) -> u64 {
    if ptr.is_null() || dist_name.is_null() {
        return 0;
    }

    let part_ref: &mut parts::Part;
    unsafe{
        part_ref = &mut **ptr;
    }
    let (name, q) = match part_ref.get_moq() {
        Some(v) => v,
        None => return 0
    };

    let dist_name_ffi = ffi_string::string_to_cchar(name);
    unsafe {
        *dist_name = dist_name_ffi;
    }
    return q as u64;
}


#[no_mangle]
pub extern "C" fn part_vec_sort_ipn(ptr: *mut *mut *mut parts::Part, len: usize) {
    if ptr.is_null() || len == 0 {
        return;
    }
    unsafe {
        let slice = std::slice::from_raw_parts_mut(ptr, len);
        slice.sort_by(|a, b| {
            let pa = &***a;
            let pb = &***b;
            if pa.ptype == pb.ptype {
                pa.ipn.cmp(&pb.ipn)
            }
            else {
                pa.ptype.cmp(&pb.ptype)
            }
        });
    }
}

#[no_mangle]
pub extern "C" fn part_vec_sort_mfg(ptr: *mut *mut *mut parts::Part, len: usize) {
    if ptr.is_null() || len == 0 {
        return;
    }
    unsafe {
        let slice = std::slice::from_raw_parts_mut(ptr, len);
        slice.sort_by(|a, b| {
            let pa = &***a;
            let pb = &***b;
            if pa.ptype == pb.ptype {
                pa.mfg.cmp(&pb.mfg)
            }
            else {
                pa.ptype.cmp(&pb.ptype)
            }
        });
    }
}

#[no_mangle]
pub extern "C" fn part_vec_sort_mpn(ptr: *mut *mut *mut parts::Part, len: usize) {
    if ptr.is_null() || len == 0 {
        return;
    }
    unsafe {
        let slice = std::slice::from_raw_parts_mut(ptr, len);
        slice.sort_by(|a, b| {
            let pa = &***a;
            let pb = &***b;
            if pa.ptype == pb.ptype {
                pa.mpn.cmp(&pb.mpn)
            }
            else {
                pa.ptype.cmp(&pb.ptype)
            }
        });
    }
}

#[no_mangle]
pub extern "C" fn part_vec_sort_status(ptr: *mut *mut *mut parts::Part, len: usize) {
    if ptr.is_null() || len == 0 {
        return;
    }
    unsafe {
        let slice = std::slice::from_raw_parts_mut(ptr, len);
        slice.sort_by(|a, b| {
            let pa = &***a;
            let pb = &***b;
            if pa.ptype == pb.ptype {
                if pa.lifecycle == pb.lifecycle {
                    pa.ipn.cmp(&pb.ipn)
                }
                else {
                    pa.lifecycle.cmp(&pb.lifecycle)
                }
            }
            else {
                pa.ptype.cmp(&pb.ptype)
            }
        });
    }
}

/// Get time_created as epoch seconds
#[no_mangle]
pub extern "C" fn part_get_time_created( ptr: *mut *mut parts::Part) -> u64 {
    if ptr.is_null() {
        return 0;
    }

    let part_ref: &parts::Part;
    unsafe{
        part_ref = & **ptr;
    }
    return part_ref.time_created.timestamp() as u64;
}

/// Get time_modified as epoch seconds
#[no_mangle]
pub extern "C" fn part_get_time_modified( ptr: *mut *mut parts::Part) -> u64 {
    if ptr.is_null() {
        return 0;
    }

    let part_ref: &parts::Part;
    unsafe{
        part_ref = & **ptr;
    }
    return part_ref.time_modified.timestamp() as u64;
}

/// Get prj_version string, or null if not linked to a project
#[no_mangle]
pub extern "C" fn part_get_prj_version( ptr: *mut *mut parts::Part) -> *mut *mut c_char {
    if ptr.is_null() {
        return ptr::null_mut();
    }

    let part_ref: &parts::Part;
    unsafe{
        part_ref = & **ptr;
    }
    match &part_ref.prj_version {
        Some(v) => ffi_string::string_to_cchar_ptr(v.clone()),
        None => ptr::null_mut()
    }
}

/// Get prj_ipn, or -1 if not linked to a project
#[no_mangle]
pub extern "C" fn part_get_prj_ipn( ptr: *mut *mut parts::Part) -> i64 {
    if ptr.is_null() {
        return -1;
    }

    let part_ref: &parts::Part;
    unsafe{
        part_ref = & **ptr;
    }
    match part_ref.prj_ipn {
        Some(v) => v,
        None => -1
    }
}

/// Get lifecycle as i64 numeric value
#[no_mangle]
pub extern "C" fn part_get_lifecycle( ptr: *mut *mut parts::Part) -> i64 {
    if ptr.is_null() {
        return -1;
    }

    let part_ref: &parts::Part;
    unsafe{
        part_ref = & **ptr;
    }
    let val: i64 = part_ref.lifecycle.clone().into();
    return val;
}


/// Validate a part's info fields against expected keys.
/// Returns NULL if valid, or a double-boxed PartValidationResult if errors exist.
#[no_mangle]
pub extern "C" fn validate_part_info(
    part: *mut *mut parts::Part,
    expected_keys: *mut *mut c_char,
    num_keys: usize,
) -> *mut *mut parts::PartValidationResult {
    if part.is_null() || (num_keys > 0 && expected_keys.is_null()) {
        return ptr::null_mut();
    }

    let part_ref: &parts::Part;
    unsafe {
        if (*part).is_null() {
            return ptr::null_mut();
        }
        part_ref = &**part;
    }

    let mut keys = Vec::with_capacity(num_keys);
    for i in 0..num_keys {
        unsafe {
            let key_ptr = *expected_keys.add(i);
            if key_ptr.is_null() {
                continue;
            }
            keys.push(ffi_string::const_cchar_to_string(key_ptr));
        }
    }

    match parts::validate_info_keys(part_ref, &keys) {
        None => ptr::null_mut(),
        Some(result) => Box::into_raw(Box::new(Box::into_raw(Box::new(result)))),
    }
}

/// Get the error message for a specific field from a validation result.
/// Returns NULL if no error for that field, or a double-boxed string with the error message.
/// Borrows both arguments — no ownership transfer.
#[no_mangle]
pub extern "C" fn validation_result_get_field_error(
    result: *mut *mut parts::PartValidationResult,
    field: *const c_char,
) -> *mut *mut c_char {
    if result.is_null() || field.is_null() {
        return ptr::null_mut();
    }

    let result_ref: &parts::PartValidationResult;
    unsafe {
        if (*result).is_null() {
            return ptr::null_mut();
        }
        result_ref = &**result;
    }

    let field_str = ffi_string::const_cchar_to_string(field);
    match result_ref.get_field_error(&field_str) {
        Some(err) => ffi_string::string_to_cchar_ptr(err.clone()),
        None => ptr::null_mut(),
    }
}

/// Get the number of errors in a validation result.
#[no_mangle]
pub extern "C" fn validation_result_error_count(
    result: *mut *mut parts::PartValidationResult,
) -> usize {
    if result.is_null() {
        return 0;
    }

    let result_ref: &parts::PartValidationResult;
    unsafe {
        if (*result).is_null() {
            return 0;
        }
        result_ref = &**result;
    }

    result_ref.error_count()
}

/// Get all field names that have errors. Out-param pattern — writes array pointer to `fields`.
/// Returns the number of error fields.
#[no_mangle]
pub extern "C" fn validation_result_get_error_fields(
    result: *mut *mut parts::PartValidationResult,
    fields: *mut *mut *mut c_char,
) -> usize {
    if result.is_null() || fields.is_null() {
        return 0;
    }

    let result_ref: &parts::PartValidationResult;
    unsafe {
        if (*result).is_null() {
            return 0;
        }
        result_ref = &**result;
    }

    let field_names = result_ref.error_fields();
    let retval = ffi_string::string_vec_to_cchar_ptr(field_names);
    unsafe {
        *fields = retval.0;
    }
    retval.1
}

/// Free a PartValidationResult. Delegates to free_dptr.
#[no_mangle]
pub extern "C" fn free_validation_result(
    result: *mut *mut parts::PartValidationResult,
) -> bool {
    ffi_string::free_dptr(result)
}

#[cfg(test)]
mod tests {

    use super::*;

    #[test]
    fn ffi_new_part() {
        let mpn_cstr=std::ffi::CString::new("ADA4530-1").unwrap().into_raw();
        let mfg_cstr = std::ffi::CString::new("Analog Devices").unwrap().into_raw();
        let ptype_cstr = std::ffi::CString::new("opamp").unwrap().into_raw();
        let result = new_part( 100, 1, mpn_cstr, mfg_cstr, ptype_cstr);
        assert_ne!( result.is_null(), true );

        let p: parts::Part;
        unsafe {
            let ptr = Box::from_raw(result);
            p = *Box::from_raw(*ptr);
        }

        assert_eq!(p.q, 100);
        assert_eq!(p.mfg, "Analog Devices");
        assert_eq!(p.mpn, "ADA4530-1");
        assert_eq!(p.ptype, "opamp");
        assert_eq!(p.dist.len(), 0);
        assert_eq!(p.info.len(), 0);
    }


    #[test]
    fn ffi_part_to_json(){
        let ipn = 100;
        let q = 321;
        let lifecycle = Lifecycle::Production;
        let ptype = String::from("opamp");
        let mfg = String::from("Texas Instruments");
        let mpn = String::from("OP07CDR");

        let digikey = parts::DistPart::new("DigiKey", "296-14626-6-ND");

        let mut part = parts::Part::new(ipn, q, lifecycle, ptype, mfg, mpn);

        part.add_dist("DigiKey", digikey);
        part.add_info("GBP", "600 kHz");
        part.add_info("Input Bias Current", "1.8 nA");
        part.add_info("Input Voltage Offset", "60 µV");
        part.add_info("Package", "8-SOIC");


        let expected = part.clone().to_json();

//        let tested: *mut *mut c_char = Box::into_raw(Box::new(std::ffi::CString::new("").unwrap().into_raw()));
        let tested: *mut *mut c_char = Box::into_raw(Box::new(ptr::null_mut()));

        let part_ptr = Box::into_raw(Box::new(Box::into_raw(Box::new(part))));
        let nbytes = part_to_json( part_ptr, tested );

        assert!( nbytes > 0 );


        let result_string = ffi_string::cchar_ptr_to_string(tested);

        assert_eq!(expected, result_string);
    }

    #[test]
    fn ffi_part_from_json(){
        let ipn = 100;
        let q = 321;
        let lifecycle = Lifecycle::Production;
        let ptype = String::from("opamp");
        let mfg = String::from("Texas Instruments");
        let mpn = String::from("OP07CDR");

        let part = parts::Part::new(ipn, q, lifecycle, ptype, mfg, mpn);
        let expected_json = part.clone().to_json();
        let expected = parts::Part::from_json( &expected_json ).unwrap();
        let json_ptr = Box::into_raw(Box::new(std::ffi::CString::new("").unwrap().into_raw()));
        let part_ptr = Box::into_raw(Box::new(Box::into_raw(Box::new(part))));
        let _ = part_to_json( part_ptr, json_ptr );
        let tested: parts::Part;
        unsafe{
            tested = *Box::from_raw(*Box::from_raw(part_from_json(json_ptr)));
        }

        assert_eq!(expected, tested);
    }

    #[test]
    fn ffi_get_info_fields() {
        let ipn = 100;
        let q = 321;
        let lifecycle = Lifecycle::Production;
        let ptype = String::from("opamp");
        let mfg = String::from("Texas Instruments");
        let mpn = String::from("OP07CDR");

        let mut part = parts::Part::new(ipn, q, lifecycle, ptype, mfg, mpn);

        part.add_info("GBP", "600 kHz");
        part.add_info("Input Bias Current", "1.8 nA");
        part.add_info("Input Voltage Offset", "60 µV");
        part.add_info("Package", "8-SOIC");

        let part_ptr = Box::into_raw(Box::new(Box::into_raw(Box::new(part))));
        assert_eq!(ffi_string::cchar_ptr_to_string(part_get_info_val(part_ptr, std::ffi::CString::new("GBP").unwrap().into_raw())), String::from("600 kHz"));
        assert_eq!(ffi_string::cchar_ptr_to_string(part_get_info_val(part_ptr, std::ffi::CString::new("Input Bias Current").unwrap().into_raw())), String::from("1.8 nA"));
        assert_eq!(ffi_string::cchar_ptr_to_string(part_get_info_val(part_ptr, std::ffi::CString::new("Input Voltage Offset").unwrap().into_raw())), String::from("60 µV"));
        assert_eq!(ffi_string::cchar_ptr_to_string(part_get_info_val(part_ptr, std::ffi::CString::new("Package").unwrap().into_raw())), String::from("8-SOIC"));

    }


    #[test]
    fn ffi_get_all_info_fields() {
        let ipn = 100;
        let q = 321;
        let lifecycle = Lifecycle::Production;
        let ptype = String::from("opamp");
        let mfg = String::from("Texas Instruments");
        let mpn = String::from("OP07CDR");

        let mut part = parts::Part::new(ipn, q, lifecycle, ptype, mfg, mpn);

        part.add_info("GBP", "600 kHz");
        part.add_info("Input Bias Current", "1.8 nA");
        part.add_info("Input Voltage Offset", "60 µV");
        part.add_info("Package", "8-SOIC");

        let part_ptr = Box::into_raw(Box::new(Box::into_raw(Box::new(part))));

        assert_eq!(ffi_string::cchar_ptr_to_string(part_get_info_val(part_ptr, std::ffi::CString::new("GBP").unwrap().into_raw())), String::from("600 kHz"));
        assert_eq!(ffi_string::cchar_ptr_to_string(part_get_info_val(part_ptr, std::ffi::CString::new("Input Bias Current").unwrap().into_raw())), String::from("1.8 nA"));
        assert_eq!(ffi_string::cchar_ptr_to_string(part_get_info_val(part_ptr, std::ffi::CString::new("Input Voltage Offset").unwrap().into_raw())), String::from("60 µV"));
        assert_eq!(ffi_string::cchar_ptr_to_string(part_get_info_val(part_ptr, std::ffi::CString::new("Package").unwrap().into_raw())), String::from("8-SOIC"));


        let keys_ptr: *mut *mut *mut c_char = Box::into_raw(Box::new(ptr::null_mut())); //Box::into_raw( Box::new( Box::into_raw( Box::new( vec![0, 1, 2, 3].as_mut_ptr() ) )  ) );


        let len = part_get_info_keys( part_ptr, keys_ptr );

        assert!( !keys_ptr.is_null() );

        let keys = unsafe{ *keys_ptr };


        assert_eq!( len, 4);
        //let key_vec = unsafe { Vec::from_raw_parts(keys, len, len) };
        let key0;
        let key1;
        let key2;
        let key3;
        /* Check each key */
        unsafe {
            key0 = ffi_string::cchar_to_string(*(keys.offset(0)));
            key1 = ffi_string::cchar_to_string(*(keys.offset(1)));
            key2 = ffi_string::cchar_to_string(*(keys.offset(2)));
            key3 = ffi_string::cchar_to_string(*(keys.offset(3)));
        }
        assert_eq!( key0.as_str(), "GBP" );
        assert_eq!( key1.as_str(), "Input Bias Current" );
        assert_eq!( key2.as_str(), "Input Voltage Offset" );
        assert_eq!( key3.as_str(), "Package" );
    }

    #[test]
    fn ffi_part_new_getters() {
        let part = parts::mock_part();
        let part_ptr = Box::into_raw(Box::new(Box::into_raw(Box::new(part))));

        assert!(part_get_time_created(part_ptr) > 0);
        assert!(part_get_time_modified(part_ptr) > 0);
        assert!(part_get_prj_version(part_ptr).is_null());
        assert_eq!(part_get_prj_ipn(part_ptr), -1);
        assert!(part_get_lifecycle(part_ptr) >= 0);

        free_part(part_ptr);
    }

    #[test]
    fn ffi_part_new_getters_null_safety() {
        assert_eq!(part_get_time_created(ptr::null_mut()), 0);
        assert_eq!(part_get_time_modified(ptr::null_mut()), 0);
        assert!(part_get_prj_version(ptr::null_mut()).is_null());
        assert_eq!(part_get_prj_ipn(ptr::null_mut()), -1);
        assert_eq!(part_get_lifecycle(ptr::null_mut()), -1);
    }

    #[test]
    fn ffi_part_setters() {
        let mpn_cstr = std::ffi::CString::new("old").unwrap().into_raw();
        let mfg_cstr = std::ffi::CString::new("old").unwrap().into_raw();
        let ptype_cstr = std::ffi::CString::new("old").unwrap().into_raw();
        let part_ptr = new_part(0, 0, mpn_cstr, mfg_cstr, ptype_cstr);
        assert!(!part_ptr.is_null());

        part_set_ipn(part_ptr, 999);
        assert_eq!(part_get_ipn(part_ptr), 999);

        part_set_status(part_ptr, Lifecycle::Nrnd);
        assert_eq!(part_get_status(part_ptr), Lifecycle::Nrnd);

        free_part(part_ptr);
    }
}
