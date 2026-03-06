use std::{ffi::c_char, ptr};
use crate::api::distributor::{Distributor, FieldMap, DiscoveryResult};
use crate::ffi_string;

// ─── Distributor getters ─────────────────────────────────────

#[no_mangle]
pub extern "C" fn distributor_get_id( ptr: *mut *mut Distributor ) -> i32 {
    if ptr.is_null() {
        return -1;
    }
    let dist: &Distributor;
    unsafe { dist = & **ptr; }
    dist.id
}

#[no_mangle]
pub extern "C" fn distributor_get_name( ptr: *mut *mut Distributor ) -> *mut *mut c_char {
    if ptr.is_null() {
        return ptr::null_mut();
    }
    let dist: &Distributor;
    unsafe { dist = & **ptr; }
    ffi_string::string_to_cchar_ptr(dist.name.clone())
}

#[no_mangle]
pub extern "C" fn distributor_get_plugin( ptr: *mut *mut Distributor ) -> *mut *mut c_char {
    if ptr.is_null() {
        return ptr::null_mut();
    }
    let dist: &Distributor;
    unsafe { dist = & **ptr; }
    ffi_string::string_to_cchar_ptr(dist.plugin.clone())
}

#[no_mangle]
pub extern "C" fn distributor_get_plugin_enabled( ptr: *mut *mut Distributor ) -> bool {
    if ptr.is_null() {
        return false;
    }
    let dist: &Distributor;
    unsafe { dist = & **ptr; }
    dist.plugin_enabled
}

#[no_mangle]
pub extern "C" fn distributor_get_last_synced( ptr: *mut *mut Distributor ) -> *mut *mut c_char {
    if ptr.is_null() {
        return ptr::null_mut();
    }
    let dist: &Distributor;
    unsafe { dist = & **ptr; }
    match &dist.last_synced {
        Some(s) => ffi_string::string_to_cchar_ptr(s.clone()),
        None => ptr::null_mut(),
    }
}

/// Returns the part_types string array via out-param. Returns count.
#[no_mangle]
pub extern "C" fn distributor_get_part_types(
    ptr: *mut *mut Distributor,
    out: *mut *mut *mut c_char,
) -> usize {
    if ptr.is_null() || out.is_null() {
        return 0;
    }
    let dist: &Distributor;
    unsafe { dist = & **ptr; }
    let (arr, len) = ffi_string::string_vec_to_cchar_ptr(dist.part_types.clone());
    unsafe { *out = arr; }
    len
}

#[no_mangle]
pub extern "C" fn free_distributor( ptr: *mut *mut Distributor ) -> bool {
    ffi_string::free_dptr(ptr)
}

#[no_mangle]
pub extern "C" fn free_distributor_vec( ptr: *mut *mut *mut Distributor, len: usize ) -> bool {
    if ptr.is_null() {
        return false;
    }
    ffi_string::free_vec(ptr, len)
}

// ─── FieldMap getters ────────────────────────────────────────

#[no_mangle]
pub extern "C" fn field_map_get_dist_id( ptr: *mut *mut FieldMap ) -> i32 {
    if ptr.is_null() {
        return -1;
    }
    let fm: &FieldMap;
    unsafe { fm = & **ptr; }
    fm.dist_id
}

#[no_mangle]
pub extern "C" fn field_map_get_dist_name( ptr: *mut *mut FieldMap ) -> *mut *mut c_char {
    if ptr.is_null() {
        return ptr::null_mut();
    }
    let fm: &FieldMap;
    unsafe { fm = & **ptr; }
    ffi_string::string_to_cchar_ptr(fm.dist_name.clone())
}

#[no_mangle]
pub extern "C" fn field_map_get_ptype_id( ptr: *mut *mut FieldMap ) -> i32 {
    if ptr.is_null() {
        return -1;
    }
    let fm: &FieldMap;
    unsafe { fm = & **ptr; }
    fm.ptype_id
}

