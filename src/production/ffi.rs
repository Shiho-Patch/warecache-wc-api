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

#[no_mangle]
pub extern "C" fn production_order_get_line_project_version(ptr: *mut *mut production::ProductionOrder, idx: usize) -> *mut *mut c_char {
    if ptr.is_null() {
        return ptr::null_mut();
    }
    let order: &production::ProductionOrder;
    unsafe { order = & **ptr; }
    match order.lines.get(idx) {
        Some(line) => ffi_string::string_to_cchar_ptr(line.project_version.clone()),
        None => ptr::null_mut(),
    }
}

// ─── OrderSource contact_info ────────────────────────────────

/// Returns the contact_info JSON as a string, or NULL if absent.
#[no_mangle]
pub extern "C" fn order_source_get_contact_info(ptr: *mut *mut production::OrderSource) -> *mut *mut c_char {
    if ptr.is_null() {
        return ptr::null_mut();
    }
    let src: &production::OrderSource;
    unsafe { src = & **ptr; }
    match &src.contact_info {
        Some(serde_json::Value::String(s)) => ffi_string::string_to_cchar_ptr(s.clone()),
        Some(v) => ffi_string::string_to_cchar_ptr(serde_json::to_string_pretty(v).unwrap_or_default()),
        None => ptr::null_mut(),
    }
}

// ─── Vec free functions ──────────────────────────────────────

#[no_mangle]
pub extern "C" fn free_production_order_vec(ptr: *mut *mut *mut production::ProductionOrder, len: usize) -> bool {
    if ptr.is_null() {
        return false;
    }
    unsafe {
        let outer = Vec::from_raw_parts(ptr, len, len);
        for dptr in outer {
            if !dptr.is_null() {
                let inner = Box::from_raw(dptr);
                if !(*inner).is_null() {
                    let _ = Box::from_raw(*inner);
                }
            }
        }
    }
    true
}

#[no_mangle]
pub extern "C" fn free_order_source_vec(ptr: *mut *mut *mut production::OrderSource, len: usize) -> bool {
    if ptr.is_null() {
        return false;
    }
    unsafe {
        let outer = Vec::from_raw_parts(ptr, len, len);
        for dptr in outer {
            if !dptr.is_null() {
                let inner = Box::from_raw(dptr);
                if !(*inner).is_null() {
                    let _ = Box::from_raw(*inner);
                }
            }
        }
    }
    true
}

