use std::{ffi::c_char, ptr};
use crate::api::api_token::{CreateApiTokenRequest, CreateApiTokenResponse, ApiTokenInfo};
use crate::ffi_string;
use chrono::{Utc, TimeZone};


#[no_mangle]
pub extern "C" fn new_api_token_request_ffi(
    label: *const c_char,
    expires_epoch: i64,
) -> *mut *mut CreateApiTokenRequest {
    let label_opt = if label.is_null() {
        None
    } else {
        Some(ffi_string::const_cchar_to_string(label))
    };

    let expires_opt = if expires_epoch <= 0 {
        None
    } else {
        Utc.timestamp_opt(expires_epoch, 0).single()
    };

    let request = CreateApiTokenRequest {
        label: label_opt,
        expires: expires_opt,
    };

    Box::into_raw(Box::new(Box::into_raw(Box::new(request))))
}

#[no_mangle]
pub extern "C" fn free_api_token_request( ptr: *mut *mut CreateApiTokenRequest ) -> bool {
    if ptr.is_null() {
        return false;
    }
    let _ = ffi_string::from_dptr(&ptr);
    return true;
}

#[no_mangle]
pub extern "C" fn api_token_response_get_token( ptr: *mut *mut CreateApiTokenResponse ) -> *mut *mut c_char {
    if ptr.is_null() {
        return ptr::null_mut();
    }
    let resp_ref: &CreateApiTokenResponse;
    unsafe {
        resp_ref = & **ptr;
    }
    ffi_string::string_to_cchar_ptr(resp_ref.token.clone())
}

#[no_mangle]
pub extern "C" fn api_token_response_get_label( ptr: *mut *mut CreateApiTokenResponse ) -> *mut *mut c_char {
    if ptr.is_null() {
        return ptr::null_mut();
    }
    let resp_ref: &CreateApiTokenResponse;
    unsafe {
        resp_ref = & **ptr;
    }
    ffi_string::string_to_cchar_ptr(resp_ref.label.clone())
}

#[no_mangle]
pub extern "C" fn api_token_response_get_created_at( ptr: *mut *mut CreateApiTokenResponse ) -> i64 {
    if ptr.is_null() {
        return 0;
    }
    let resp_ref: &CreateApiTokenResponse;
    unsafe {
        resp_ref = & **ptr;
    }
    resp_ref.created_at.timestamp()
}

#[no_mangle]
pub extern "C" fn api_token_response_get_expires( ptr: *mut *mut CreateApiTokenResponse ) -> i64 {
    if ptr.is_null() {
        return 0;
    }
    let resp_ref: &CreateApiTokenResponse;
    unsafe {
        resp_ref = & **ptr;
    }
    match &resp_ref.expires {
        Some(dt) => dt.timestamp(),
        None => 0,
    }
}

#[no_mangle]
pub extern "C" fn free_api_token_response( ptr: *mut *mut CreateApiTokenResponse ) -> bool {
    if ptr.is_null() {
        return false;
    }
    let _ = ffi_string::from_dptr(&ptr);
    return true;
}

#[no_mangle]
pub extern "C" fn api_token_info_get_label( ptr: *mut *mut ApiTokenInfo ) -> *mut *mut c_char {
    if ptr.is_null() {
        return ptr::null_mut();
    }
    let info_ref: &ApiTokenInfo;
    unsafe {
        info_ref = & **ptr;
    }
    ffi_string::string_to_cchar_ptr(info_ref.label.clone())
}

#[no_mangle]
pub extern "C" fn api_token_info_get_token_type( ptr: *mut *mut ApiTokenInfo ) -> i32 {
    if ptr.is_null() {
        return -1;
    }
    let info_ref: &ApiTokenInfo;
    unsafe {
        info_ref = & **ptr;
    }
    info_ref.token_type
}

#[no_mangle]
pub extern "C" fn api_token_info_get_created_at( ptr: *mut *mut ApiTokenInfo ) -> i64 {
    if ptr.is_null() {
        return 0;
    }
    let info_ref: &ApiTokenInfo;
    unsafe {
        info_ref = & **ptr;
    }
    info_ref.created_at.timestamp()
}

#[no_mangle]
pub extern "C" fn api_token_info_get_expires( ptr: *mut *mut ApiTokenInfo ) -> i64 {
    if ptr.is_null() {
        return 0;
    }
    let info_ref: &ApiTokenInfo;
    unsafe {
        info_ref = & **ptr;
    }
    match &info_ref.expires {
        Some(dt) => dt.timestamp(),
        None => 0,
    }
}

#[no_mangle]
pub extern "C" fn free_api_token_info( ptr: *mut *mut ApiTokenInfo ) -> bool {
    if ptr.is_null() {
        return false;
    }
    let _ = ffi_string::from_dptr(&ptr);
    return true;
}

#[no_mangle]
pub extern "C" fn free_api_token_info_vec( ptr: *mut *mut *mut ApiTokenInfo, len: usize ) -> bool {
    if ptr.is_null() {
        return false;
    }
    return ffi_string::free_boxed_vec(ptr, len);
}


#[cfg(test)]
mod tests {
    use super::*;
    use crate::ffi_string;

    fn make_cstr(s: &str) -> *const c_char {
        std::ffi::CString::new(s).unwrap().into_raw() as *const c_char
    }

    #[test]
    fn ffi_new_request_and_free() {
        let req = new_api_token_request_ffi(make_cstr("test-token"), 0);
        assert!(!req.is_null());
        assert!(free_api_token_request(req));
    }

