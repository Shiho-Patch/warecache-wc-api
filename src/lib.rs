pub mod parts;
pub mod prjs;
pub mod boms;
pub mod invs;

use parts::ffi::*;
use boms::ffi::*;
use prjs::ffi::*;
//use invs::ffi::*;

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


#[cfg(test)]
mod tests {

}
