use std::ffi::c_char;
use crate::parts;


#[no_mangle]
pub extern "C" fn new_part( 
        part: *mut *mut parts::Part,
        q: u64, 
        status: u64, 
        mpn: *mut c_char, 
        mfg: *mut c_char,
        ptype: *mut c_char,
    ) -> u32 {
    let mfg_string: String;
    let mpn_string: String;
    let ptype_string: String;
    unsafe {
        mfg_string = std::ffi::CString::from_raw(mfg).into_string().unwrap();
        mpn_string = std::ffi::CString::from_raw(mpn).into_string().unwrap();
        ptype_string = std::ffi::CString::from_raw(ptype).into_string().unwrap();
    }

    let part_data = parts::Part::new(
        0,
        q,
        status.into(),
        ptype_string,
        mfg_string,
        mpn_string
    );

    unsafe{
        *part = std::ptr::null_mut();
    }
    unsafe {
        *part =  Box::into_raw(Box::new(part_data));
    }
    return 0; 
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

/* Send part to server */