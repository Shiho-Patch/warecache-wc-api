use std::{ffi::c_char, ptr};
use crate::changelog;
use crate::ffi_string;

// ─── ChangeLogEntry ─────────────────────────────────────────

#[no_mangle]
pub extern "C" fn free_changelog_entry(ptr: *mut *mut changelog::ChangeLogEntry) -> bool {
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

/// Get entity_type as i32 (0=Parts..24=Distfieldmap), -1 on null
#[no_mangle]
pub extern "C" fn changelog_entry_get_entity_type(ptr: *mut *mut changelog::ChangeLogEntry) -> i32 {
    if ptr.is_null() {
        return -1;
    }
    let entry: &changelog::ChangeLogEntry;
    unsafe { entry = & **ptr; }
    match entry.entity_type {
        changelog::EntityType::Parts => 0,
        changelog::EntityType::Parttypes => 1,
        changelog::EntityType::Projects => 2,
        changelog::EntityType::Boms => 3,
        changelog::EntityType::Prjversion => 4,
        changelog::EntityType::Bomversion => 5,
        changelog::EntityType::Ordersources => 6,
        changelog::EntityType::Productionorders => 7,
        changelog::EntityType::Producedprojects => 8,
        changelog::EntityType::Sensors => 9,
        changelog::EntityType::Containers => 10,
        changelog::EntityType::Sensorpos => 11,
        changelog::EntityType::Distributors => 12,
        changelog::EntityType::Distributorparts => 13,
        changelog::EntityType::Distributorpricebreaks => 14,
        changelog::EntityType::Productionorderlines => 15,
        changelog::EntityType::Bomversionparts => 16,
        changelog::EntityType::Prjversionboms => 17,
        changelog::EntityType::Prjsubprjs => 18,
        changelog::EntityType::Partalternates => 19,
        changelog::EntityType::Partinfofields => 20,
        changelog::EntityType::Partinfotitles => 21,
        changelog::EntityType::Containertype => 22,
        changelog::EntityType::Sensortypes => 23,
        changelog::EntityType::Distfieldmap => 24,
    }
}

/// Get change_type as i32 (0=Insert, 1=Update, 2=Delete), -1 on null
#[no_mangle]
pub extern "C" fn changelog_entry_get_change_type(ptr: *mut *mut changelog::ChangeLogEntry) -> i32 {
    if ptr.is_null() {
        return -1;
    }
    let entry: &changelog::ChangeLogEntry;
    unsafe { entry = & **ptr; }
    match entry.change_type {
        changelog::ChangeType::Insert => 0,
        changelog::ChangeType::Update => 1,
        changelog::ChangeType::Delete => 2,
    }
}

/// Get changed_at as Unix epoch seconds (u64), 0 on null
#[no_mangle]
pub extern "C" fn changelog_entry_get_changed_at(ptr: *mut *mut changelog::ChangeLogEntry) -> u64 {
    if ptr.is_null() {
        return 0;
    }
    let entry: &changelog::ChangeLogEntry;
    unsafe { entry = & **ptr; }
    entry.changed_at.timestamp() as u64
}

/// Get entity_data as a JSON string, null on failure
#[no_mangle]
pub extern "C" fn changelog_entry_get_entity_data(ptr: *mut *mut changelog::ChangeLogEntry) -> *mut *mut c_char {
    if ptr.is_null() {
        return ptr::null_mut();
    }
    let entry: &changelog::ChangeLogEntry;
    unsafe { entry = & **ptr; }
    match serde_json::to_string(&entry.entity_data) {
        Ok(json_str) => ffi_string::string_to_cchar_ptr(json_str),
        Err(_) => ptr::null_mut(),
    }
}
