#![allow(unused_assignments)]

use std::{ffi::c_char, ptr};
use crate::prjs;
use crate::ffi_string;


// #[no_mangle]
// pub extern "C" fn new_prj_version(
//         bver: *mut *mut prjs::PrjVersion,
//         version: *mut c_char,
//         author: *mut c_char,
//     ) -> u32 {

//     let version_string: String;
//     let author_string: String;

//     unsafe{
//         version_string= std::ffi::CString::from_raw(version).into_string().unwrap();
//         author_string= std::ffi::CString::from_raw(author).into_string().unwrap();

//     }

//     let prj_version_data = prjs::PrjVersion::new( version_string.clone().as_str(), author_string.clone().as_str(), None, None );

//     unsafe{
//         *bver = std::ptr::null_mut();
//     }
//     unsafe {
//         *bver =  Box::into_raw(Box::new(prj_version_data));
//     }

//     return 0;
// }

// #[no_mangle]
// pub extern "C" fn free_prj_version( ptr: *mut *mut prjs::PrjVersion  ) -> bool {
//     if ptr.is_null(){
//         return false;
//     }
//     unsafe {
//         let _ = Box::from_raw(ptr);
//     }
//     return true;
// }


#[no_mangle]
pub extern "C" fn new_prj( name: *const c_char, pn: *const c_char ) -> *mut *mut prjs::Prj {
    let name_string= ffi_string::const_cchar_to_string(name);
    let pn_string= ffi_string::const_cchar_to_string(pn);

    let prj_data = prjs::Prj::new(
        0,
        name_string.as_str(),
        pn_string.as_str(),
        None
     );

    return Box::into_raw(Box::new(Box::into_raw(Box::new(prj_data))));
}