#[no_mangle]
pub extern "C" fn field_map_get_ptype_name( ptr: *mut *mut FieldMap ) -> *mut *mut c_char {
    if ptr.is_null() {
        return ptr::null_mut();
    }
    let fm: &FieldMap;
    unsafe { fm = & **ptr; }
    ffi_string::string_to_cchar_ptr(fm.ptype_name.clone())
}

#[no_mangle]
pub extern "C" fn field_map_get_dist_field_name( ptr: *mut *mut FieldMap ) -> *mut *mut c_char {
    if ptr.is_null() {
        return ptr::null_mut();
    }
    let fm: &FieldMap;
    unsafe { fm = & **ptr; }
    ffi_string::string_to_cchar_ptr(fm.dist_field_name.clone())
}

#[no_mangle]
pub extern "C" fn field_map_get_wc_field_name( ptr: *mut *mut FieldMap ) -> *mut *mut c_char {
    if ptr.is_null() {
        return ptr::null_mut();
    }
    let fm: &FieldMap;
    unsafe { fm = & **ptr; }
    ffi_string::string_to_cchar_ptr(fm.wc_field_name.clone())
}

#[no_mangle]
pub extern "C" fn free_field_map( ptr: *mut *mut FieldMap ) -> bool {
    ffi_string::free_dptr(ptr)
}

#[no_mangle]
pub extern "C" fn free_field_map_vec( ptr: *mut *mut *mut FieldMap, len: usize ) -> bool {
    if ptr.is_null() {
        return false;
    }
    ffi_string::free_vec(ptr, len)
}

// ─── DiscoveryResult getters ─────────────────────────────────

#[no_mangle]
pub extern "C" fn discovery_result_get_ptype_name( ptr: *mut *mut DiscoveryResult ) -> *mut *mut c_char {
    if ptr.is_null() {
        return ptr::null_mut();
    }
    let dr: &DiscoveryResult;
    unsafe { dr = & **ptr; }
    ffi_string::string_to_cchar_ptr(dr.ptype_name.clone())
}

#[no_mangle]
pub extern "C" fn discovery_result_get_ptype_id( ptr: *mut *mut DiscoveryResult ) -> i32 {
    if ptr.is_null() {
        return -1;
    }
    let dr: &DiscoveryResult;
    unsafe { dr = & **ptr; }
    dr.ptype_id
}

/// Returns the dist_fields string array via out-param. Returns count.
#[no_mangle]
pub extern "C" fn discovery_result_get_dist_fields(
    ptr: *mut *mut DiscoveryResult,
    out: *mut *mut *mut c_char,
) -> usize {
    if ptr.is_null() || out.is_null() {
        return 0;
    }
    let dr: &DiscoveryResult;
    unsafe { dr = & **ptr; }
    let (arr, len) = ffi_string::string_vec_to_cchar_ptr(dr.dist_fields.clone());
    unsafe { *out = arr; }
    len
}

/// Returns the wc_fields string array via out-param. Returns count.
#[no_mangle]
pub extern "C" fn discovery_result_get_wc_fields(
    ptr: *mut *mut DiscoveryResult,
    out: *mut *mut *mut c_char,
) -> usize {
    if ptr.is_null() || out.is_null() {
        return 0;
    }
    let dr: &DiscoveryResult;
    unsafe { dr = & **ptr; }
    let (arr, len) = ffi_string::string_vec_to_cchar_ptr(dr.wc_fields.clone());
    unsafe { *out = arr; }
    len
}

/// Look up a mapping: given a dist_field name, return the mapped wc_field or null.
#[no_mangle]
pub extern "C" fn discovery_result_get_mapping(
    ptr: *mut *mut DiscoveryResult,
    dist_field: *const c_char,
) -> *mut *mut c_char {
    if ptr.is_null() || dist_field.is_null() {
        return ptr::null_mut();
    }
    let dr: &DiscoveryResult;
    unsafe { dr = & **ptr; }
    let key = ffi_string::const_cchar_to_string(dist_field);
    match dr.existing_mappings.get(&key) {
        Some(val) => ffi_string::string_to_cchar_ptr(val.clone()),
        None => ptr::null_mut(),
    }
}

