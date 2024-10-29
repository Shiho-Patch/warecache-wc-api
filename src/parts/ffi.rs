use std::ffi::c_char;
use crate::parts;


#[no_mangle]
pub extern "C" fn new_part( 
        //part: *mut *mut parts::Part,
        q: u64, 
        status: u64, 
        mpn: *mut c_char, 
        mfg: *mut c_char,
        ptype: *mut c_char,
    ) -> *mut *mut parts::Part {

    let part: *mut *mut parts::Part;
    let mfg_string: String;
    let mpn_string: String;
    let ptype_string: String;
    unsafe {
        mfg_string = std::ffi::CString::from_raw(mfg).into_string().unwrap();
        mpn_string = std::ffi::CString::from_raw(mpn).into_string().unwrap();
        ptype_string = std::ffi::CString::from_raw(ptype).into_string().unwrap();
    }

    let part_data = parts::Part::new(
        0,
        q,
        status.into(),
        ptype_string,
        mfg_string,
        mpn_string
    );

    //part = std::ptr::null_mut();
    part =  Box::into_raw(Box::new(Box::into_raw(Box::new(part_data))));
    return part; 
}

#[no_mangle]
pub extern "C" fn free_part( ptr: *mut *mut parts::Part  ) -> bool {
    if ptr.is_null(){
        return false;
    }
    unsafe {
        let _ = Box::from_raw(ptr);
    }
    return true;
}

/* Serialize the part */
#[no_mangle]
pub extern "C" fn part_to_json( ptr: *mut *mut parts::Part, mut string: *mut *mut c_char ) -> usize {
    unsafe {
        if ptr.is_null() || (*ptr).is_null() {
            return 0;
        }
    }
    let tmp_string;
    unsafe {
        let ptrcpy = (**ptr).clone();
        tmp_string = parts::Part::to_json(ptrcpy);
    }
    let cstring = std::ffi::CString::new(tmp_string).unwrap();

    
    let length = cstring.as_bytes_with_nul().len();

    if string.is_null() {
        return 0;
    }
    unsafe {
        *string = cstring.into_raw();
    }

    //let mut bytes:Vec<c_char> = tmp_string.into_bytes().into_iter().map(|c| c as i8).collect::<_>();

    /* Add null terminator */
    //bytes.push(0);

    /* Store string value */
    //string = Box::into_raw(Box::new(bytes.as_mut_ptr()));



    return length;
}



#[cfg(test)]
mod tests {

    use super::*;

    #[test]
    fn ffi_new_part() {
        let mpn_cstr=std::ffi::CString::new("ADA4530-1").unwrap().into_raw();
        let mfg_cstr = std::ffi::CString::new("Analog Devices").unwrap().into_raw();
        let ptype_cstr = std::ffi::CString::new("opamp").unwrap().into_raw();
        let result = new_part( 100, 1, mpn_cstr, mfg_cstr, ptype_cstr);
        assert_ne!( result.is_null(), true );

        let p: parts::Part;
        unsafe {
            let ptr = Box::from_raw(result);
            p = *Box::from_raw(*ptr);
        }

        assert_eq!(p.q, 100);
        assert_eq!(p.mfg, "Analog Devices");
        assert_eq!(p.mpn, "ADA4530-1");
        assert_eq!(p.ptype, "opamp");
        assert_eq!(p.dist.len(), 0);
        assert_eq!(p.info.len(), 0);
        assert_eq!(p.inv.len(), 0);
    }


    #[test]
    fn ffi_part_to_json(){
        let ipn = 100;
        let q = 321;
        let status = parts::PartStatus::Prod;
        let ptype = String::from("opamp");
        let mfg = String::from("Texas Instruments");
        let mpn = String::from("OP07");


        let part = parts::Part::new(ipn, q, status, ptype, mfg, mpn);

        let expected = part.clone().to_json();

        let tested: *mut *mut c_char = Box::into_raw(Box::new(std::ffi::CString::new("").unwrap().into_raw()));
        let part_ptr = Box::into_raw(Box::new(Box::into_raw(Box::new(part))));
        let nbytes = part_to_json( part_ptr, tested );

        assert!( nbytes > 0 );

        let result_string: String;
        unsafe{
            result_string = std::ffi::CStr::from_ptr(*tested).to_str().unwrap().to_string();
        }

        assert_eq!(expected, result_string);
    }
}