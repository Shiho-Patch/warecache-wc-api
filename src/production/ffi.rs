use std::{ffi::c_char, ptr};
use crate::production;
use crate::ffi_string;

// ─── OrderSource ─────────────────────────────────────────────

#[no_mangle]
pub extern "C" fn new_order_source(name: *const c_char) -> *mut *mut production::OrderSource {
    if name.is_null() {
        return ptr::null_mut();
    }
    let name_str = ffi_string::const_cchar_to_string(name);
    let src = production::OrderSource {
        name: name_str,
        contact_info: None,
    };
    Box::into_raw(Box::new(Box::into_raw(Box::new(src))))
}

#[no_mangle]
pub extern "C" fn free_order_source(ptr: *mut *mut production::OrderSource) -> bool {
    if ptr.is_null() {
        return false;
    }
    unsafe {
        let reference = Box::from_raw(ptr);
        if (*reference).is_null() {
            return false;
        } else {
            let _ = Box::from_raw(*reference);
        }
    }
    true
}

#[no_mangle]
pub extern "C" fn order_source_get_name(ptr: *mut *mut production::OrderSource) -> *mut *mut c_char {
    if ptr.is_null() {
        return ptr::null_mut();
    }
    let src: &production::OrderSource;
    unsafe { src = & **ptr; }
    ffi_string::string_to_cchar_ptr(src.name.clone())
}

// ─── ProductionOrder ─────────────────────────────────────────

#[no_mangle]
pub extern "C" fn free_production_order(ptr: *mut *mut production::ProductionOrder) -> bool {
    if ptr.is_null() {
        return false;
    }
    unsafe {
        let reference = Box::from_raw(ptr);
        if (*reference).is_null() {
            return false;
        } else {
            let _ = Box::from_raw(*reference);
        }
    }
    true
}

#[no_mangle]
pub extern "C" fn production_order_get_id(ptr: *mut *mut production::ProductionOrder) -> i32 {
    if ptr.is_null() {
        return -1;
    }
    let order: &production::ProductionOrder;
    unsafe { order = & **ptr; }
    order.id
}

#[no_mangle]
pub extern "C" fn production_order_get_requestor(ptr: *mut *mut production::ProductionOrder) -> *mut *mut c_char {
    if ptr.is_null() {
        return ptr::null_mut();
    }
    let order: &production::ProductionOrder;
    unsafe { order = & **ptr; }
    ffi_string::string_to_cchar_ptr(order.requestor.clone())
}

#[no_mangle]
pub extern "C" fn production_order_get_status(ptr: *mut *mut production::ProductionOrder) -> i32 {
    if ptr.is_null() {
        return -1;
    }
    let order: &production::ProductionOrder;
    unsafe { order = & **ptr; }
    match order.status {
        production::ProductionStatus::Draft => 0,
        production::ProductionStatus::Pending => 1,
        production::ProductionStatus::Confirmed => 2,
        production::ProductionStatus::InProgress => 3,
        production::ProductionStatus::Completed => 4,
        production::ProductionStatus::Cancelled => 5,
    }
}

#[no_mangle]
pub extern "C" fn production_order_get_time_created(ptr: *mut *mut production::ProductionOrder) -> u64 {
    if ptr.is_null() {
        return 0;
    }
    let order: &production::ProductionOrder;
    unsafe { order = & **ptr; }
    order.time_created.timestamp() as u64
}

#[no_mangle]
pub extern "C" fn production_order_get_time_completed(ptr: *mut *mut production::ProductionOrder) -> u64 {
    if ptr.is_null() {
        return 0;
    }
    let order: &production::ProductionOrder;
    unsafe { order = & **ptr; }
    match order.time_completed {
        Some(t) => t.timestamp() as u64,
        None => 0,
    }
}

#[no_mangle]
pub extern "C" fn production_order_get_line_count(ptr: *mut *mut production::ProductionOrder) -> usize {
    if ptr.is_null() {
        return 0;
    }
    let order: &production::ProductionOrder;
    unsafe { order = & **ptr; }
    order.lines.len()
}

#[no_mangle]
pub extern "C" fn production_order_get_line_project_mpn(ptr: *mut *mut production::ProductionOrder, idx: usize) -> *mut *mut c_char {
    if ptr.is_null() {
        return ptr::null_mut();
    }
    let order: &production::ProductionOrder;
    unsafe { order = & **ptr; }
    match order.lines.get(idx) {
        Some(line) => ffi_string::string_to_cchar_ptr(line.project_mpn.clone()),
        None => ptr::null_mut(),
    }
}