#[no_mangle]
pub extern "C" fn free_produced_project_vec(ptr: *mut *mut *mut production::ProducedProject, len: usize) -> bool {
    if ptr.is_null() {
        return false;
    }
    unsafe {
        let outer = Vec::from_raw_parts(ptr, len, len);
        for dptr in outer {
            if !dptr.is_null() {
                let inner = Box::from_raw(dptr);
                if !(*inner).is_null() {
                    let _ = Box::from_raw(*inner);
                }
            }
        }
    }
    true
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

#[cfg(test)]
mod tests {
    use super::*;
    use std::ptr;

    #[test]
    fn test_production_order_get_line_project_version() {
        let order = production::ProductionOrder {
            id: 1,
            requestor: "Test".to_string(),
            status: production::ProductionStatus::Draft,
            time_created: chrono::Utc::now(),
            time_completed: None,
            lines: vec![production::OrderLine {
                project_mpn: "PRJ-001".to_string(),
                project_version: "2.5".to_string(),
                q_ordered: 10,
                q_completed: 0,
            }],
        };
        let dptr = Box::into_raw(Box::new(Box::into_raw(Box::new(order))));
        let ver = production_order_get_line_project_version(dptr, 0);
        assert!(!ver.is_null());
        unsafe {
            let s = std::ffi::CStr::from_ptr(*ver).to_str().unwrap();
            assert_eq!(s, "2.5");
        }
        ffi_string::free_string(ver);
        free_production_order(dptr);
    }

    #[test]
    fn test_production_order_get_line_project_version_null() {
        let result = production_order_get_line_project_version(ptr::null_mut(), 0);
        assert!(result.is_null());
    }

    #[test]
    fn test_production_order_get_line_project_version_oob() {
        let order = production::ProductionOrder {
            id: 1,
            requestor: "Test".to_string(),
            status: production::ProductionStatus::Draft,
            time_created: chrono::Utc::now(),
            time_completed: None,
            lines: vec![],
        };
        let dptr = Box::into_raw(Box::new(Box::into_raw(Box::new(order))));
        let result = production_order_get_line_project_version(dptr, 5);
        assert!(result.is_null());
        free_production_order(dptr);
    }

    #[test]
    fn test_order_source_get_contact_info() {
        let src = production::OrderSource {
            name: "Acme".to_string(),
            contact_info: Some(serde_json::json!({"email": "a@b.com", "phone": "555-1234"})),
        };
        let dptr = Box::into_raw(Box::new(Box::into_raw(Box::new(src))));
        let info = order_source_get_contact_info(dptr);
        assert!(!info.is_null());
        unsafe {
            let s = std::ffi::CStr::from_ptr(*info).to_str().unwrap();
            assert!(s.contains("email"));
            assert!(s.contains("a@b.com"));
        }
        ffi_string::free_string(info);
        free_order_source(dptr);
    }

    #[test]
    fn test_order_source_get_contact_info_none() {
        let src = production::OrderSource {
            name: "Empty".to_string(),
            contact_info: None,
        };
        let dptr = Box::into_raw(Box::new(Box::into_raw(Box::new(src))));
        let info = order_source_get_contact_info(dptr);
        assert!(info.is_null());
        free_order_source(dptr);
    }

    #[test]
    fn test_free_production_order_vec_null() {
        assert!(!free_production_order_vec(ptr::null_mut(), 0));
    }

    #[test]
    fn test_free_order_source_vec_null() {
        assert!(!free_order_source_vec(ptr::null_mut(), 0));
    }

    #[test]
    fn test_free_produced_project_vec_null() {
        assert!(!free_produced_project_vec(ptr::null_mut(), 0));
    }

    #[test]
    fn test_free_production_order_vec_roundtrip() {
        use crate::ffi_string::vec_to_tptr;
        let orders = vec![
            production::ProductionOrder {
                id: 2,
                requestor: "B".to_string(),
                status: production::ProductionStatus::Pending,
                time_created: chrono::Utc::now(),
                time_completed: None,
                lines: vec![],
            },
            production::ProductionOrder {
                id: 1,
                requestor: "A".to_string(),
                status: production::ProductionStatus::Draft,
                time_created: chrono::Utc::now(),
                time_completed: None,
                lines: vec![],
            },
        ];
        let (ptr, len) = vec_to_tptr(orders);
        assert_eq!(len, 2);
        assert!(!ptr.is_null());
        // Verify sorted by id
        unsafe {
            let first = & **(*ptr.add(0));
            assert_eq!(first.id, 1);
        }
        assert!(free_production_order_vec(ptr, len));
    }

    #[test]
    fn test_free_order_source_vec_roundtrip() {
        use crate::ffi_string::vec_to_tptr;
        let sources = vec![
            production::OrderSource { name: "Zebra".to_string(), contact_info: None },
            production::OrderSource { name: "Alpha".to_string(), contact_info: None },
        ];
        let (ptr, len) = vec_to_tptr(sources);
        assert_eq!(len, 2);
        // Verify sorted by name
        unsafe {
            let first = & **(*ptr.add(0));
            assert_eq!(first.name, "Alpha");
        }
        assert!(free_order_source_vec(ptr, len));
    }

    #[test]
    fn test_produced_project_getters() {
        let now = chrono::Utc::now();
        let pp = production::ProducedProject {
            id: 42,
            serial_number: 7,
            project_mpn: "PRJ-001".to_string(),
            project_version: "2.0".to_string(),
            prj_ipn: 100,
            order_id: 5,
            time_completed: Some(now),
        };
        let dptr = Box::into_raw(Box::new(Box::into_raw(Box::new(pp))));

        assert_eq!(produced_project_get_id(dptr), 42);
        assert_eq!(produced_project_get_serial_number(dptr), 7);
        assert_eq!(produced_project_get_prj_ipn(dptr), 100);
        assert_eq!(produced_project_get_order_id(dptr), 5);
        assert_eq!(produced_project_get_time_completed(dptr), now.timestamp() as u64);

        let mpn = produced_project_get_project_mpn(dptr);
        assert!(!mpn.is_null());
        unsafe {
            let s = std::ffi::CStr::from_ptr(*mpn).to_str().unwrap();
            assert_eq!(s, "PRJ-001");
        }
        ffi_string::free_string(mpn);

        let ver = produced_project_get_project_version(dptr);
        assert!(!ver.is_null());
        unsafe {
            let s = std::ffi::CStr::from_ptr(*ver).to_str().unwrap();
            assert_eq!(s, "2.0");
        }
        ffi_string::free_string(ver);

        free_produced_project(dptr);
    }

    #[test]
    fn test_produced_project_getters_null_safety() {
        assert_eq!(produced_project_get_id(ptr::null_mut()), -1);
        assert_eq!(produced_project_get_serial_number(ptr::null_mut()), -1);
        assert!(produced_project_get_project_mpn(ptr::null_mut()).is_null());
        assert!(produced_project_get_project_version(ptr::null_mut()).is_null());
        assert_eq!(produced_project_get_prj_ipn(ptr::null_mut()), -1);
        assert_eq!(produced_project_get_order_id(ptr::null_mut()), -1);
        assert_eq!(produced_project_get_time_completed(ptr::null_mut()), 0);
    }

    #[test]
    fn test_produced_project_time_completed_none() {
        let pp = production::ProducedProject {
            id: 1,
            serial_number: 1,
            project_mpn: "P".to_string(),
            project_version: "1".to_string(),
            prj_ipn: 1,
            order_id: 1,
            time_completed: None,
        };
        let dptr = Box::into_raw(Box::new(Box::into_raw(Box::new(pp))));
        assert_eq!(produced_project_get_time_completed(dptr), 0);
        free_produced_project(dptr);
    }

    #[test]
    fn test_free_produced_project_null() {
        assert!(!free_produced_project(ptr::null_mut()));
    }

    #[test]
    fn test_free_produced_project_roundtrip() {
        let pp = production::ProducedProject {
            id: 10,
            serial_number: 3,
            project_mpn: "PRJ-X".to_string(),
            project_version: "1.0".to_string(),
            prj_ipn: 50,
            order_id: 2,
            time_completed: None,
        };
        let dptr = Box::into_raw(Box::new(Box::into_raw(Box::new(pp))));
        assert!(free_produced_project(dptr));
    }

    #[test]
    fn test_free_produced_project_vec_roundtrip() {
        use crate::ffi_string::vec_to_tptr;
        let produced = vec![
            production::ProducedProject {
                id: 5,
                serial_number: 2,
                project_mpn: "PRJ-B".to_string(),
                project_version: "1.0".to_string(),
                prj_ipn: 20,
                order_id: 1,
                time_completed: None,
            },
            production::ProducedProject {
                id: 2,
                serial_number: 1,
                project_mpn: "PRJ-A".to_string(),
                project_version: "1.0".to_string(),
                prj_ipn: 10,
                order_id: 1,
                time_completed: None,
            },
        ];
        let (ptr, len) = vec_to_tptr(produced);
        assert_eq!(len, 2);
        assert!(!ptr.is_null());
        // Verify sorted by id
        unsafe {
            let first = & **(*ptr.add(0));
            assert_eq!(first.id, 2);
            let second = & **(*ptr.add(1));
            assert_eq!(second.id, 5);
        }
        assert!(free_produced_project_vec(ptr, len));
    }

    #[test]
    fn test_new_status_update_valid() {
        for status in 0..=5 {
            let ptr = new_status_update(status);
            assert!(!ptr.is_null());
            free_status_update(ptr);
        }
    }

    #[test]
    fn test_new_status_update_invalid() {
        assert!(new_status_update(-1).is_null());
        assert!(new_status_update(6).is_null());
        assert!(new_status_update(100).is_null());
    }

    #[test]
    fn test_free_status_update_null() {
        assert!(!free_status_update(ptr::null_mut()));
    }
}
