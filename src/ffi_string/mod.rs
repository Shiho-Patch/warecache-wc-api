use std::ffi::c_char;

#[no_mangle]
pub extern "C" fn free_string( ptr: *mut *mut c_char ) -> bool {
    if ptr.is_null(){
        return false;
    }
    unsafe {
        if !(*ptr).is_null(){
            let _ = std::ffi::CString::from_raw(*ptr);
        }
    }

    return true;
}

/// Free a Box-allocated string pointer (from string_to_cchar_ptr).
/// Unlike free_string, this also frees the outer Box allocation.
#[no_mangle]
pub extern "C" fn free_string_boxed( ptr: *mut *mut c_char ) -> bool {
    if ptr.is_null(){
        return false;
    }
    unsafe {
        let inner = Box::from_raw(ptr);
        if !(*inner).is_null(){
            let _ = std::ffi::CString::from_raw(*inner);
        }
    }

    return true;
}

#[no_mangle]
pub extern "C" fn free_string_vec( ptr: *mut *mut c_char, len: usize ) -> bool {
    if ptr.is_null(){
        return false;
    }
    unsafe {
        let vec = Vec::from_raw_parts(ptr, len, len);
        for s in vec {
            if !s.is_null() {
                let _ = std::ffi::CString::from_raw(s);
            }
        }
    }
    return true;
}

#[no_mangle]
pub extern "C" fn free_u64_vec( ptr: *mut u64, len: usize ) -> bool {
    if ptr.is_null(){
        return false;
    }
    unsafe {
        //let data = Box::from_raw(ptr);
        let _ = Vec::from_raw_parts(ptr, len, len);
    }
    return true;
}

/// Free a Vec of Box-allocated items produced by vec_to_dptr.
/// Each element was allocated with Box::into_raw, outer array with Vec::as_mut_ptr + mem::forget.
pub fn free_boxed_vec<T>( ptr: *mut *mut T, len: usize ) -> bool {
    if ptr.is_null() {
        return false;
    }
    unsafe {
        let vec = Vec::from_raw_parts(ptr, len, len);
        for item in vec {
            if !item.is_null() {
                let _ = Box::from_raw(item);
            }
        }
    }
    return true;
}

pub fn ptr_to_vec<T>( ptr: *mut *mut T, len: usize) -> Option<Vec<T>> {
    if ptr.is_null(){
        return None;
    }
    unsafe {
        let data = Box::from_raw(ptr);
        return Some(Vec::from_raw_parts(*data, len, len))
    }
}

pub fn dptr_to_vec<T>( ptr: *mut *mut *mut T, len: usize) -> Option<Vec<T>> {
    if ptr.is_null(){
        return None;
    }
    unsafe {
        let data = Box::from_raw(ptr);
        return Some(Vec::from_raw_parts(**data, len, len))
    }
}

pub fn tptr_to_vec<T>( ptr: *mut *mut *mut *mut T, len: usize) -> Option<Vec<T>> {
    if ptr.is_null(){
        return None;
    }
    unsafe {
        if (*ptr).is_null(){
            return None;
        }
        let data = Box::from_raw(*ptr);
        return Some(Vec::from_raw_parts(**data, len, len))
    }
}

pub fn string_to_cchar( string: String ) -> *mut c_char {
    let cstring = std::ffi::CString::new(string).unwrap();
    return cstring.into_raw();
}

pub fn string_to_cchar_ptr( string: String ) -> *mut *mut c_char {
    let cstring = std::ffi::CString::new(string).unwrap();
    return Box::into_raw(Box::new(cstring.into_raw()));
}


pub fn cchar_to_string( cchar: *mut c_char ) -> String {
    let tmp_string: String;
    unsafe {
        tmp_string = std::ffi::CString::from_raw(cchar).into_string().unwrap();
    }

    return tmp_string;
}