    #[test]
    fn ffi_new_request_null_label() {
        let req = new_api_token_request_ffi(ptr::null(), 0);
        assert!(!req.is_null());
        // label should be None — request is still valid
        assert!(free_api_token_request(req));
    }

    #[test]
    fn ffi_new_request_with_expiry() {
        let req = new_api_token_request_ffi(make_cstr("expiring"), 1700000000);
        assert!(!req.is_null());
        assert!(free_api_token_request(req));
    }

    #[test]
    fn ffi_response_getters() {
        let resp = CreateApiTokenResponse {
            token: "wc_test123".into(),
            label: "my-label".into(),
            created_at: Utc.timestamp_opt(1700000000, 0).unwrap(),
            expires: Some(Utc.timestamp_opt(1700086400, 0).unwrap()),
        };
        let ptr = Box::into_raw(Box::new(Box::into_raw(Box::new(resp))));

        let token_ptr = api_token_response_get_token(ptr);
        assert_eq!(ffi_string::cchar_ptr_to_string(token_ptr), "wc_test123");

        let label_ptr = api_token_response_get_label(ptr);
        assert_eq!(ffi_string::cchar_ptr_to_string(label_ptr), "my-label");

        assert_eq!(api_token_response_get_created_at(ptr), 1700000000);
        assert_eq!(api_token_response_get_expires(ptr), 1700086400);

        assert!(free_api_token_response(ptr));
    }

    #[test]
    fn ffi_response_no_expiry() {
        let resp = CreateApiTokenResponse {
            token: "wc_noexp".into(),
            label: "perm".into(),
            created_at: Utc.timestamp_opt(1700000000, 0).unwrap(),
            expires: None,
        };
        let ptr = Box::into_raw(Box::new(Box::into_raw(Box::new(resp))));

        assert_eq!(api_token_response_get_expires(ptr), 0);

        assert!(free_api_token_response(ptr));
    }

    #[test]
    fn ffi_info_getters() {
        let info = ApiTokenInfo {
            label: "info-label".into(),
            token_type: 1,
            created_at: Utc.timestamp_opt(1700000000, 0).unwrap(),
            expires: None,
        };
        let ptr = Box::into_raw(Box::new(Box::into_raw(Box::new(info))));

        let label_ptr = api_token_info_get_label(ptr);
        assert_eq!(ffi_string::cchar_ptr_to_string(label_ptr), "info-label");

        assert_eq!(api_token_info_get_token_type(ptr), 1);
        assert_eq!(api_token_info_get_created_at(ptr), 1700000000);
        assert_eq!(api_token_info_get_expires(ptr), 0);

        assert!(free_api_token_info(ptr));
    }

    #[test]
    fn ffi_null_ptr_getters() {
        let null_resp: *mut *mut CreateApiTokenResponse = ptr::null_mut();
        assert!(api_token_response_get_token(null_resp).is_null());
        assert!(api_token_response_get_label(null_resp).is_null());
        assert_eq!(api_token_response_get_created_at(null_resp), 0);
        assert_eq!(api_token_response_get_expires(null_resp), 0);

        let null_info: *mut *mut ApiTokenInfo = ptr::null_mut();
        assert!(api_token_info_get_label(null_info).is_null());
        assert_eq!(api_token_info_get_token_type(null_info), -1);
        assert_eq!(api_token_info_get_created_at(null_info), 0);
        assert_eq!(api_token_info_get_expires(null_info), 0);
    }

    #[test]
    fn ffi_free_null() {
        assert!(!free_api_token_request(ptr::null_mut()));
        assert!(!free_api_token_response(ptr::null_mut()));
        assert!(!free_api_token_info(ptr::null_mut()));
        assert!(!free_api_token_info_vec(ptr::null_mut(), 0));
    }

    #[test]
    fn ffi_info_vec_roundtrip() {
        let tokens = vec![
            ApiTokenInfo { label: "charlie".into(), token_type: 0, created_at: Utc.timestamp_opt(1700000000, 0).unwrap(), expires: None },
            ApiTokenInfo { label: "alpha".into(), token_type: 1, created_at: Utc.timestamp_opt(1700000000, 0).unwrap(), expires: None },
            ApiTokenInfo { label: "bravo".into(), token_type: 0, created_at: Utc.timestamp_opt(1700000000, 0).unwrap(), expires: None },
        ];

        let (tptr, len) = ffi_string::vec_to_tptr::<ApiTokenInfo>(tokens);
        assert_eq!(len, 3);
        assert!(!tptr.is_null());

        // vec_to_tptr sorts by Ord (label), so order is alpha, bravo, charlie
        unsafe {
            let t0 = *tptr.offset(0);
            let t1 = *tptr.offset(1);
            let t2 = *tptr.offset(2);

            let l0 = api_token_info_get_label(t0);
            assert_eq!(ffi_string::cchar_ptr_to_string(l0), "alpha");
            assert_eq!(api_token_info_get_token_type(t0), 1);

            let l1 = api_token_info_get_label(t1);
            assert_eq!(ffi_string::cchar_ptr_to_string(l1), "bravo");
            assert_eq!(api_token_info_get_token_type(t1), 0);

            let l2 = api_token_info_get_label(t2);
            assert_eq!(ffi_string::cchar_ptr_to_string(l2), "charlie");
            assert_eq!(api_token_info_get_token_type(t2), 0);
        }

        assert!(free_api_token_info_vec(tptr, len));
    }
}
