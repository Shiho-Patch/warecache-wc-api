use std::{ffi::c_char, ptr};
use crate::sensors;
use crate::ffi_string;

#[no_mangle]
pub extern "C" fn new_sensor(sn: *const c_char, quantity: u64) -> *mut *mut sensors::Sensor {
    let serial_num_str = ffi_string::const_cchar_to_string(sn);

    let sensor_data = sensors::Sensor::new("", serial_num_str.clone().as_str(), quantity as i64);

    return Box::into_raw(Box::new(Box::into_raw(Box::new(sensor_data))));
}

#[no_mangle]
pub extern "C" fn free_sensor( ptr: *mut *mut sensors::Sensor) -> bool {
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
pub extern "C" fn sensor_get_serial( ptr: *mut *mut sensors::Sensor ) -> *mut *mut c_char {
    if ptr.is_null() {
        return ptr::null_mut();
    }

    let sensor_ref: &mut sensors::Sensor;
    unsafe {
        sensor_ref = &mut **ptr;
    }

    return ffi_string::string_to_cchar_ptr(sensor_ref.serial.clone());
}

#[no_mangle]
pub extern "C" fn sensor_get_quantity(ptr: *mut *mut sensors::Sensor) -> u64 {
    if ptr.is_null() {
        return u64::MAX;
    }

    let sensor_ref: &mut sensors::Sensor;
    unsafe {
        sensor_ref = &mut **ptr;
    }

    return sensor_ref.quantity as u64;
}

#[no_mangle]
pub extern "C" fn sensor_get_last_updated( ptr: *mut *mut sensors::Sensor) -> i64 {
    if ptr.is_null() {
        return 0;
    }

    let sensor_ref: &mut sensors::Sensor;
    unsafe {
        sensor_ref = &mut **ptr;
    }

    match sensor_ref.last_updated {
        Some(v) => {
            v.timestamp()
        },
        None => {
            0
        }
    }
}

#[no_mangle]
pub extern "C" fn sensor_get_first_registered( ptr: *mut *mut sensors::Sensor) -> i64 {
    if ptr.is_null() {
        return 0;
    }

    let sensor_ref: &mut sensors::Sensor;
    unsafe {
        sensor_ref = &mut **ptr;
    }

    return sensor_ref.first_registered.timestamp();
}

#[no_mangle]
pub extern "C" fn sensor_check_registered( ptr: *mut *mut sensors::Sensor) -> bool {
    if ptr.is_null() {
        return false;
    }

    let sensor_ref: &mut sensors::Sensor;
    unsafe {
        sensor_ref = &mut **ptr;
    }

    return sensor_ref.part_type.is_some();
}

/// Get sensor_type name string
#[no_mangle]
pub extern "C" fn sensor_get_sensor_type( ptr: *mut *mut sensors::Sensor ) -> *mut *mut c_char {
    if ptr.is_null() {
        return ptr::null_mut();
    }

    let sensor_ref: &sensors::Sensor;
    unsafe {
        sensor_ref = & **ptr;
    }

    return ffi_string::string_to_cchar_ptr(sensor_ref.sensor_type.clone());
}

/// Get part_type string, or null if not registered
#[no_mangle]
pub extern "C" fn sensor_get_part_type( ptr: *mut *mut sensors::Sensor ) -> *mut *mut c_char {
    if ptr.is_null() {
        return ptr::null_mut();
    }

    let sensor_ref: &sensors::Sensor;
    unsafe {
        sensor_ref = & **ptr;
    }

    match &sensor_ref.part_type {
        Some(v) => ffi_string::string_to_cchar_ptr(v.clone()),
        None => ptr::null_mut()
    }
}

/// Get part_ipn, or -1 if not registered
#[no_mangle]
pub extern "C" fn sensor_get_part_ipn( ptr: *mut *mut sensors::Sensor ) -> i64 {
    if ptr.is_null() {
        return -1;
    }

    let sensor_ref: &sensors::Sensor;
    unsafe {
        sensor_ref = & **ptr;
    }

    match sensor_ref.part_ipn {
        Some(v) => v,
        None => -1
    }
}