pub fn const_cchar_to_string( cchar: *const c_char ) -> String {
    let tmp_string;
    unsafe {
        tmp_string = std::ffi::CStr::from_ptr(cchar).to_str().unwrap();
    }

    return tmp_string.to_string();
}

pub fn cchar_ptr_to_string( cchar: *mut *mut c_char ) -> String {
    let tmp_string: String;
    unsafe {
        tmp_string = std::ffi::CString::from_raw(*cchar).into_string().unwrap();
    }

    return tmp_string;
}

pub fn string_vec_to_cchar_ptr( vector: Vec<String> ) -> (*mut *mut c_char, usize)  {
    let mut copy = vector.clone();
    copy.sort();
    let mut cstr_vec: Vec< *mut c_char > = copy.iter().map(|k| std::ffi::CString::new(k.clone()).unwrap().into_raw()).collect();

    cstr_vec.shrink_to_fit();
    let cstr_ptr = cstr_vec.as_mut_ptr();
    let len = cstr_vec.len();
    std::mem::forget(cstr_vec);
    return (cstr_ptr, len);
}

/// Convert rust Vec<u64> to pointer array
pub fn u64_vec_to_ptr( vector: Vec<u64> ) -> (*mut u64, usize) {
    let mut copy = vector.clone();
    copy.sort();

    copy.shrink_to_fit();
    let ptr = copy.as_mut_ptr();
    let len = copy.len();
    std::mem::forget(copy);
    return (ptr, len);
}

/// Convert vector to pointer array
pub fn vec_to_ptr<T>( vector: Vec<T> ) -> (*mut T, usize) where T: Clone + std::cmp::Ord {
    let mut copy = vector.clone();
    copy.sort();

    copy.shrink_to_fit();
    let ptr = copy.as_mut_ptr();
    let len = copy.len();
    std::mem::forget(copy);
    return (ptr, len);


    /* alternative option, if needed for writing directly instead of copying pointer */
    // part_ipns.shrink_to_fit();
    // let len = part_ipns.len();
    // unsafe {
    //     for (idx, ipn) in part_ipns.iter().enumerate() {
    //         ptr::write((*ipns).add(idx), *ipn);
    //     }
    // }

}

/// Convert vector to pointer array without sorting (preserves original order)
pub fn vec_to_ptr_unsorted<T>( vector: Vec<T> ) -> (*mut T, usize) where T: Clone {
    let mut copy = vector.clone();
    copy.shrink_to_fit();
    let ptr = copy.as_mut_ptr();
    let len = copy.len();
    std::mem::forget(copy);
    return (ptr, len);
}

/// Convert vector to double pointer array
pub fn vec_to_dptr<T>( vector: Vec<T> ) -> (*mut *mut T, usize) where T: Clone + std::cmp::Ord {
    let mut copy = vector.clone();
    copy.sort();

    let mut ptr_vec: Vec<*mut T> = copy.iter().map(|x| Box::into_raw(Box::new(x.clone()))).collect();


    ptr_vec.shrink_to_fit();
    let ptr = ptr_vec.as_mut_ptr();
    let len = ptr_vec.len();
    std::mem::forget(ptr_vec);
    return (ptr, len);


    /* alternative option, if needed for writing directly instead of copying pointer */
    // part_ipns.shrink_to_fit();
    // let len = part_ipns.len();
    // unsafe {
    //     for (idx, ipn) in part_ipns.iter().enumerate() {
    //         ptr::write((*ipns).add(idx), *ipn);
    //     }
    // }

}

/// Convert vector to triple pointer array
pub fn vec_to_tptr<T>( vector: Vec<T> ) -> (*mut *mut *mut T, usize) where T: Clone + std::cmp::Ord {
    let mut copy = vector.clone();
    copy.sort();

    let mut ptr_vec: Vec<*mut *mut T> = copy.iter().map(|x| Box::into_raw(Box::new(Box::into_raw(Box::new(x.clone()))))).collect();


    ptr_vec.shrink_to_fit();
    let ptr = ptr_vec.as_mut_ptr();
    let len = ptr_vec.len();
    std::mem::forget(ptr_vec);
    return (ptr, len);

}


