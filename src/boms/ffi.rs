use std::ffi::c_char;
use crate::boms;


#[no_mangle]
pub extern "C" fn new_bom_version(
        bver: *mut *mut boms::Version,
        version: *mut c_char,
    ) -> u32 {
    

    let version_string: String;
    unsafe{
        version_string= std::ffi::CString::from_raw(version).into_string().unwrap();
    }

    let bom_version_data = boms::Version::new( version_string.clone().as_str() );

    unsafe{
        *bver = std::ptr::null_mut();
    }
    unsafe {
        *bver =  Box::into_raw(Box::new(bom_version_data));
    }

    return 0;
}

#[no_mangle]
pub extern "C" fn free_bom_version( ptr: *mut *mut boms::Version  ) -> bool {
    if ptr.is_null(){
        return false;
    }
    unsafe {
        let _ = Box::from_raw(ptr);
    }
    return true;
}



#[no_mangle]
pub extern "C" fn new_bom(
        bom: *mut *mut boms::Bom,
        name: *mut c_char
    ) -> u32 {

    let name_string: String;
    unsafe{
        name_string= std::ffi::CString::from_raw(name).into_string().unwrap();
    }

    let bom_data = boms::Bom::new(
        0,
        name_string.clone().as_str(),
        None
     );

    unsafe{
        *bom = std::ptr::null_mut();
    }
    unsafe {
        *bom =  Box::into_raw(Box::new(bom_data));
    }

    return 0;
}

#[no_mangle]
pub extern "C" fn free_bom( ptr: *mut *mut boms::Bom  ) -> bool {
    if ptr.is_null(){
        return false;
    }
    unsafe {
        let _ = Box::from_raw(ptr);
    }
    return true;
}