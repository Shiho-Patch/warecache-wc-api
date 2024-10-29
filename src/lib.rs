pub mod parts;
pub mod prjs;
pub mod boms;
pub mod invs;

use parts::ffi::*;
use boms::ffi::*;
use prjs::ffi::*;
//use invs::ffi::*;





/* C interfaces for parts */
// #[no_mangle]
// pub extern "C" fn new_price_vec() -> *mut Vec<parts::Price> {
//     let price_vec: Vec<parts::Price> = Vec::new();
//     let boxed = Box::new( price_vec );
//     return Box::into_raw(boxed);
// }

// #[no_mangle]
// pub extern "C" fn free_price_vec( ptr: *mut Vec<parts::Price>  ) -> bool {
//     if ptr.is_null(){
//         return false;
//     }
//     unsafe {
//         let _ = Box::from_raw(ptr);
//     }
//     return true;
// }





#[cfg(test)]
mod tests {

}