#[no_mangle]
pub extern "C" fn production_order_get_line_q_ordered(ptr: *mut *mut production::ProductionOrder, idx: usize) -> i32 {
    if ptr.is_null() {
        return 0;
    }
    let order: &production::ProductionOrder;
    unsafe { order = & **ptr; }
    match order.lines.get(idx) {
        Some(line) => line.q_ordered,
        None => 0,
    }
}

#[no_mangle]
pub extern "C" fn production_order_get_line_q_completed(ptr: *mut *mut production::ProductionOrder, idx: usize) -> i32 {
    if ptr.is_null() {
        return 0;
    }
    let order: &production::ProductionOrder;
    unsafe { order = & **ptr; }
    match order.lines.get(idx) {
        Some(line) => line.q_completed,
        None => 0,
    }
}

// ─── ProducedProject ─────────────────────────────────────────

#[no_mangle]
pub extern "C" fn free_produced_project(ptr: *mut *mut production::ProducedProject) -> bool {
    if ptr.is_null() {
        return false;
    }
    unsafe {
        let reference = Box::from_raw(ptr);
        if (*reference).is_null() {
            return false;
        } else {
            let _ = Box::from_raw(*reference);
        }
    }
    true
}

#[no_mangle]
pub extern "C" fn produced_project_get_id(ptr: *mut *mut production::ProducedProject) -> i32 {
    if ptr.is_null() {
        return -1;
    }
    let pp: &production::ProducedProject;
    unsafe { pp = & **ptr; }
    pp.id
}

#[no_mangle]
pub extern "C" fn produced_project_get_serial_number(ptr: *mut *mut production::ProducedProject) -> i32 {
    if ptr.is_null() {
        return -1;
    }
    let pp: &production::ProducedProject;
    unsafe { pp = & **ptr; }
    pp.serial_number
}

#[no_mangle]
pub extern "C" fn produced_project_get_project_mpn(ptr: *mut *mut production::ProducedProject) -> *mut *mut c_char {
    if ptr.is_null() {
        return ptr::null_mut();
    }
    let pp: &production::ProducedProject;
    unsafe { pp = & **ptr; }
    ffi_string::string_to_cchar_ptr(pp.project_mpn.clone())
}

#[no_mangle]
pub extern "C" fn produced_project_get_project_version(ptr: *mut *mut production::ProducedProject) -> *mut *mut c_char {
    if ptr.is_null() {
        return ptr::null_mut();
    }
    let pp: &production::ProducedProject;
    unsafe { pp = & **ptr; }
    ffi_string::string_to_cchar_ptr(pp.project_version.clone())
}

#[no_mangle]
pub extern "C" fn produced_project_get_prj_ipn(ptr: *mut *mut production::ProducedProject) -> i32 {
    if ptr.is_null() {
        return -1;
    }
    let pp: &production::ProducedProject;
    unsafe { pp = & **ptr; }
    pp.prj_ipn
}

#[no_mangle]
pub extern "C" fn produced_project_get_order_id(ptr: *mut *mut production::ProducedProject) -> i32 {
    if ptr.is_null() {
        return -1;
    }
    let pp: &production::ProducedProject;
    unsafe { pp = & **ptr; }
    pp.order_id
}

#[no_mangle]
pub extern "C" fn produced_project_get_time_completed(ptr: *mut *mut production::ProducedProject) -> u64 {
    if ptr.is_null() {
        return 0;
    }
    let pp: &production::ProducedProject;
    unsafe { pp = & **ptr; }
    match pp.time_completed {
        Some(t) => t.timestamp() as u64,
        None => 0,
    }
}

// ─── StatusUpdate helper ─────────────────────────────────────

/// Create a StatusUpdate from a numeric status value (0=Draft..5=Cancelled)
#[no_mangle]
pub extern "C" fn new_status_update(status: i32) -> *mut *mut production::StatusUpdate {
    let ps = match status {
        0 => production::ProductionStatus::Draft,
        1 => production::ProductionStatus::Pending,
        2 => production::ProductionStatus::Confirmed,
        3 => production::ProductionStatus::InProgress,
        4 => production::ProductionStatus::Completed,
        5 => production::ProductionStatus::Cancelled,
        _ => return ptr::null_mut(),
    };
    let update = production::StatusUpdate { status: ps };
    Box::into_raw(Box::new(Box::into_raw(Box::new(update))))
}

#[no_mangle]
pub extern "C" fn free_status_update(ptr: *mut *mut production::StatusUpdate) -> bool {
    if ptr.is_null() {
        return false;
    }
    unsafe {
        let reference = Box::from_raw(ptr);
        if (*reference).is_null() {
            return false;
        } else {
            let _ = Box::from_raw(*reference);
        }
    }
    true
}
