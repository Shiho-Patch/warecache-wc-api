use std::{ffi::c_char, ptr};
use crate::parts;

fn ffi_string_to_cchar( string: String ) -> *mut *mut c_char {
    let cstring = std::ffi::CString::new(string).unwrap();
    return Box::into_raw(Box::new(cstring.into_raw()));
}


fn ffi_cchar_to_string( cchar: *mut c_char ) -> String {
    let tmp_string: String;
    unsafe {
        tmp_string = std::ffi::CString::from_raw(cchar).into_string().unwrap();
    }

    return tmp_string;
}

fn ffi_const_cchar_to_string( cchar: *const c_char ) -> String {
    let tmp_string;
    unsafe {
        tmp_string = std::ffi::CStr::from_ptr(cchar).to_str().unwrap();
    }

    return tmp_string.to_string();
}

fn ffi_cchar_ptr_to_string( cchar: *mut *mut c_char ) -> String {
    let tmp_string: String;
    unsafe {
        tmp_string = std::ffi::CString::from_raw(*cchar).into_string().unwrap();
    }

    return tmp_string;
}

#[no_mangle]
pub extern "C" fn new_part( 
        //part: *mut *mut parts::Part,
        q: u64, 
        status: u64, 
        mpn: *mut c_char, 
        mfg: *mut c_char,
        ptype: *mut c_char,
    ) -> *mut *mut parts::Part {

    let part: *mut *mut parts::Part;

    let mfg_string = ffi_cchar_to_string(mfg);
    let mpn_string = ffi_cchar_to_string(mpn);
    let ptype_string = ffi_cchar_to_string(ptype);

    let part_data = parts::Part::new(
        0,
        q,
        status.into(),
        ptype_string,
        mfg_string,
        mpn_string
    );

    part =  Box::into_raw(Box::new(Box::into_raw(Box::new(part_data))));
    return part; 
}

