use std::{ffi::c_char};
use crate::containers;
use crate::ffi_string;

#[no_mangle]
pub extern "C" fn new_container(sn: *const c_char, xmax: u16, ymax: u16) -> *mut *mut containers::Container {
    let serial_num_str = ffi_string::const_cchar_to_string(sn);

    let sensor_data = containers::Container::new("", serial_num_str.clone().as_str(), "", xmax, ymax);

    return Box::into_raw(Box::new(Box::into_raw(Box::new(sensor_data))));
}

#[no_mangle]
pub extern "C" fn free_container( ptr: *mut *mut containers::Container) -> bool {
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
pub extern "C" fn container_get_dimension_x( ptr: *mut *mut containers::Container) -> u16 {
    if ptr.is_null() {
        return u16::MAX;
    }

    let container_ref: &mut containers::Container;
    unsafe {
        container_ref = &mut **ptr;
    }
    return container_ref.xmax;
}

#[no_mangle]
pub extern "C" fn container_get_dimension_y( ptr: *mut *mut containers::Container) -> u16 {
    if ptr.is_null() {
        return u16::MAX;
    }

    let container_ref: &mut containers::Container;
    unsafe {
        container_ref = &mut **ptr;
    }
    return container_ref.ymax;
}

#[no_mangle]
pub extern "C" fn container_get_serial( ptr: *mut *mut containers::Container, sn: *mut *mut c_char) -> usize {
    if ptr.is_null() {
        return 0;
    }

    let container_ref: &mut containers::Container;
    unsafe {
        container_ref = &mut **ptr;
    }
    let serial = container_ref.sn.clone();
    let length = serial.len();
    let cstring = ffi_string::string_to_cchar(serial);
    if sn.is_null() {
        return 0;
    }
    unsafe {
        *sn = cstring;
    }
    return length;
}

#[no_mangle]
pub extern "C" fn container_get_ipn( ptr: *mut *mut containers::Container) -> u64 {
    if ptr.is_null() {
        return 0;
    }

    let container_ref: &mut containers::Container;
    unsafe {
        container_ref = &mut **ptr;
    }
    return container_ref.ipn as u64;

}

/// Get container location string
#[no_mangle]
pub extern "C" fn container_get_location( ptr: *mut *mut containers::Container) -> *mut *mut c_char {
    if ptr.is_null() {
        return std::ptr::null_mut();
    }

    let container_ref: &containers::Container;
    unsafe {
        container_ref = & **ptr;
    }
    return ffi_string::string_to_cchar_ptr(container_ref.location.clone());
}

/// Get container type string
#[no_mangle]
pub extern "C" fn container_get_container_type( ptr: *mut *mut containers::Container) -> *mut *mut c_char {
    if ptr.is_null() {
        return std::ptr::null_mut();
    }

    let container_ref: &containers::Container;
    unsafe {
        container_ref = & **ptr;
    }
    return ffi_string::string_to_cchar_ptr(container_ref.container_type.clone());
}