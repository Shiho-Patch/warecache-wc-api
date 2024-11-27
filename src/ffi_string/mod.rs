use std::ffi::c_char;

#[no_mangle]
pub extern "C" fn free_string( ptr: *mut *mut c_char ) -> bool {
    if ptr.is_null(){
        return false;
    }
    unsafe {
        let _ = Box::from_raw(ptr);
    }
    return true;
}

#[no_mangle]
pub extern "C" fn free_string_vec( ptr: *mut *mut c_char, len: usize ) -> bool {
    if ptr.is_null(){
        return false;
    }
    unsafe {
        let data = Box::from_raw(ptr);
        let _ = Vec::from_raw_parts(*data, len, len);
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

}