#[no_mangle]
pub extern "C" fn free_part( ptr: *mut *mut parts::Part  ) -> bool {
    if ptr.is_null(){
        return false;
    }
    unsafe {
        let _ = Box::from_raw(ptr);
    }
    return true;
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
        tmp_string = parts::Part::to_json(ptrcpy);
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

/* Convert from JSON to part struct */
#[no_mangle]
pub extern "C" fn part_from_json( json: *mut *mut c_char ) -> *mut *mut parts::Part {
    let json_string = ffi_cchar_ptr_to_string( json );

    match parts::Part::from_json(&json_string){
        Ok(part) => Box::into_raw(Box::new(Box::into_raw(Box::new(part)))),
        Err(e) => {
            print!("JSON Parsing failed: {}", e);
            Box::into_raw(Box::new(ptr::null_mut()))
        }
    }
}

/* Add info field to part */
#[no_mangle]
pub extern "C" fn part_add_info( ptr: *mut *mut parts::Part, k: *const c_char, v: *const c_char) -> bool {
    if ptr.is_null() {
        return false;
    }
    
    let part_ref: &mut parts::Part;
    unsafe{
        part_ref = &mut **ptr;
    }
    let k_str = ffi_const_cchar_to_string(k);
    let v_str= ffi_const_cchar_to_string(v);
    // unsafe {
    //     k_str = std::ffi::CStr::from_ptr(k).to_str().unwrap();
    //     v_str = std::ffi::CStr::from_ptr(v).to_str().unwrap();
    // }

    parts::Part::add_info(part_ref, k_str.as_str(), v_str.as_str());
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
    let k_str = ffi_const_cchar_to_string(k);
    // unsafe {
    //     k_str = std::ffi::CStr::from_ptr(k).to_str().unwrap();
    // }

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
    let k_str =ffi_const_cchar_to_string(k);
    // unsafe {
    //     k_str = std::ffi::CStr::from_ptr(k).to_str().unwrap();
    // }
    // let info_field = part_ref.info[&k_str].clone();
    // let val = std::ffi::CString::new(info_field).unwrap();
    // let retval = val.as_ptr();
    // return retval;

    let val = part_ref.info[k_str.as_str()].clone();
    //let cstring = std::ffi::CString::new(val).unwrap();
    return ffi_string_to_cchar(val);
    //return cstring.into_raw();
}

/* Add info field to part */
#[no_mangle]
pub extern "C" fn part_dist_new( ptr: *mut *mut parts::Part, name: *const c_char, pn: *const c_char) -> bool {
    if ptr.is_null() {
        return false;
    }
    
    let part_ref: &mut parts::Part;
    unsafe{
        part_ref = &mut **ptr;
    }
    let name_str = ffi_const_cchar_to_string(name);
    let pn_str = ffi_const_cchar_to_string(pn);
    // unsafe {
    //     name_str = std::ffi::CStr::from_ptr(name).to_str().unwrap();
    //     pn_str = std::ffi::CStr::from_ptr(pn).to_str().unwrap();
    // }

    let new_dist = parts::Dist::new(pn_str.as_str());

    parts::Part::add_dist(part_ref, name_str.as_str(), new_dist);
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
    let name_str = ffi_const_cchar_to_string(name);
    // unsafe {
    //     name_str = std::ffi::CStr::from_ptr(name).to_str().unwrap();
    // }

    part_ref.add_dist_price(name_str.as_str(), price, q);

    return true;
}

/* Remove price break to part */
#[no_mangle]
pub extern "C" fn part_dist_rm_pb( ptr: *mut *mut parts::Part, name: *const c_char, q: u64) -> bool {
    if ptr.is_null() {
        return false;
    }
    
    let part_ref: &mut parts::Part;
    unsafe{
        part_ref = &mut **ptr;
    }
    let name_str = ffi_const_cchar_to_string(name);
    // unsafe {
    //     name_str = std::ffi::CStr::from_ptr(name).to_str().unwrap();
    // }

    part_ref.rm_dist_price(name_str.as_str(), q);

    return true;
}

/* Add info field to part */
#[no_mangle]
pub extern "C" fn part_add_inv( ptr: *mut *mut parts::Part, id: u64, q: u64) -> bool {
    if ptr.is_null() {
        return false;
    }
    
    let part_ref: &mut parts::Part;
    unsafe{
        part_ref = &mut **ptr;
    }

    let inv = parts::Inv {
        id: id,
        q: q
    };

    parts::Part::add_inv(part_ref, inv);
    return true;
}

#[no_mangle]
pub extern "C" fn part_rm_inv( ptr: *mut *mut parts::Part, id: u64) -> bool {
    if ptr.is_null() {
        return false;
    }
    
    let part_ref: &mut parts::Part;
    unsafe{
        part_ref = &mut **ptr;
    }

    parts::Part::rm_inv(part_ref, id);
    return true;
}

#[no_mangle]
pub extern "C" fn part_get_inv_q( ptr: *mut *mut parts::Part, k: *const c_char) -> *mut *mut c_char {
    if ptr.is_null() {
        return ptr::null_mut();
    }
    
    let part_ref: &mut parts::Part;
    unsafe{
        part_ref = &mut **ptr;
    }
    let k_str = ffi_const_cchar_to_string(k);
    // unsafe {
    //     k_str = std::ffi::CStr::from_ptr(k).to_str().unwrap();
    // }

    let val = part_ref.info[k_str.as_str()].clone();

    return ffi_string_to_cchar(val);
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
        assert_eq!(p.inv.len(), 0);
    }


    #[test]
    fn ffi_part_to_json(){
        let ipn = 100;
        let q = 321;
        let status = parts::PartStatus::Prod;
        let ptype = String::from("opamp");
        let mfg = String::from("Texas Instruments");
        let mpn = String::from("OP07");

        //let digikey: parts::Dist = parts::Dist::new("296-14626-6-ND");
        let digikey = parts::Dist {
            pn: String::from("296-14626-6-ND"),
            price: Vec::from([
                parts::Price { price: 0.38, q: 1},
                parts::Price { price: 0.263, q: 10},
                parts::Price { price: 0.2344, q: 25},
                parts::Price { price: 0.2024, q: 100},
                parts::Price { price: 0.18724, q: 250},
                parts::Price { price: 0.17806, q: 500},
                parts::Price { price: 0.17051, q: 1000},
            ])
        };

        let inv_loc = parts::Inv{
            id: 1,
            q: 25
        };

        let mut part = parts::Part::new(ipn, q, status, ptype, mfg, mpn);

        part.add_dist("DigiKey", digikey);
        part.add_info("GBP", "600 kHz");
        part.add_info("Input Bias Current", "1.8 nA");
        part.add_info("Input Voltage Offset", "60 µV");
        part.add_info("Package", "8-SOIC");
        part.add_inv(inv_loc);


        let expected = part.clone().to_json();

        let tested: *mut *mut c_char = Box::into_raw(Box::new(std::ffi::CString::new("").unwrap().into_raw()));
        let part_ptr = Box::into_raw(Box::new(Box::into_raw(Box::new(part))));
        let nbytes = part_to_json( part_ptr, tested );

        assert!( nbytes > 0 );

        // let result_string: String;
        // unsafe{
        //     result_string = std::ffi::CStr::from_ptr(*tested).to_str().unwrap().to_string();
        // }
        let result_string = ffi_cchar_ptr_to_string(tested);

        assert_eq!(expected, result_string);
    }

    #[test]
    fn ffi_part_from_json(){
        let ipn = 100;
        let q = 321;
        let status = parts::PartStatus::Prod;
        let ptype = String::from("opamp");
        let mfg = String::from("Texas Instruments");
        let mpn = String::from("OP07");

        let part = parts::Part::new(ipn, q, status, ptype, mfg, mpn);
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
        let status = parts::PartStatus::Prod;
        let ptype = String::from("opamp");
        let mfg = String::from("Texas Instruments");
        let mpn = String::from("OP07");

        let mut part = parts::Part::new(ipn, q, status, ptype, mfg, mpn);

        part.add_info("GBP", "600 kHz");
        part.add_info("Input Bias Current", "1.8 nA");
        part.add_info("Input Voltage Offset", "60 µV");
        part.add_info("Package", "8-SOIC");

        let part_ptr = Box::into_raw(Box::new(Box::into_raw(Box::new(part))));
        assert_eq!(ffi_cchar_ptr_to_string(part_get_info_val(part_ptr, std::ffi::CString::new("GBP").unwrap().into_raw())), String::from("600 kHz"));
        assert_eq!(ffi_cchar_ptr_to_string(part_get_info_val(part_ptr, std::ffi::CString::new("Input Bias Current").unwrap().into_raw())), String::from("1.8 nA"));
        assert_eq!(ffi_cchar_ptr_to_string(part_get_info_val(part_ptr, std::ffi::CString::new("Input Voltage Offset").unwrap().into_raw())), String::from("60 µV"));
        assert_eq!(ffi_cchar_ptr_to_string(part_get_info_val(part_ptr, std::ffi::CString::new("Package").unwrap().into_raw())), String::from("8-SOIC"));

        // unsafe {
        //     assert_eq!(*part_get_info_val(part_ptr, std::ffi::CString::new("GBP").unwrap().into_raw()), std::ffi::CString::new("600 kHz").unwrap().into_raw());
        //     assert_eq!(*part_get_info_val(part_ptr, std::ffi::CString::new("Input Bias Current").unwrap().into_raw()), std::ffi::CString::new("1.8 nA").unwrap().into_raw());
        //     assert_eq!(*part_get_info_val(part_ptr, std::ffi::CString::new("Input Voltage Offset").unwrap().into_raw()), std::ffi::CString::new("60 µV").unwrap().into_raw());
        //     assert_eq!(*part_get_info_val(part_ptr, std::ffi::CString::new("Package").unwrap().into_raw()), std::ffi::CString::new("8-SOIC").unwrap().into_raw());
        // }
    }
}