#![allow(forgetting_copy_types)]

use std::{ffi::c_char, ptr};
use crate::boms;
use crate::ffi_string;


// #[no_mangle]
// pub extern "C" fn new_bom_version(version: *mut c_char ) -> *mut *mut boms::BomVersion {

//     let version_string = ffi_string::cchar_to_string(version);
//     let bom_version_data = boms::BomVersion::new( version_string.as_str() );

//     return Box::into_raw(Box::new(Box::into_raw(Box::new(bom_version_data))));
// }

// #[no_mangle]
// pub extern "C" fn free_bom_version( ptr: *mut *mut boms::BomVersion  ) -> bool {
//     if ptr.is_null(){
//         return false;
//     }
//     unsafe {
//         let _ = Box::from_raw(ptr);
//     }
//     return true;
// }



#[no_mangle]
pub extern "C" fn new_bom( name: *const c_char, prj_ipn: i32 ) -> *mut *mut boms::Bom {
    let name_string = ffi_string::const_cchar_to_string(name);

    let bom_data = boms::Bom::new(
        name_string.as_str(),
        prj_ipn as i64,
        None
     );

    return Box::into_raw(Box::new(Box::into_raw(Box::new(bom_data))));
}

#[no_mangle]
pub extern "C" fn free_bom( ptr: *mut *mut boms::Bom  ) -> bool {
    if ptr.is_null(){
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
pub extern "C" fn free_item( ptr: *mut *mut boms::Item  ) -> bool {
    if ptr.is_null(){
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
pub extern "C" fn free_bom_vec( ptr: *mut *mut *mut boms::Bom, len: usize ) -> bool {
    if ptr.is_null() {
        return false;
    }

    return ffi_string::free_vec(ptr, len);
}

#[no_mangle]
pub extern "C" fn free_item_vec( ptr: *mut *mut *mut boms::Item, len: usize ) -> bool {
    if ptr.is_null() {
        return false;
    }

    return ffi_string::free_vec(ptr, len);
}

#[no_mangle]
pub extern "C" fn bom_to_json( ptr: *mut *mut boms::Bom, string: *mut *mut c_char ) -> usize {
    unsafe {
        if ptr.is_null() || (*ptr).is_null() {
            return 0;
        }
    }
    let tmp_string;
    unsafe {
        let ptrcpy = (**ptr).clone();
        tmp_string = boms::Bom::to_json(&ptrcpy);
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
pub extern "C" fn bom_from_json( json: *mut *mut c_char ) -> *mut *mut boms::Bom {
    let json_string = ffi_string::cchar_ptr_to_string( json );

    match boms::Bom::from_json(&json_string){
        Ok(bom) => Box::into_raw(Box::new(Box::into_raw(Box::new(bom)))),
        Err(e) => {
            print!("JSON Parsing failed: {}", e);
            Box::into_raw(Box::new(ptr::null_mut()))
        }
    }
}

#[no_mangle]
pub extern "C" fn bom_get_name( ptr: *mut *mut boms::Bom, name: *mut *mut c_char ) -> usize {
    unsafe {
        if ptr.is_null() || (*ptr).is_null() || name.is_null() {
            return 0;
        }
    }

    let bom_ref: &mut boms::Bom;
    unsafe{
        bom_ref = &mut **ptr;
    }

    let len = bom_ref.name.len();
    let name_string = ffi_string::string_to_cchar(bom_ref.name.clone());
    unsafe {
        *name = name_string;
    }
    return len;

}

#[no_mangle]
pub extern "C" fn bom_get_ipn( ptr: *mut *mut boms::Bom) -> u64 {
    unsafe {
        if ptr.is_null() || (*ptr).is_null() {
            return 0;
        }
    }

    let bom_ref: &mut boms::Bom;
    unsafe{
        bom_ref = &mut **ptr;
    }

    return bom_ref.ipn as u64;

}


#[no_mangle]
pub extern "C" fn bom_new_version( ptr: *mut *mut boms::Bom, version: *const c_char ) -> bool {
    unsafe {
        if ptr.is_null() || (*ptr).is_null() {
            return false;
        }
        if version.is_null() {
            return false;
        }
    }

    let bom_ref: &mut boms::Bom;
    unsafe{
        bom_ref = &mut **ptr;
    }

    let version_string = ffi_string::const_cchar_to_string(version);
    let bom_version = boms::BomVersion::new( version_string.as_str() );

    bom_ref.add_ver(bom_version);
    return true;
}

#[no_mangle]
pub extern "C" fn bom_rm_version( ptr: *mut *mut boms::Bom, version: *const c_char ) -> bool {
    unsafe {
        if ptr.is_null() || (*ptr).is_null() {
            return false;
        }
        if version.is_null() {
            return false;
        }

    }

    let bom_ref: &mut boms::Bom;
    unsafe{
        bom_ref = &mut **ptr;
    }

    let version_string = ffi_string::const_cchar_to_string(version);

    bom_ref.rm_ver(&version_string);
    return true;
}

#[no_mangle]
pub extern "C" fn bom_version_item_len(ptr: *mut *mut boms::Bom, version: *const c_char) -> usize {
    unsafe {
        if ptr.is_null() || (*ptr).is_null() || version.is_null() {
            return 0;
        }
    }

    let ver_string = ffi_string::const_cchar_to_string(version);

    let bom_ref: &mut boms::Bom;
    unsafe{
        bom_ref = &mut **ptr;
    }

    match bom_ref.get_ver(&ver_string) {
        Some(bver) => bver.items.len(),
        None => 0
    }

}

#[no_mangle]
pub extern "C" fn bom_version_add_item(ptr: *mut *mut boms::Bom, version: *const c_char,  ptype: *const c_char, ipn: u64, q: u64) -> bool {
    unsafe {
        if ptr.is_null() || (*ptr).is_null() {
            return false;
        }

        if version.is_null() {
            return false;
        }

        if ptype.is_null() {
            return false;
        }

    }

    let ver_string = ffi_string::const_cchar_to_string(version);

    let bom_ref: &mut boms::Bom;
    unsafe{
        bom_ref = &mut **ptr;
    }

    let item = boms::Item {
        type_field: ffi_string::const_cchar_to_string(ptype),
        ipn: ipn as i64,
        q: q as i64,
        line_number: 0,
    };

    /* Find the specific version, and add the item to it */
    match bom_ref.get_ver_mut(&ver_string){
        Some(v) => v.add_item(item),
        None => return false
    };


    return true;

}

#[no_mangle]
pub extern "C" fn bom_version_edit_item(ptr: *mut *mut boms::Bom, version: *const c_char,  ptype: *const c_char, ipn: u64, q: u64) -> bool {
    unsafe {
        if ptr.is_null() || (*ptr).is_null() {
            return false;
        }

        if version.is_null() {
            return false;
        }

        if ptype.is_null() {
            return false;
        }

    }

    let ver_string = ffi_string::const_cchar_to_string(version);

    let bom_ref: &mut boms::Bom;
    unsafe{
        bom_ref = &mut **ptr;
    }

    let item = boms::Item {
        type_field: ffi_string::const_cchar_to_string(ptype),
        ipn: ipn as i64,
        q: q as i64,
        line_number: 0,
    };

    /* Find the specific version, and add the item to it */
    match bom_ref.get_ver_mut(&ver_string){
        Some(v) => v.edit_item(item),
        None => return false
    };


    return true;

}

#[no_mangle]
pub extern "C" fn bom_version_get_item(ptr: *mut *mut boms::Bom, version: *const c_char,  idx: usize) -> *mut *mut boms::Item {
    unsafe {
        if ptr.is_null() || (*ptr).is_null() {
            return ptr::null_mut();
        }

        if version.is_null() {
            return ptr::null_mut();
        }

    }

    let ver_string = ffi_string::const_cchar_to_string(version);

    let bom_ref: &mut boms::Bom;
    unsafe{
        bom_ref = &mut **ptr;
    }

    /* Find the specific version, and add the item to it */
    let item = match bom_ref.get_ver(&ver_string) {
        Some(v) => v.get_item_from_idx(idx),
        None => return ptr::null_mut()

    };

    return Box::into_raw(Box::new(Box::into_raw(Box::new(item.clone()))));

}

#[no_mangle]
pub extern "C" fn bom_version_rm_item(ptr: *mut *mut boms::Bom, version: *const c_char,  ptype: *const c_char, ipn: u64) -> bool {
    unsafe {
        if ptr.is_null() || (*ptr).is_null() {
            return false;
        }

        if version.is_null() {
            return false;
        }

        if ptype.is_null() {
            return false;
        }

    }

    let ver_string = ffi_string::const_cchar_to_string(version);

    let bom_ref: &mut boms::Bom;
    unsafe{
        bom_ref = &mut **ptr;
    }

    /* Find the specific version, and add the item to it */
    match bom_ref.get_ver_mut(&ver_string) {
        Some(v) => v.rm_item(ffi_string::const_cchar_to_string(ptype).as_str(), ipn as i64),
        None => return false
    }

    return true;

}

#[no_mangle]
pub extern "C" fn bom_get_latest_version_name( ptr: *mut *mut boms::Bom, version: *mut *mut c_char ) -> usize {
    unsafe {
        if ptr.is_null() || (*ptr).is_null() || version.is_null() {
            return 0;
        }
    }

    let bom_ref: &mut boms::Bom;
    unsafe{
        bom_ref = &mut **ptr;
    }

    let vername = match bom_ref.get_latest_ver_name() {
        Some(v) => v,
        None => return 0
    };
    let len = vername.len();
    unsafe {
        *version = ffi_string::string_to_cchar(vername);
    }
    return len;

}


#[no_mangle]
pub extern "C" fn bom_get_version_len( ptr: *mut *mut boms::Bom) -> usize {
    unsafe {
        if ptr.is_null() || (*ptr).is_null() {
            return 0;
        }
    }

    let bom_ref: &mut boms::Bom;
    unsafe{
        bom_ref = &mut **ptr;
    }

    bom_ref.versions.len()

}

#[no_mangle]
pub extern "C" fn bom_get_version_names(ptr: *mut *mut boms::Bom, versions: *mut *mut *mut c_char ) -> usize {
    if ptr.is_null() || versions.is_null() {
        return 0;
    }

    let bom_ref: &mut boms::Bom;
    unsafe{
        bom_ref = &mut **ptr;
    }

    let version_names = match bom_ref.get_version_names() {
        Some(v) => v,
        None => return 0
    };

    let retval = ffi_string::string_vec_to_cchar_ptr(version_names);

    unsafe {
        *versions = retval.0;
    }
    return retval.1;

}

#[no_mangle]
pub extern "C" fn bom_get_time_created( ptr: *mut *mut boms::Bom ) -> u64 {
    unsafe {
        if ptr.is_null() || (*ptr).is_null() {
            return 0;
        }
    }

    let bom_ref: &mut boms::Bom;
    unsafe{
        bom_ref = &mut **ptr;
    }

    return bom_ref.time_created.timestamp() as u64;
}

#[no_mangle]
pub extern "C" fn bom_get_time_mod( ptr: *mut *mut boms::Bom ) -> u64 {
    unsafe {
        if ptr.is_null() || (*ptr).is_null() {
            return 0;
        }
    }

    let bom_ref: &mut boms::Bom;
    unsafe{
        bom_ref = &mut **ptr;
    }

    return bom_ref.time_modified.timestamp() as u64;
}

#[no_mangle]
pub extern "C" fn bom_get_version_time_created( ptr: *mut *mut boms::Bom, version: *const c_char ) -> u64 {
    unsafe {
        if ptr.is_null() || (*ptr).is_null() || version.is_null() {
            return 0;
        }
    }
    let ver_string = ffi_string::const_cchar_to_string(version);

    let bom_ref: &mut boms::Bom;
    unsafe{
        bom_ref = &mut **ptr;
    }

    let ver = match bom_ref.get_ver(&ver_string) {
        Some(v) => v,
        None => return 0
    };

    return ver.time_created.timestamp() as u64;
}

#[no_mangle]
pub extern "C" fn bom_item_get_ipn(ptr: *mut *mut boms::Item ) -> u64 {
    if ptr.is_null() {
        return 0;
    }

    let item_ref: &mut boms::Item;
    unsafe {
        item_ref = &mut **ptr;
    }
    return item_ref.ipn as u64;
}

#[no_mangle]
pub extern "C" fn bom_item_get_q(ptr: *mut *mut boms::Item ) -> u64 {
    if ptr.is_null() {
        return 0;
    }

    let item_ref: &mut boms::Item;
    unsafe {
        item_ref = &mut **ptr;
    }
    return item_ref.q as u64;
}

#[no_mangle]
pub extern "C" fn bom_item_get_ptype(ptr: *mut *mut boms::Item ) -> *mut *mut c_char {
    if ptr.is_null() {
        return ptr::null_mut();
    }

    let item_ref: &mut boms::Item;
    unsafe {
        item_ref = &mut **ptr;
    }
    let ptype = item_ref.type_field.clone();

    return ffi_string::string_to_cchar_ptr(ptype);

}

#[cfg(test)]
mod tests{
    use super::*;

    #[test]
    fn ffi_new_bom(){

        let name = std::ffi::CString::new("PCB BOM").unwrap().into_raw();
        let result = new_bom(name, 42);

        let b: boms::Bom;
        unsafe {
            let ptr = Box::from_raw(result);
            b = *Box::from_raw(*ptr);
        }

        assert_eq!(b.ipn, 0);
        assert_eq!(b.name, String::from("PCB BOM"));
        assert_eq!(b.project_ipn, 42);
        assert!(b.versions.is_empty());

    }

    // #[test]
    // fn ffi_new_bom_version(){
    //     let version_string = String::from("1.2.3");
    //     let version = std::ffi::CString::new(version_string.clone()).unwrap().into_raw();
    //     let result = new_bom_version(version);
    //     let bv: boms::BomVersion;
    //     unsafe {
    //         let ptr = Box::from_raw(result);
    //         bv = *Box::from_raw(*ptr);
    //     }

    //     assert_eq!(bv.version, version_string);
    //     assert!(bv.items.is_empty());
    //     assert_ne!(bv.time_created, 0);
    // }


    #[test]
    fn ffi_bom_to_json(){
        let name = "PCB-BOM";
        let version_str = "1.2.3";
        let version = boms::BomVersion::new(version_str);
        let bom = boms::Bom::new(name, 42, Some(vec![version]));

        let expected = bom.clone().to_json();

        let tested: *mut *mut c_char = Box::into_raw(Box::new(std::ffi::CString::new("").unwrap().into_raw()));
        let bom_ptr = Box::into_raw(Box::new(Box::into_raw(Box::new(bom))));
        let nbytes = bom_to_json( bom_ptr, tested );

        assert!( nbytes > 0 );


        let result_string = ffi_string::cchar_ptr_to_string(tested);

        assert_eq!(expected, result_string);
    }

    #[test]
    fn ffi_bom_null_safety() {
        assert!(!free_bom(ptr::null_mut()));
        assert!(!free_item(ptr::null_mut()));

        let json_out: *mut *mut c_char = Box::into_raw(Box::new(ptr::null_mut()));
        assert_eq!(bom_to_json(ptr::null_mut(), json_out), 0);

        let name_out: *mut *mut c_char = Box::into_raw(Box::new(ptr::null_mut()));
        assert_eq!(bom_get_name(ptr::null_mut(), name_out), 0);

        assert_eq!(bom_get_ipn(ptr::null_mut()), 0);

        assert!(!bom_new_version(ptr::null_mut(),
            std::ffi::CString::new("v1").unwrap().into_raw()));
        assert!(!bom_rm_version(ptr::null_mut(),
            std::ffi::CString::new("v1").unwrap().into_raw()));

        assert_eq!(bom_version_item_len(ptr::null_mut(),
            std::ffi::CString::new("v1").unwrap().into_raw()), 0);

        let ver_out: *mut *mut c_char = Box::into_raw(Box::new(ptr::null_mut()));
        assert_eq!(bom_get_latest_version_name(ptr::null_mut(), ver_out), 0);

        assert_eq!(bom_get_version_len(ptr::null_mut()), 0);

        let names_out: *mut *mut *mut c_char = Box::into_raw(Box::new(ptr::null_mut()));
        assert_eq!(bom_get_version_names(ptr::null_mut(), names_out), 0);

        assert_eq!(bom_get_time_created(ptr::null_mut()), 0);
        assert_eq!(bom_get_time_mod(ptr::null_mut()), 0);

        assert_eq!(bom_get_version_time_created(ptr::null_mut(),
            std::ffi::CString::new("v1").unwrap().into_raw()), 0);

        assert_eq!(bom_item_get_ipn(ptr::null_mut()), 0);
        assert_eq!(bom_item_get_q(ptr::null_mut()), 0);
        assert!(bom_item_get_ptype(ptr::null_mut()).is_null());
    }

    #[test]
    fn ffi_bom_version_time_created() {
        let bom = boms::Bom::new("B", 1, Some(vec![boms::BomVersion::new("1.0")]));
        let dptr = Box::into_raw(Box::new(Box::into_raw(Box::new(bom))));

        let v10 = std::ffi::CString::new("1.0").unwrap().into_raw();
        assert!(bom_get_version_time_created(dptr, v10) > 0);

        let v99 = std::ffi::CString::new("9.9.9").unwrap().into_raw();
        assert_eq!(bom_get_version_time_created(dptr, v99), 0);

        free_bom(dptr);
    }

    #[test]
    fn ffi_bom_from_json(){
        let name = "PCB-BOM";
        let version_str = "1.2.3";
        let version = boms::BomVersion::new(version_str);
        let bom = boms::Bom::new(name, 42, Some(vec![version]));

        let expected_json = bom.clone().to_json();
        let expected = boms::Bom::from_json( &expected_json ).unwrap();
        let json_ptr = Box::into_raw(Box::new(std::ffi::CString::new("").unwrap().into_raw()));
        let bom_ptr = Box::into_raw(Box::new(Box::into_raw(Box::new(bom))));
        let _ = bom_to_json( bom_ptr, json_ptr );
        let tested: boms::Bom;
        unsafe{
            tested = *Box::from_raw(*Box::from_raw(bom_from_json(json_ptr)));
        }

        assert_eq!(expected, tested);
    }

}
