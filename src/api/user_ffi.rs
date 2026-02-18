use std::{ffi::c_char, ptr};
use crate::api::user::{User, UserRole};
use crate::ffi_string;


#[no_mangle]
pub extern "C" fn new_user_ffi(
    username: *const c_char,
    email: *const c_char,
    first_name: *const c_char,
    last_name: *const c_char,
    role: i32,
) -> *mut *mut User {
    if username.is_null() || email.is_null() || first_name.is_null() || last_name.is_null() {
        return ptr::null_mut();
    }

    let user_role = match role {
        0 => UserRole::GuestRole,
        1 => UserRole::DefaultRole,
        2 => UserRole::AdminRole,
        _ => UserRole::DefaultRole,
    };

    let user = User {
        username: ffi_string::const_cchar_to_string(username),
        email: ffi_string::const_cchar_to_string(email),
        first_name: ffi_string::const_cchar_to_string(first_name),
        last_name: ffi_string::const_cchar_to_string(last_name),
        role: user_role,
    };

    Box::into_raw(Box::new(Box::into_raw(Box::new(user))))
}

#[no_mangle]
pub extern "C" fn free_user( ptr: *mut *mut User ) -> bool {
    if ptr.is_null() {
        return false;
    }
    let _ = ffi_string::from_dptr(&ptr);
    return true;
}

#[no_mangle]
pub extern "C" fn free_user_vec( ptr: *mut *mut *mut User, len: usize ) -> bool {
    if ptr.is_null() {
        return false;
    }
    return ffi_string::free_boxed_vec(ptr, len);
}

#[no_mangle]
pub extern "C" fn user_get_username( ptr: *mut *mut User ) -> *mut *mut c_char {
    if ptr.is_null() {
        return ptr::null_mut();
    }
    let user_ref: &User;
    unsafe {
        user_ref = & **ptr;
    }
    ffi_string::string_to_cchar_ptr(user_ref.username.clone())
}

#[no_mangle]
pub extern "C" fn user_get_email( ptr: *mut *mut User ) -> *mut *mut c_char {
    if ptr.is_null() {
        return ptr::null_mut();
    }
    let user_ref: &User;
    unsafe {
        user_ref = & **ptr;
    }
    ffi_string::string_to_cchar_ptr(user_ref.email.clone())
}

#[no_mangle]
pub extern "C" fn user_get_first_name( ptr: *mut *mut User ) -> *mut *mut c_char {
    if ptr.is_null() {
        return ptr::null_mut();
    }
    let user_ref: &User;
    unsafe {
        user_ref = & **ptr;
    }
    ffi_string::string_to_cchar_ptr(user_ref.first_name.clone())
}

#[no_mangle]
pub extern "C" fn user_get_last_name( ptr: *mut *mut User ) -> *mut *mut c_char {
    if ptr.is_null() {
        return ptr::null_mut();
    }
    let user_ref: &User;
    unsafe {
        user_ref = & **ptr;
    }
    ffi_string::string_to_cchar_ptr(user_ref.last_name.clone())
}

#[no_mangle]
pub extern "C" fn user_get_role( ptr: *mut *mut User ) -> i32 {
    if ptr.is_null() {
        return -1;
    }
    let user_ref: &User;
    unsafe {
        user_ref = & **ptr;
    }
    match user_ref.role {
        UserRole::GuestRole => 0,
        UserRole::DefaultRole => 1,
        UserRole::AdminRole => 2,
        UserRole::NumRoles => 3,
    }
}


#[cfg(test)]
mod tests {
    use super::*;
    use crate::ffi_string;

    fn make_cstr(s: &str) -> *const c_char {
        std::ffi::CString::new(s).unwrap().into_raw() as *const c_char
    }