pub fn from_dptr<T>(value: &*mut *mut T) -> Result<&mut T, &'static str> {
    if value.is_null() {
        return Err("First pointer is null");
    }
    let reference: &mut T;

    unsafe {
        if (*value).is_null() {
            return Err("Second pointer is null");
        }
        let ptr = Box::from_raw(*value);
        reference = &mut **ptr;
    }
    return Ok(reference);

}

// fn try_from(value: *mut *mut parts::Part) -> Result<Self, Self::Error> {
//     if value.is_null() {
//         return Err("First pointer is null");
//     }
//     let part_ref: &mut parts::Part;

//     unsafe {
//         if (*value).is_null() {
//             return Err("Second pointer is null");
//         }
//         let part_ptr = Box::from_raw(value);
//         part_ref = &mut **part_ptr;
//     }

//     return Ok(part_ref);
// }


#[cfg(test)]
mod tests {

    use super::*;
    #[test]
    fn test_string_to_cchar() {
        let test_string = String::from("aiug5h;2oiu45gq2k5ngql32k5nq25ugnq25oiugh;o2q5ug2Q@%Yq52");

        let dut_ptr = string_to_cchar_ptr( test_string.clone() );
        assert!( dut_ptr.is_null() == false );
        let dut;
        unsafe {
            dut = *Box::from_raw(dut_ptr);
        }
        assert_eq!( cchar_to_string(dut), test_string );

    }

    #[test]
    fn test_const_cchar_to_string() {
        let original = "hello_const";
        let cstring = std::ffi::CString::new(original).unwrap();
        let ptr: *const c_char = cstring.as_ptr();

        let result = const_cchar_to_string(ptr);
        assert_eq!(result, original);
    }

    #[test]
    fn test_string_vec_to_cchar_ptr() {
        let input = vec![
            "cherry".to_string(),
            "apple".to_string(),
            "banana".to_string(),
        ];
        let (ptr, len) = string_vec_to_cchar_ptr(input);

        assert_eq!(len, 3);
        assert!(!ptr.is_null());

        // The function sorts the output, so verify sorted order
        unsafe {
            let s0 = cchar_to_string(*ptr.add(0));
            let s1 = cchar_to_string(*ptr.add(1));
            let s2 = cchar_to_string(*ptr.add(2));
            assert_eq!(s0, "apple");
            assert_eq!(s1, "banana");
            assert_eq!(s2, "cherry");
        }
    }

    #[test]
    fn test_u64_vec_to_ptr() {
        let input = vec![30u64, 10, 20];
        let (ptr, len) = u64_vec_to_ptr(input);

        assert_eq!(len, 3);
        assert!(!ptr.is_null());

        // Sorted output
        unsafe {
            assert_eq!(*ptr.add(0), 10);
            assert_eq!(*ptr.add(1), 20);
            assert_eq!(*ptr.add(2), 30);
        }

        // Clean up
        unsafe { let _ = Vec::from_raw_parts(ptr, len, len); }
    }

    #[test]
    fn test_vec_to_ptr_generic() {
        let input: Vec<u64> = vec![5, 3, 1, 4, 2];
        let (ptr, len) = vec_to_ptr(input);

        assert_eq!(len, 5);
        // Sorted
        unsafe {
            assert_eq!(*ptr.add(0), 1);
            assert_eq!(*ptr.add(4), 5);
        }

        unsafe { let _ = Vec::from_raw_parts(ptr, len, len); }
    }

    #[test]
    fn test_string_to_cchar_single() {
        let original = String::from("test_value");
        let ptr = string_to_cchar(original.clone());
        assert!(!ptr.is_null());

        let roundtrip = cchar_to_string(ptr);
        assert_eq!(roundtrip, original);
    }

}