#[no_mangle]
pub extern "C" fn free_prj( ptr: *mut *mut prjs::Prj  ) -> bool {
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
pub extern "C" fn free_prj_vec( ptr: *mut *mut *mut prjs::Prj, len: usize ) -> bool {
    if ptr.is_null() {
        return false;
    }

    return ffi_string::free_vec(ptr, len);
}

#[no_mangle]
pub extern "C" fn prj_to_json( ptr: *mut *mut prjs::Prj, string: *mut *mut c_char ) -> usize {
    unsafe {
        if ptr.is_null() || (*ptr).is_null() {
            return 0;
        }
    }
    let tmp_string;
    unsafe {
        let ptrcpy = (**ptr).clone();
        tmp_string = prjs::Prj::to_json(&ptrcpy);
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
pub extern "C" fn prj_from_json( json: *mut *mut c_char ) -> *mut *mut prjs::Prj {
    let json_string = ffi_string::cchar_ptr_to_string( json );

    match prjs::Prj::from_json(&json_string){
        Ok(prj) => Box::into_raw(Box::new(Box::into_raw(Box::new(prj)))),
        Err(e) => {
            print!("JSON Parsing failed: {}", e);
            Box::into_raw(Box::new(ptr::null_mut()))
        }
    }
}

#[no_mangle]
pub extern "C" fn prj_get_name( ptr: *mut *mut prjs::Prj, name: *mut *mut c_char ) -> usize {
    unsafe {
        if ptr.is_null() || (*ptr).is_null() || name.is_null() {
            return 0;
        }
    }

    let prj_ref: &mut prjs::Prj;
    unsafe{
        prj_ref = &mut **ptr;
    }

    let len = prj_ref.name.len();
    unsafe {
        *name = ffi_string::string_to_cchar(prj_ref.name.clone());
    }
    return len;
}

#[no_mangle]
pub extern "C" fn prj_get_pn( ptr: *mut *mut prjs::Prj, pn: *mut *mut c_char ) -> usize {
    unsafe {
        if ptr.is_null() || (*ptr).is_null() || pn.is_null() {
            return 0;
        }
    }

    let prj_ref: &mut prjs::Prj;
    unsafe{
        prj_ref = &mut **ptr;
    }

    let len = prj_ref.pn.len();
    unsafe {
        *pn = ffi_string::string_to_cchar(prj_ref.pn.clone());
    }
    return len;

}

#[no_mangle]
pub extern "C" fn prj_get_output_ptype( ptr: *mut *mut prjs::Prj, ptype: *mut *mut c_char ) -> usize {
    unsafe {
        if ptr.is_null() || (*ptr).is_null() || ptype.is_null() {
            return 0;
        }
    }

    let prj_ref: &prjs::Prj;
    unsafe{
        prj_ref = & **ptr;
    }

    match &prj_ref.output_ptype {
        Some(s) => {
            let len = s.len();
            unsafe {
                *ptype = ffi_string::string_to_cchar(s.clone());
            }
            return len;
        },
        None => return 0,
    }
}

#[no_mangle]
pub extern "C" fn prj_set_output_ptype( ptr: *mut *mut prjs::Prj, ptype: *const c_char ) -> bool {
    unsafe {
        if ptr.is_null() || (*ptr).is_null() {
            return false;
        }
    }

    let prj_ref: &mut prjs::Prj;
    unsafe{
        prj_ref = &mut **ptr;
    }

    if ptype.is_null() {
        prj_ref.output_ptype = None;
    } else {
        prj_ref.output_ptype = Some(ffi_string::const_cchar_to_string(ptype));
    }

    return true;
}

#[no_mangle]
pub extern "C" fn prj_get_ipn( ptr: *mut *mut prjs::Prj) -> u64 {
    unsafe {
        if ptr.is_null() || (*ptr).is_null() {
            return 0;
        }
    }

    let prj_ref: &mut prjs::Prj;
    unsafe{
        prj_ref = &mut **ptr;
    }

    return prj_ref.ipn as u64;

}


#[no_mangle]
pub extern "C" fn prj_get_time_created( ptr: *mut *mut prjs::Prj ) -> u64 {
    unsafe {
        if ptr.is_null() || (*ptr).is_null() {
            return 0;
        }
    }

    let prj_ref: &mut prjs::Prj;
    unsafe{
        prj_ref = &mut **ptr;
    }

    return prj_ref.time_created.timestamp() as u64;
}

#[no_mangle]
pub extern "C" fn prj_get_time_mod( ptr: *mut *mut prjs::Prj ) -> u64 {
    unsafe {
        if ptr.is_null() || (*ptr).is_null() {
            return 0;
        }
    }

    let prj_ref: &mut prjs::Prj;
    unsafe{
        prj_ref = &mut **ptr;
    }

    return prj_ref.time_modified.timestamp() as u64;
}



#[no_mangle]
pub extern "C" fn prj_add_version( ptr: *mut *mut prjs::Prj,
    version: *const c_char, author: *const c_char ) -> bool {
    unsafe {
        if ptr.is_null() || (*ptr).is_null() {
            return false;
        }
        if version.is_null() {
            return false;
        }

    }

    let prj_ref: &mut prjs::Prj;
    unsafe{
        prj_ref = &mut **ptr;
    }

    let version_string = ffi_string::const_cchar_to_string(version);
    let author_string = ffi_string::const_cchar_to_string(author);

    let prj_version = prjs::PrjVersion::new( version_string.as_str(), author_string.as_str(), None, None );

    prj_ref.add_ver(prj_version);
    return true;
}

#[no_mangle]
pub extern "C" fn prj_rm_version( ptr: *mut *mut prjs::Prj, version: *const c_char ) -> bool {
    unsafe {
        if ptr.is_null() || (*ptr).is_null() {
            return false;
        }
        if version.is_null() {
            return false;
        }

    }

    let prj_ref: &mut prjs::Prj;
    unsafe{
        prj_ref = &mut **ptr;
    }

    let version_string = ffi_string::const_cchar_to_string(version);

    prj_ref.rm_ver(&version_string);
    return true;
}

#[no_mangle]
pub extern "C" fn prj_get_latest_version_name( ptr: *mut *mut prjs::Prj, version: *mut *mut c_char ) -> usize {
    unsafe {
        if ptr.is_null() || (*ptr).is_null() || version.is_null() {
            return 0;
        }
    }

    let prj_ref: &mut prjs::Prj;
    unsafe{
        prj_ref = &mut **ptr;
    }

    let vername = match prj_ref.get_latest_ver_name() {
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
pub extern "C" fn prj_get_version_len( ptr: *mut *mut prjs::Prj) -> usize {
    unsafe {
        if ptr.is_null() || (*ptr).is_null() {
            return 0;
        }
    }

    let prj_ref: &mut prjs::Prj;
    unsafe{
        prj_ref = &mut **ptr;
    }

    prj_ref.versions.len()

}

#[no_mangle]
pub extern "C" fn prj_get_version_names( ptr: *mut *mut prjs::Prj, names: *mut *mut *mut c_char ) -> usize{
    unsafe {
        if ptr.is_null() || (*ptr).is_null() || names.is_null() {
            return 0;
        }
    }

    let prj_ref: &mut prjs::Prj;
    unsafe{
        prj_ref = &mut **ptr;
    }

    let versions = prj_ref.get_all_ver_names();

    let retval = ffi_string::string_vec_to_cchar_ptr(versions);

    unsafe {
        *names = retval.0;
    }

    return retval.1;

}


#[no_mangle]
pub extern "C" fn prj_get_version_subprjs_len( ptr: *mut *mut prjs::Prj, version: *const c_char) -> usize {
    unsafe {
        if ptr.is_null() || (*ptr).is_null() || version.is_null() {
            return 0;
        }

    }

    let prj_ref: &mut prjs::Prj;
    unsafe{
        prj_ref = &mut **ptr;
    }

    let version_string = ffi_string::const_cchar_to_string(version);

    match prj_ref.get_ver(&version_string) {
        Some(v) => return v.get_total_subprjs(),
        None => return 0
    };

}

#[no_mangle]
pub extern "C" fn prj_get_version_subprjs_ipns( ptr: *mut *mut prjs::Prj, version: *const c_char, ipns: *mut *mut u64 ) -> usize {
    unsafe {
        if ptr.is_null() || (*ptr).is_null() || version.is_null() || ipns.is_null() {
            return 0;
        }
    }

    let prj_ref: &mut prjs::Prj;
    unsafe{
        prj_ref = &mut **ptr;
    }

    let version_string = ffi_string::const_cchar_to_string(version);

    let ipns_vec: Vec<u64> = match prj_ref.get_all_subprj_ipns(&version_string) {
        Some(v) => v.into_iter().map(|x| x as u64).collect(),
        None => {
            return 0;
        }
    };

    let retval = ffi_string::vec_to_ptr(ipns_vec);
    unsafe {
        *ipns = retval.0;
    }

    return retval.1;

}

#[no_mangle]
pub extern "C" fn prj_get_version_subprjs_versions( ptr: *mut *mut prjs::Prj, version: *const c_char, versions_out: *mut *mut *mut c_char ) -> usize {
    unsafe {
        if ptr.is_null() || (*ptr).is_null() || version.is_null() || versions_out.is_null() {
            return 0;
        }
    }

    let prj_ref: &prjs::Prj;
    unsafe{
        prj_ref = &**ptr;
    }

    let version_string = ffi_string::const_cchar_to_string(version);

    let ver_strings: Vec<String> = match prj_ref.get_all_subprj_versions(&version_string) {
        Some(v) => v,
        None => return 0
    };

    let retval = ffi_string::string_vec_to_cchar_ptr(ver_strings);
    unsafe {
        *versions_out = retval.0;
    }

    return retval.1;
}

#[no_mangle]
pub extern "C" fn prj_get_version_subprjs_quantities( ptr: *mut *mut prjs::Prj, version: *const c_char, quantities: *mut *mut u64 ) -> usize {
    unsafe {
        if ptr.is_null() || (*ptr).is_null() || version.is_null() || quantities.is_null() {
            return 0;
        }
    }

    let prj_ref: &prjs::Prj;
    unsafe{
        prj_ref = &**ptr;
    }

    let version_string = ffi_string::const_cchar_to_string(version);

    let qty_vec: Vec<u64> = match prj_ref.get_all_subprj_quantities(&version_string) {
        Some(v) => v.into_iter().map(|x| x as u64).collect(),
        None => {
            return 0;
        }
    };

    let retval = ffi_string::vec_to_ptr(qty_vec);
    unsafe {
        *quantities = retval.0;
    }

    return retval.1;
}

#[no_mangle]
pub extern "C" fn prj_version_add_subprj(ptr: *mut *mut prjs::Prj, prj_version: *const c_char, sub_version: *const c_char, ipn: u64, q: u64) -> bool {
    unsafe {
        if ptr.is_null() || (*ptr).is_null() {
            return false;
        }

        if prj_version.is_null() {
            return false;
        }

        if sub_version.is_null() {
            return false;
        }

    }

    let prjver_string = ffi_string::const_cchar_to_string(prj_version);
    let subver_string = ffi_string::const_cchar_to_string(sub_version);

    let prj_ref: &mut prjs::Prj;
    unsafe{
        prj_ref = &mut **ptr;
    }

    let subprj = prjs::Subprj {
        ipn: ipn as i32,
        version: subver_string,
        q: q as i32
    };

    /* Find the specific version, and add the item to it */
    prj_ref.add_version_subprj(&prjver_string, subprj)
}

#[no_mangle]
pub extern "C" fn prj_version_edit_subprj(ptr: *mut *mut prjs::Prj, prj_version: *const c_char, sub_version: *const c_char, ipn: u64, q: u64) -> bool {
    unsafe {
        if ptr.is_null() || (*ptr).is_null() {
            return false;
        }

        if prj_version.is_null() {
            return false;
        }

        if sub_version.is_null() {
            return false;
        }

    }

    let prjver_string = ffi_string::const_cchar_to_string(prj_version);
    let subver_string = ffi_string::const_cchar_to_string(sub_version);

    let prj_ref: &mut prjs::Prj;
    unsafe{
        prj_ref = &mut **ptr;
    }

    let subprj = prjs::Subprj {
        ipn: ipn as i32,
        version: subver_string.clone(),
        q: q as i32
    };
    if (prj_ref.rm_version_subprj(&prjver_string, &subver_string, ipn as i32) ) {
        return prj_ref.add_version_subprj(&prjver_string, subprj);
    }
    else {
        return false;
    }

}


#[no_mangle]
pub extern "C" fn prj_version_rm_subprj(ptr: *mut *mut prjs::Prj, prj_version: *const c_char, sub_version: *const c_char, ipn: u64) -> bool {
    unsafe {
        if ptr.is_null() || (*ptr).is_null() {
            return false;
        }

        if prj_version.is_null() {
            return false;
        }

        if sub_version.is_null() {
            return false;
        }

    }

    let prjver_string = ffi_string::const_cchar_to_string(prj_version);
    let subver_string = ffi_string::const_cchar_to_string(sub_version);

    let prj_ref: &mut prjs::Prj;
    unsafe{
        prj_ref = &mut **ptr;
    }

    return prj_ref.rm_version_subprj(&prjver_string, &subver_string, ipn as i32);
}

#[no_mangle]
pub extern "C" fn prj_get_version_author( ptr: *mut *mut prjs::Prj, version: *const c_char, author: *mut *mut c_char) -> usize {
    unsafe {
        if ptr.is_null() || (*ptr).is_null() || version.is_null() {
            return 0;
        }
    }

    let prj_ref: &mut prjs::Prj;
    unsafe{
        prj_ref = &mut **ptr;
    }

    let version_string = ffi_string::const_cchar_to_string(version);

    let author_string = match prj_ref.get_ver(&version_string) {
        Some(v) => v.author.clone(),
        None => return 0
    };
    let len = author_string.len();
    unsafe {
        *author = ffi_string::string_to_cchar(author_string);
    }
    return len;

}


#[no_mangle]
pub extern "C" fn prj_version_add_bom(ptr: *mut *mut prjs::Prj, prj_version: *const c_char, bom_version: *const c_char, ipn: u64) -> bool {
    unsafe {
        if ptr.is_null() || (*ptr).is_null() {
            return false;
        }

        if prj_version.is_null() {
            return false;
        }

        if bom_version.is_null() {
            return false;
        }

    }

    let prjver_string = ffi_string::const_cchar_to_string(prj_version);
    let subver_string = ffi_string::const_cchar_to_string(bom_version);

    let prj_ref: &mut prjs::Prj;
    unsafe{
        prj_ref = &mut **ptr;
    }

    let bom = prjs::PrjBom {
        ipn: ipn as i64,
        version: subver_string,
        quantity: 1,
    };

    /* Find the specific version, and add the item to it */
    return prj_ref.add_version_bom(&prjver_string, bom);

}

#[no_mangle]
pub extern "C" fn prj_version_rm_bom(ptr: *mut *mut prjs::Prj, prj_version: *const c_char, bom_version: *const c_char, ipn: u64) -> bool {
    unsafe {
        if ptr.is_null() || (*ptr).is_null() {
            return false;
        }

        if prj_version.is_null() {
            return false;
        }

        if bom_version.is_null() {
            return false;
        }

    }

    let prjver_string = ffi_string::const_cchar_to_string(prj_version);
    let bomver_string = ffi_string::const_cchar_to_string(bom_version);

    let prj_ref: &mut prjs::Prj;
    unsafe{
        prj_ref = &mut **ptr;
    }

    match prj_ref.get_ver_mut(&prjver_string) {
        Some(v) => {
            v.rm_bom(ipn as i64, &bomver_string);
            return true;
        },
        None => return true
    }
}


#[no_mangle]
pub extern "C" fn prj_version_edit_bom(ptr: *mut *mut prjs::Prj, prj_version: *const c_char, bom_version: *const c_char, ipn: u64) -> bool {
    unsafe {
        if ptr.is_null() || (*ptr).is_null() {
            return false;
        }

        if prj_version.is_null() {
            return false;
        }

        if bom_version.is_null() {
            return false;
        }

    }

    let prjver_string = ffi_string::const_cchar_to_string(prj_version);
    let bomver_string = ffi_string::const_cchar_to_string(bom_version);

    let prj_ref: &mut prjs::Prj;
    unsafe{
        prj_ref = &mut **ptr;
    }

    let bom = prjs::PrjBom {
        ipn: ipn as i64,
        version: bomver_string.clone(),
        quantity: 1,
    };

    if (prj_ref.rm_version_bom(&prjver_string, &bomver_string, ipn as i64) ) {
        return prj_ref.add_version_bom(&prjver_string, bom);
    }
    else {
        return false;
    }

}



#[no_mangle]
pub extern "C" fn prj_get_version_boms_len( ptr: *mut *mut prjs::Prj, version: *const c_char) -> usize {
    unsafe {
        if ptr.is_null() || (*ptr).is_null() || version.is_null() {
            return 0;
        }

    }

    let prj_ref: &mut prjs::Prj;
    unsafe{
        prj_ref = &mut **ptr;
    }

    let version_string = ffi_string::const_cchar_to_string(version);

    match prj_ref.get_ver(&version_string) {
        Some(v) => return v.get_total_boms(),
        None => return 0
    };

}

#[no_mangle]
pub extern "C" fn prj_get_version_boms( ptr: *mut *mut prjs::Prj, version: *const c_char, boms: *mut *mut u64) -> usize  {
    unsafe {
        if ptr.is_null() || (*ptr).is_null() || version.is_null() || boms.is_null() {
            return 0;
        }
    }

    let prj_ref: &mut prjs::Prj;
    unsafe{
        prj_ref = &mut **ptr;
    }

    let version_string = ffi_string::const_cchar_to_string(version);

    let ipns: Vec<u64> = match prj_ref.get_all_bom_ipns(&version_string) {
        Some(v) => v.into_iter().map(|x| x as u64).collect(),
        None => {
            return 0;
        }
    };

    let retval = ffi_string::vec_to_ptr(ipns);

    unsafe {
        *boms = retval.0;
    }

    return retval.1;

}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ffi_prj_null_safety() {
        assert!(!free_prj(ptr::null_mut()));

        let json_out: *mut *mut c_char = Box::into_raw(Box::new(ptr::null_mut()));
        assert_eq!(prj_to_json(ptr::null_mut(), json_out), 0);

        let name_out: *mut *mut c_char = Box::into_raw(Box::new(ptr::null_mut()));
        assert_eq!(prj_get_name(ptr::null_mut(), name_out), 0);

        let pn_out: *mut *mut c_char = Box::into_raw(Box::new(ptr::null_mut()));
        assert_eq!(prj_get_pn(ptr::null_mut(), pn_out), 0);

        assert_eq!(prj_get_ipn(ptr::null_mut()), 0);
        assert_eq!(prj_get_time_created(ptr::null_mut()), 0);
        assert_eq!(prj_get_time_mod(ptr::null_mut()), 0);

        assert!(!prj_add_version(ptr::null_mut(),
            std::ffi::CString::new("v1").unwrap().into_raw(),
            std::ffi::CString::new("A").unwrap().into_raw()));
        assert!(!prj_rm_version(ptr::null_mut(),
            std::ffi::CString::new("v1").unwrap().into_raw()));

        let ver_out: *mut *mut c_char = Box::into_raw(Box::new(ptr::null_mut()));
        assert_eq!(prj_get_latest_version_name(ptr::null_mut(), ver_out), 0);

        assert_eq!(prj_get_version_len(ptr::null_mut()), 0);

        let names_out: *mut *mut *mut c_char = Box::into_raw(Box::new(ptr::null_mut()));
        assert_eq!(prj_get_version_names(ptr::null_mut(), names_out), 0);
    }

    #[test]
    fn ffi_prj_output_ptype_null_safety() {
        let ptype_out: *mut *mut c_char = Box::into_raw(Box::new(ptr::null_mut()));
        assert_eq!(prj_get_output_ptype(ptr::null_mut(), ptype_out), 0);
        assert!(!prj_set_output_ptype(ptr::null_mut(), ptr::null()));
        unsafe { let _ = Box::from_raw(ptype_out); }
    }

    #[test]
    fn ffi_prj_output_ptype_get_none() {
        let prj = prjs::Prj::new(1, "PtypeNone", "PN", None);
        let dptr = Box::into_raw(Box::new(Box::into_raw(Box::new(prj))));

        let ptype_out: *mut *mut c_char = Box::into_raw(Box::new(ptr::null_mut()));
        assert_eq!(prj_get_output_ptype(dptr, ptype_out), 0);

        unsafe { let _ = Box::from_raw(ptype_out); }
        free_prj(dptr);
    }

    #[test]
    fn ffi_prj_output_ptype_set_and_get() {
        let prj = prjs::Prj::new(1, "PtypeTest", "PN", None);
        let dptr = Box::into_raw(Box::new(Box::into_raw(Box::new(prj))));

        /* Set to Some("PCB") */
        let ptype_str = std::ffi::CString::new("PCB").unwrap().into_raw();
        assert!(prj_set_output_ptype(dptr, ptype_str));

        /* Get it back */
        let ptype_out: *mut *mut c_char = Box::into_raw(Box::new(ptr::null_mut()));
        let len = prj_get_output_ptype(dptr, ptype_out);
        assert_eq!(len, 3);
        unsafe {
            let s = std::ffi::CStr::from_ptr(*ptype_out).to_str().unwrap();
            assert_eq!(s, "PCB");
            let _ = std::ffi::CString::from_raw(*ptype_out);
            let _ = Box::from_raw(ptype_out);
        }

        /* Set to None */
        assert!(prj_set_output_ptype(dptr, ptr::null()));

        /* Get should return 0 */
        let ptype_out2: *mut *mut c_char = Box::into_raw(Box::new(ptr::null_mut()));
        assert_eq!(prj_get_output_ptype(dptr, ptype_out2), 0);
        unsafe { let _ = Box::from_raw(ptype_out2); }

        free_prj(dptr);
    }

    #[test]
    fn ffi_prj_bom_edit_and_remove() {
        let prj = prjs::Prj::new(1, "BomEditTest", "PN", Some(vec![
            prjs::PrjVersion::new("v1", "Author", None, None),
        ]));
        let dptr = Box::into_raw(Box::new(Box::into_raw(Box::new(prj))));

        let v1 = std::ffi::CString::new("v1").unwrap().into_raw();
        let bom_v1 = std::ffi::CString::new("bom_v1").unwrap().into_raw();

        /* Add BOM */
        assert!(prj_version_add_bom(dptr, v1, bom_v1, 100));

        /* Edit BOM (replace with same IPN) */
        assert!(prj_version_edit_bom(dptr, v1, bom_v1, 100));

        /* Should still have 1 BOM */
        assert_eq!(prj_get_version_boms_len(dptr, v1), 1);

        /* Remove BOM */
        assert!(prj_version_rm_bom(dptr, v1, bom_v1, 100));
        assert_eq!(prj_get_version_boms_len(dptr, v1), 0);

        free_prj(dptr);
    }

    #[test]
    fn ffi_prj_subprj_edit() {
        let prj = prjs::Prj::new(1, "SubEditTest", "PN", Some(vec![
            prjs::PrjVersion::new("v1", "Author", None, None),
        ]));
        let dptr = Box::into_raw(Box::new(Box::into_raw(Box::new(prj))));

        let v1 = std::ffi::CString::new("v1").unwrap().into_raw();
        let sv1 = std::ffi::CString::new("sub_v1").unwrap().into_raw();

        /* Add subproject */
        assert!(prj_version_add_subprj(dptr, v1, sv1, 400, 3));

        /* Edit subproject (change quantity) */
        assert!(prj_version_edit_subprj(dptr, v1, sv1, 400, 5));

        /* Should still have 1 subproject (not doubled) */
        assert_eq!(prj_get_version_subprjs_len(dptr, v1), 1);

        free_prj(dptr);
    }

    #[test]
    fn ffi_prj_subprj_quantities() {
        let prj = prjs::Prj::new(1, "QtyTest", "PN", Some(vec![
            prjs::PrjVersion::new("v1", "Author", None, None),
        ]));
        let dptr = Box::into_raw(Box::new(Box::into_raw(Box::new(prj))));

        let v1 = std::ffi::CString::new("v1").unwrap().into_raw();
        let sv1 = std::ffi::CString::new("s1").unwrap().into_raw();
        let sv2 = std::ffi::CString::new("s2").unwrap().into_raw();

        assert!(prj_version_add_subprj(dptr, v1, sv1, 100, 3));
        assert!(prj_version_add_subprj(dptr, v1, sv2, 200, 7));

        let mut qtys: *mut u64 = ptr::null_mut();
        let len = prj_get_version_subprjs_quantities(dptr, v1, &mut qtys);
        assert_eq!(len, 2);
        assert!(!qtys.is_null());

        unsafe {
            let slice = std::slice::from_raw_parts(qtys, len);
            assert_eq!(slice[0], 3);
            assert_eq!(slice[1], 7);
        }

        /* Null safety */
        assert_eq!(prj_get_version_subprjs_quantities(ptr::null_mut(), v1, &mut qtys), 0);

        free_prj(dptr);
    }
}