    #[test]
    fn ffi_new_user_and_getters() {
        let user = new_user_ffi(
            make_cstr("admin"),
            make_cstr("admin@example.com"),
            make_cstr("Alice"),
            make_cstr("Smith"),
            2,
        );
        assert!(!user.is_null());

        let uname = user_get_username(user);
        assert_eq!(ffi_string::cchar_ptr_to_string(uname), "admin");

        let email = user_get_email(user);
        assert_eq!(ffi_string::cchar_ptr_to_string(email), "admin@example.com");

        let fname = user_get_first_name(user);
        assert_eq!(ffi_string::cchar_ptr_to_string(fname), "Alice");

        let lname = user_get_last_name(user);
        assert_eq!(ffi_string::cchar_ptr_to_string(lname), "Smith");

        assert_eq!(user_get_role(user), 2);

        assert!(free_user(user));
    }

    #[test]
    fn ffi_new_user_null_args() {
        let result = new_user_ffi(
            ptr::null(),
            make_cstr("e@e.com"),
            make_cstr("A"),
            make_cstr("B"),
            1,
        );
        assert!(result.is_null());
    }

    #[test]
    fn ffi_role_mapping() {
        let guest = new_user_ffi(make_cstr("g"), make_cstr("g@g"), make_cstr("G"), make_cstr("G"), 0);
        assert_eq!(user_get_role(guest), 0);
        free_user(guest);

        let default = new_user_ffi(make_cstr("d"), make_cstr("d@d"), make_cstr("D"), make_cstr("D"), 1);
        assert_eq!(user_get_role(default), 1);
        free_user(default);

        let admin = new_user_ffi(make_cstr("a"), make_cstr("a@a"), make_cstr("A"), make_cstr("A"), 2);
        assert_eq!(user_get_role(admin), 2);
        free_user(admin);

        // Invalid role defaults to DefaultRole (1)
        let invalid = new_user_ffi(make_cstr("x"), make_cstr("x@x"), make_cstr("X"), make_cstr("X"), 99);
        assert_eq!(user_get_role(invalid), 1);
        free_user(invalid);
    }

    #[test]
    fn ffi_null_ptr_getters() {
        let null: *mut *mut User = ptr::null_mut();
        assert!(user_get_username(null).is_null());
        assert!(user_get_email(null).is_null());
        assert!(user_get_first_name(null).is_null());
        assert!(user_get_last_name(null).is_null());
        assert_eq!(user_get_role(null), -1);
    }

    #[test]
    fn ffi_free_null() {
        assert!(!free_user(ptr::null_mut()));
        assert!(!free_user_vec(ptr::null_mut(), 0));
    }

    #[test]
    fn ffi_user_vec_roundtrip() {
        let users = vec![
            User { username: "charlie".into(), first_name: "C".into(), last_name: "C".into(), email: "c@c".into(), role: UserRole::GuestRole },
            User { username: "alice".into(), first_name: "A".into(), last_name: "A".into(), email: "a@a".into(), role: UserRole::AdminRole },
            User { username: "bob".into(), first_name: "B".into(), last_name: "B".into(), email: "b@b".into(), role: UserRole::DefaultRole },
        ];

        let (tptr, len) = ffi_string::vec_to_tptr::<User>(users);
        assert_eq!(len, 3);
        assert!(!tptr.is_null());

        // vec_to_tptr sorts by Ord (username), so order is alice, bob, charlie
        unsafe {
            let u0 = *tptr.offset(0);
            let u1 = *tptr.offset(1);
            let u2 = *tptr.offset(2);

            let n0 = user_get_username(u0);
            assert_eq!(ffi_string::cchar_ptr_to_string(n0), "alice");
            assert_eq!(user_get_role(u0), 2); // Admin

            let n1 = user_get_username(u1);
            assert_eq!(ffi_string::cchar_ptr_to_string(n1), "bob");
            assert_eq!(user_get_role(u1), 1); // Default

            let n2 = user_get_username(u2);
            assert_eq!(ffi_string::cchar_ptr_to_string(n2), "charlie");
            assert_eq!(user_get_role(u2), 0); // Guest
        }

        assert!(free_user_vec(tptr, len));
    }
}
