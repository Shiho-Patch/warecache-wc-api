use std::ffi::c_char;
use crate::prjs;


#[no_mangle]
pub extern "C" fn new_prj_version(
        bver: *mut *mut prjs::Version,
        version: *mut c_char,
        author: *mut c_char,
    ) -> u32 {

    let version_string: String;
    let author_string: String;

    unsafe{
        version_string= std::ffi::CString::from_raw(version).into_string().unwrap();
        author_string= std::ffi::CString::from_raw(author).into_string().unwrap();

    }

    let prj_version_data = prjs::Version::new( version_string.clone().as_str(), author_string.clone().as_str(), None, None );

    unsafe{
        *bver = std::ptr::null_mut();
    }
    unsafe {
        *bver =  Box::into_raw(Box::new(prj_version_data));
    }

    return 0;
}

#[no_mangle]
pub extern "C" fn free_prj_version( ptr: *mut *mut prjs::Version  ) -> bool {
    if ptr.is_null(){
        return false;
    }
    unsafe {
        let _ = Box::from_raw(ptr);
    }
    return true;
}



#[no_mangle]
pub extern "C" fn new_prj(
        bom: *mut *mut prjs::Prj,
        name: *mut c_char,
        pn: *mut c_char,
    ) -> u32 {

    let name_string: String;
    let pn_string: String;

    unsafe{
        name_string= std::ffi::CString::from_raw(name).into_string().unwrap();
        pn_string= std::ffi::CString::from_raw(pn).into_string().unwrap();

    }

    let prj_data = prjs::Prj::new(
        0,
        name_string.clone().as_str(),
        pn_string.clone().as_str(),
        None
     );

    unsafe{
        *bom = std::ptr::null_mut();
    }
    unsafe {
        *bom =  Box::into_raw(Box::new(prj_data));
    }

    return 0;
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