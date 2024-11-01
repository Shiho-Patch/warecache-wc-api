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
        let _ = Box::from_raw(ptr);
    }
    return true;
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
pub extern "C" fn prj_new_version( ptr: *mut *mut prjs::Prj, 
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
        ipn: ipn,
        version: subver_string,
        q: q
    };

    /* Find the specific version, and add the item to it */
    prj_ref.get_ver(&prjver_string).add_subprj(subprj);

    return true;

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
        ipn: ipn,
        version: subver_string.clone(),
        q: q
    };

    prj_ref.get_ver(&prjver_string).rm_subprj(ipn, &subver_string);

    /* Find the specific version, and add the item to it */
    prj_ref.get_ver(&prjver_string).add_subprj(subprj);

    return true;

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

    prj_ref.get_ver(&prjver_string).rm_subprj(ipn, &subver_string);
    return true;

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
        ipn: ipn,
        version: subver_string
    };

    /* Find the specific version, and add the item to it */
    prj_ref.get_ver(&prjver_string).add_bom(bom);

    return true;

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

    prj_ref.get_ver(&prjver_string).rm_subprj(ipn, &bomver_string);
    return true;

}