#[no_mangle]
pub extern "C" fn discovery_result_get_mapping_count( ptr: *mut *mut DiscoveryResult ) -> usize {
    if ptr.is_null() {
        return 0;
    }
    let dr: &DiscoveryResult;
    unsafe { dr = & **ptr; }
    dr.existing_mappings.len()
}

#[no_mangle]
pub extern "C" fn free_discovery_result( ptr: *mut *mut DiscoveryResult ) -> bool {
    ffi_string::free_dptr(ptr)
}

#[no_mangle]
pub extern "C" fn free_discovery_result_vec( ptr: *mut *mut *mut DiscoveryResult, len: usize ) -> bool {
    if ptr.is_null() {
        return false;
    }
    ffi_string::free_vec(ptr, len)
}


#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashMap;

    fn make_distributor() -> *mut *mut Distributor {
        let d = Distributor {
            id: 42,
            name: "DigiKey".to_string(),
            plugin: "digikey_v3".to_string(),
            plugin_enabled: true,
            last_synced: Some("2025-01-15T10:30:00Z".to_string()),
            part_types: vec!["resistor".to_string(), "capacitor".to_string()],
        };
        Box::into_raw(Box::new(Box::into_raw(Box::new(d))))
    }

    fn make_field_map() -> *mut *mut FieldMap {
        let fm = FieldMap {
            dist_id: 1,
            dist_name: "DigiKey".to_string(),
            ptype_id: 5,
            ptype_name: "resistor".to_string(),
            dist_field_name: "Resistance".to_string(),
            wc_field_name: "resistance".to_string(),
        };
        Box::into_raw(Box::new(Box::into_raw(Box::new(fm))))
    }

    fn make_discovery_result() -> *mut *mut DiscoveryResult {
        let mut mappings = HashMap::new();
        mappings.insert("Resistance".to_string(), "resistance".to_string());
        let dr = DiscoveryResult {
            ptype_name: "resistor".to_string(),
            ptype_id: 5,
            dist_fields: vec!["Resistance".to_string(), "Package".to_string()],
            wc_fields: vec!["resistance".to_string(), "package".to_string()],
            existing_mappings: mappings,
        };
        Box::into_raw(Box::new(Box::into_raw(Box::new(dr))))
    }

    #[test]
    fn test_distributor_getters() {
        let dptr = make_distributor();

        assert_eq!(distributor_get_id(dptr), 42);

        let name = distributor_get_name(dptr);
        assert!(!name.is_null());
        assert_eq!(ffi_string::cchar_ptr_to_string(name), "DigiKey");

        let plugin = distributor_get_plugin(dptr);
        assert!(!plugin.is_null());
        assert_eq!(ffi_string::cchar_ptr_to_string(plugin), "digikey_v3");

        assert_eq!(distributor_get_plugin_enabled(dptr), true);

        let synced = distributor_get_last_synced(dptr);
        assert!(!synced.is_null());
        assert_eq!(ffi_string::cchar_ptr_to_string(synced), "2025-01-15T10:30:00Z");

        free_distributor(dptr);
    }

    #[test]
    fn test_distributor_null_safety() {
        let null: *mut *mut Distributor = ptr::null_mut();
        assert_eq!(distributor_get_id(null), -1);
        assert!(distributor_get_name(null).is_null());
        assert!(distributor_get_plugin(null).is_null());
        assert_eq!(distributor_get_plugin_enabled(null), false);
        assert!(distributor_get_last_synced(null).is_null());
        assert!(!free_distributor(null));
        assert!(!free_distributor_vec(ptr::null_mut(), 0));
    }

    #[test]
    fn test_distributor_part_types() {
        let dptr = make_distributor();
        let mut out: *mut *mut c_char = ptr::null_mut();
        let count = distributor_get_part_types(dptr, &mut out);
        assert_eq!(count, 2);
        assert!(!out.is_null());
        unsafe {
            let s0 = std::ffi::CStr::from_ptr(*out.add(0)).to_str().unwrap();
            let s1 = std::ffi::CStr::from_ptr(*out.add(1)).to_str().unwrap();
            assert_eq!(s0, "capacitor");
            assert_eq!(s1, "resistor");
        }
        ffi_string::free_string_vec(out, count);
        free_distributor(dptr);
    }

    #[test]
    fn test_distributor_part_types_empty() {
        let d = Distributor {
            id: 1,
            name: "Test".to_string(),
            plugin: "none".to_string(),
            plugin_enabled: false,
            last_synced: None,
            part_types: Vec::new(),
        };
        let dptr = Box::into_raw(Box::new(Box::into_raw(Box::new(d))));
        let mut out: *mut *mut c_char = ptr::null_mut();
        let count = distributor_get_part_types(dptr, &mut out);
        assert_eq!(count, 0);
        free_distributor(dptr);
    }

    #[test]
    fn test_distributor_part_types_null_safety() {
        let null: *mut *mut Distributor = ptr::null_mut();
        let mut out: *mut *mut c_char = ptr::null_mut();
        assert_eq!(distributor_get_part_types(null, &mut out), 0);
    }

    #[test]
    fn test_distributor_last_synced_none() {
        let d = Distributor {
            id: 1,
            name: "Test".to_string(),
            plugin: "none".to_string(),
            plugin_enabled: false,
            last_synced: None,
            part_types: Vec::new(),
        };
        let dptr = Box::into_raw(Box::new(Box::into_raw(Box::new(d))));
        assert!(distributor_get_last_synced(dptr).is_null());
        free_distributor(dptr);
    }

    #[test]
    fn test_field_map_getters() {
        let dptr = make_field_map();

        assert_eq!(field_map_get_dist_id(dptr), 1);

        let dn = field_map_get_dist_name(dptr);
        assert_eq!(ffi_string::cchar_ptr_to_string(dn), "DigiKey");

        assert_eq!(field_map_get_ptype_id(dptr), 5);

        let pn = field_map_get_ptype_name(dptr);
        assert_eq!(ffi_string::cchar_ptr_to_string(pn), "resistor");

        let dfn = field_map_get_dist_field_name(dptr);
        assert_eq!(ffi_string::cchar_ptr_to_string(dfn), "Resistance");

        let wfn = field_map_get_wc_field_name(dptr);
        assert_eq!(ffi_string::cchar_ptr_to_string(wfn), "resistance");

        free_field_map(dptr);
    }

    #[test]
    fn test_field_map_null_safety() {
        let null: *mut *mut FieldMap = ptr::null_mut();
        assert_eq!(field_map_get_dist_id(null), -1);
        assert!(field_map_get_dist_name(null).is_null());
        assert_eq!(field_map_get_ptype_id(null), -1);
        assert!(field_map_get_ptype_name(null).is_null());
        assert!(field_map_get_dist_field_name(null).is_null());
        assert!(field_map_get_wc_field_name(null).is_null());
        assert!(!free_field_map(null));
        assert!(!free_field_map_vec(ptr::null_mut(), 0));
    }

    #[test]
    fn test_discovery_result_getters() {
        let dptr = make_discovery_result();

        let pn = discovery_result_get_ptype_name(dptr);
        assert_eq!(ffi_string::cchar_ptr_to_string(pn), "resistor");

        assert_eq!(discovery_result_get_ptype_id(dptr), 5);

        // dist_fields
        let mut out: *mut *mut c_char = ptr::null_mut();
        let count = discovery_result_get_dist_fields(dptr, &mut out);
        assert_eq!(count, 2);
        assert!(!out.is_null());
        unsafe {
            // string_vec_to_cchar_ptr sorts, so: Package, Resistance
            let s0 = std::ffi::CStr::from_ptr(*out.add(0)).to_str().unwrap();
            assert_eq!(s0, "Package");
        }
        ffi_string::free_string_vec(out, count);

        // wc_fields
        let mut out2: *mut *mut c_char = ptr::null_mut();
        let count2 = discovery_result_get_wc_fields(dptr, &mut out2);
        assert_eq!(count2, 2);
        ffi_string::free_string_vec(out2, count2);

        // mapping lookup
        let key = std::ffi::CString::new("Resistance").unwrap();
        let val = discovery_result_get_mapping(dptr, key.as_ptr());
        assert!(!val.is_null());
        assert_eq!(ffi_string::cchar_ptr_to_string(val), "resistance");

        // missing mapping
        let key2 = std::ffi::CString::new("NoSuchField").unwrap();
        let val2 = discovery_result_get_mapping(dptr, key2.as_ptr());
        assert!(val2.is_null());

        assert_eq!(discovery_result_get_mapping_count(dptr), 1);

        free_discovery_result(dptr);
    }

    #[test]
    fn test_discovery_result_null_safety() {
        let null: *mut *mut DiscoveryResult = ptr::null_mut();
        assert!(discovery_result_get_ptype_name(null).is_null());
        assert_eq!(discovery_result_get_ptype_id(null), -1);
        let mut out: *mut *mut c_char = ptr::null_mut();
        assert_eq!(discovery_result_get_dist_fields(null, &mut out), 0);
        assert_eq!(discovery_result_get_wc_fields(null, &mut out), 0);
        assert!(discovery_result_get_mapping(null, ptr::null()).is_null());
        assert_eq!(discovery_result_get_mapping_count(null), 0);
        assert!(!free_discovery_result(null));
        assert!(!free_discovery_result_vec(ptr::null_mut(), 0));
    }

    #[test]
    fn test_distributor_vec_roundtrip() {
        let dists = vec![
            Distributor { id: 2, name: "Mouser".to_string(), plugin: "mouser".to_string(), plugin_enabled: false, last_synced: None, part_types: Vec::new() },
            Distributor { id: 1, name: "DigiKey".to_string(), plugin: "digikey".to_string(), plugin_enabled: true, last_synced: None, part_types: Vec::new() },
        ];
        let (tptr, len) = ffi_string::vec_to_tptr(dists);
        assert_eq!(len, 2);
        assert!(!tptr.is_null());
        // Sorted by name: DigiKey, Mouser
        unsafe {
            let first = *tptr.add(0);
            assert_eq!(distributor_get_id(first), 1);
        }
        assert!(free_distributor_vec(tptr, len));
    }

    #[test]
    fn test_field_map_vec_roundtrip() {
        let maps = vec![
            FieldMap { dist_id: 1, dist_name: "Z".to_string(), ptype_id: 1, ptype_name: "a".to_string(), dist_field_name: "x".to_string(), wc_field_name: "y".to_string() },
            FieldMap { dist_id: 2, dist_name: "A".to_string(), ptype_id: 2, ptype_name: "b".to_string(), dist_field_name: "m".to_string(), wc_field_name: "n".to_string() },
        ];
        let (tptr, len) = ffi_string::vec_to_tptr(maps);
        assert_eq!(len, 2);
        // Sorted by dist_name: A, Z
        unsafe {
            let first = *tptr.add(0);
            assert_eq!(field_map_get_dist_id(first), 2);
        }
        assert!(free_field_map_vec(tptr, len));
    }

    #[test]
    fn test_discovery_result_vec_roundtrip() {
        let results = vec![
            DiscoveryResult { ptype_name: "capacitor".to_string(), ptype_id: 2, dist_fields: vec![], wc_fields: vec![], existing_mappings: HashMap::new() },
            DiscoveryResult { ptype_name: "resistor".to_string(), ptype_id: 1, dist_fields: vec![], wc_fields: vec![], existing_mappings: HashMap::new() },
        ];
        let (tptr, len) = ffi_string::vec_to_tptr(results);
        assert_eq!(len, 2);
        // Sorted by ptype_name: capacitor, resistor
        unsafe {
            let first = *tptr.add(0);
            assert_eq!(discovery_result_get_ptype_id(first), 2);
        }
        assert!(free_discovery_result_vec(tptr, len));
    }
}
