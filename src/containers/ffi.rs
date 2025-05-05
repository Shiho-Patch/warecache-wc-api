use std::{ffi::c_char, ptr};
use crate::{containers, sensors};
use crate::ffi_string;

#[no_mangle]
pub extern "C" fn new_container(sn: *mut c_char, xmax: u16, ymax: u16) -> *mut *mut containers::Container {
    let serial_num_str = ffi_string::cchar_to_string(sn);

    let sensor_data = containers::Container::new(0, serial_num_str.clone().as_str(), xmax, ymax);

    return Box::into_raw(Box::new(Box::into_raw(Box::new(sensor_data))));
}

#[no_mangle]
pub extern "C" fn free_container( ptr: *mut *mut containers::Container) -> bool {
    if ptr.is_null() {
        return false;
    }
    unsafe {
        let _ = Box::from_raw(ptr);
    }
    return true;
}

