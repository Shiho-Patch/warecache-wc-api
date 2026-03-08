#![allow(unused_assignments)]
#![allow(unused_variables)]
#![allow(forgetting_copy_types)]


use std::{ffi::c_char, ptr};

use crate::api::config;
use crate::parts;
use crate::parts::history;
use crate::boms;
use crate::prjs;
use crate::sensors;
use crate::containers;
use crate::production;
// use crate::invs;
use crate::data;
use crate::api;
use crate::ffi_string;

use super::FuzzySearch;
use super::{NestedCache, RemoteConnection, RemoteInner};

#[no_mangle]
pub extern "C" fn new_cache( config: *const api::config::ConfigFfi, maxprjs: usize, maxboms: usize, maxptypes: usize ) -> *mut *mut data::DataCache {
    let unwrapped_config = match api::config::convert_config(config) {
        Some(c) => c,
        None => return ptr::null_mut()
    };
    let retval = Box::into_raw(Box::new(Box::into_raw(Box::new(data::DataCache::new(&unwrapped_config, maxprjs, maxboms, maxptypes)))));
    return retval ;

}

#[no_mangle]
pub extern "C" fn init_cache( ptr: *mut *mut data::DataCache ) -> bool {
    if ptr.is_null(){
        return false;
    }

    let cache_ref: &mut data::DataCache;
    unsafe{
        cache_ref = &mut **ptr;
    }

    return cache_ref.init();
}

/// Get the current init phase as a u8 (matches InitPhase enum).
#[no_mangle]
pub extern "C" fn cache_get_progress_phase( ptr: *mut *mut data::DataCache ) -> u8 {
    if ptr.is_null() { return 0; }
    let cache_ref: &data::DataCache = unsafe { &**ptr };
    cache_ref.progress.phase.load(std::sync::atomic::Ordering::SeqCst)
}

/// Get the current item index within the active phase.
#[no_mangle]
pub extern "C" fn cache_get_progress_current( ptr: *mut *mut data::DataCache ) -> u32 {
    if ptr.is_null() { return 0; }
    let cache_ref: &data::DataCache = unsafe { &**ptr };
    cache_ref.progress.phase_current.load(std::sync::atomic::Ordering::SeqCst)
}

/// Get the total item count for the active phase.
#[no_mangle]
pub extern "C" fn cache_get_progress_phase_total( ptr: *mut *mut data::DataCache ) -> u32 {
    if ptr.is_null() { return 0; }
    let cache_ref: &data::DataCache = unsafe { &**ptr };
    cache_ref.progress.phase_total.load(std::sync::atomic::Ordering::SeqCst)
}

/// Get the total item count across all phases.
#[no_mangle]
pub extern "C" fn cache_get_progress_total( ptr: *mut *mut data::DataCache ) -> u32 {
    if ptr.is_null() { return 0; }
    let cache_ref: &data::DataCache = unsafe { &**ptr };
    cache_ref.progress.total_items.load(std::sync::atomic::Ordering::SeqCst)
}

/// Get the number of items completed across all phases.
#[no_mangle]
pub extern "C" fn cache_get_progress_completed( ptr: *mut *mut data::DataCache ) -> u32 {
    if ptr.is_null() { return 0; }
    let cache_ref: &data::DataCache = unsafe { &**ptr };
    cache_ref.progress.completed_items.load(std::sync::atomic::Ordering::SeqCst)
}

#[no_mangle]
pub extern "C" fn cache_login( ptr: *mut *mut data::DataCache, user: *const c_char, pass: *const c_char ) -> bool {
    if ptr.is_null() || user.is_null() || pass.is_null() {
        return false;
    }

    let cache_ref: &mut data::DataCache;
    unsafe{
        cache_ref = &mut **ptr;
    }

    let user_str = ffi_string::const_cchar_to_string(user);
    let pass_str = ffi_string::const_cchar_to_string(pass);

    return cache_ref.login(&user_str, &pass_str);
}

#[no_mangle]
pub extern "C" fn cache_login_token( ptr: *mut *mut data::DataCache, token: *const c_char ) -> bool {
    if ptr.is_null() || token.is_null() {
        return false;
    }

    let cache_ref: &mut data::DataCache;
    unsafe{
        cache_ref = &mut **ptr;
    }

    let token_str = ffi_string::const_cchar_to_string(token);

    return cache_ref.login_token(&token_str);
}

#[no_mangle]
pub extern "C" fn cache_is_token_expired( ptr: *mut *mut data::DataCache ) -> bool {
    if ptr.is_null() {
        return true;
    }

    let cache_ref: &data::DataCache;
    unsafe{
        cache_ref = & **ptr;
    }

    return cache_ref.is_token_expired();
}

#[no_mangle]
pub extern "C" fn cache_get_token_remaining_seconds( ptr: *mut *mut data::DataCache ) -> i64 {
    if ptr.is_null() {
        return -1;
    }

    let cache_ref: &data::DataCache;
    unsafe{
        cache_ref = & **ptr;
    }

    return cache_ref.get_token_remaining_seconds();
}

#[no_mangle]
pub extern "C" fn cache_check_login( ptr: *mut *mut data::DataCache ) -> bool {
    if ptr.is_null() {
        return false;
    }

    let cache_ref: &data::DataCache;
    unsafe{
        cache_ref = & **ptr;
    }

    return cache_ref.check_login();
}

#[no_mangle]
pub extern "C" fn cache_invalidate_login( ptr: *mut *mut data::DataCache ) {
    if ptr.is_null() {
        return;
    }

    let cache_ref: &data::DataCache;
    unsafe{
        cache_ref = & **ptr;
    }

    cache_ref.invalidate_login();
}

#[no_mangle]
pub extern "C" fn cache_create_api_token(
    ptr: *mut *mut data::DataCache,
    request: *mut *mut api::api_token::CreateApiTokenRequest,
) -> *mut *mut api::api_token::CreateApiTokenResponse {
    if ptr.is_null() || request.is_null() {
        return ptr::null_mut();
    }

    let cache_ref: &data::DataCache;
    unsafe {
        cache_ref = & **ptr;
    }

    if !cache_ref.check_login() {
        return ptr::null_mut();
    }

    let client = cache_ref.client();
    let config = cache_ref.read().unwrap().config.clone();
    let token = match cache_ref.read().unwrap().token.clone() {
        Some(t) => t,
        None => return ptr::null_mut()
    };

    let req_ref: &api::api_token::CreateApiTokenRequest;
    unsafe {
        req_ref = & **request;
    }

    match api::api_token::create(client, &config, &token, req_ref) {
        Ok(resp) => Box::into_raw(Box::new(Box::into_raw(Box::new(resp)))),
        Err(_) => ptr::null_mut()
    }
}

#[no_mangle]
pub extern "C" fn cache_list_api_tokens(
    ptr: *mut *mut data::DataCache,
    tokens_out: *mut *mut *mut *mut api::api_token::ApiTokenInfo,
) -> usize {
    if ptr.is_null() || tokens_out.is_null() {
        return 0;
    }

    let cache_ref: &data::DataCache;
    unsafe {
        cache_ref = & **ptr;
    }

    if !cache_ref.check_login() {
        return 0;
    }

    let client = cache_ref.client();
    let config = cache_ref.read().unwrap().config.clone();
    let token = match cache_ref.read().unwrap().token.clone() {
        Some(t) => t,
        None => return 0
    };

    match api::api_token::list(client, &config, &token) {
        Ok(tokens) => {
            let retval = ffi_string::vec_to_tptr::<api::api_token::ApiTokenInfo>(tokens);
            unsafe {
                *tokens_out = retval.0;
            }
            retval.1
        },
        Err(_) => 0
    }
}

#[no_mangle]
pub extern "C" fn cache_revoke_api_token(
    ptr: *mut *mut data::DataCache,
    label: *const c_char,
) -> bool {
    if ptr.is_null() || label.is_null() {
        return false;
    }

    let cache_ref: &data::DataCache;
    unsafe {
        cache_ref = & **ptr;
    }

    if !cache_ref.check_login() {
        return false;
    }

    let client = cache_ref.client();
    let config = cache_ref.read().unwrap().config.clone();
    let token = match cache_ref.read().unwrap().token.clone() {
        Some(t) => t,
        None => return false
    };

    let label_str = ffi_string::const_cchar_to_string(label);

    match api::api_token::revoke(client, &config, &token, &label_str) {
        Ok(_) => true,
        Err(_) => false
    }
}

#[no_mangle]
pub extern "C" fn cache_get_last_updated( ptr: *mut *mut data::DataCache ) -> i64 {
    if ptr.is_null() {
        return 0;
    }

    let cache_ref: &data::DataCache;
    unsafe{
        cache_ref = & **ptr;
    }

    return cache_ref.get_last_updated();
}

#[no_mangle]
pub extern "C" fn cache_get_status( ptr: *mut *mut data::DataCache) -> bool{
    if ptr.is_null(){
        return false;
    }
    let cache_ref: &mut data::DataCache;
    unsafe{
        cache_ref = &mut **ptr;
    }

    return cache_ref.get_status();
}

#[no_mangle]
pub extern "C" fn cache_update_cfg( ptr: *mut *mut data::DataCache, cfg: *mut config::ConfigFfi) -> bool{
    if ptr.is_null() || cfg.is_null() {
        return false;
    }
    let cache_ref: &mut data::DataCache;
    unsafe{
        cache_ref = &mut **ptr;
    }

    let config = match api::config::convert_config(cfg) {
        Some(c) => c,
        None => return false
    };

    let mut write_lock = cache_ref.write().unwrap();

    let _ = write_lock.config;

    write_lock.config.base_url = config.base_url.clone();
    write_lock.config.https = config.https;
    write_lock.config.port = config.port;
    write_lock.config.version = config.version.clone();
    return true;
}

#[no_mangle]
pub extern "C" fn cache_clear( ptr: *mut *mut data::DataCache) -> bool{
    if ptr.is_null(){
        return false;
    }
    let cache_ref: &mut data::DataCache;
    unsafe{
        cache_ref = &mut **ptr;
    }

    cache_ref.clear();

    return true;
}

#[no_mangle]
pub extern "C" fn cache_mark_clear( ptr: *mut *mut data::DataCache) -> bool{
    if ptr.is_null(){
        return false;
    }
    let cache_ref: &mut data::DataCache;
    unsafe{
        cache_ref = &mut **ptr;
    }

    cache_ref.mark_clear();

    return true;
}



#[no_mangle]
pub extern "C" fn free_cache( ptr: *mut *mut data::DataCache) -> bool{
    ffi_string::free_dptr(ptr)
}

#[no_mangle]
pub extern "C" fn cache_get_config( ptr: *mut *mut data::DataCache) -> *mut config::ConfigFfi {
    if ptr.is_null(){
        return ptr::null_mut();
    }

    let cache_ref: &mut data::DataCache;
    unsafe{
        cache_ref = &mut **ptr;
    }

    let read_lock = cache_ref.read().unwrap();

    let config: config::ConfigFfi = read_lock.config.clone().into();
    let config_ptr = Box::into_raw(Box::new(config));
    return config_ptr;
}

#[no_mangle]
pub extern "C" fn free_config( ptr: *mut config::ConfigFfi ) -> bool {
    if ptr.is_null() {
        return false;
    }
    unsafe {
        let config = Box::from_raw(ptr);
        if !config.base_url.is_null() {
            let _ = std::ffi::CString::from_raw(config.base_url);
        }
        if !config.version.is_null() {
            let _ = std::ffi::CString::from_raw(config.version);
        }
    }
    return true;
}

fn get_cache_metadata( ptr: *mut *mut data::DataCache ) -> Option<data::MetaData> {
    if ptr.is_null() {
        return None;
    }

    let cache_ref: & data::DataCache;
    unsafe{
        cache_ref = & **ptr;
    }
    // let cloned_cache = cache_ref.c;

    return Some(data::MetaData::from(cache_ref));

}

#[no_mangle]
pub extern "C" fn cache_get_part_type_names( ptr: *mut *mut data::DataCache, ptypes: *mut *mut *mut c_char ) -> usize {
    if ptr.is_null() || ptypes.is_null(){
        return 0;
    }

    let metadata = get_cache_metadata( ptr ).unwrap();
    let part_types = metadata.part_types.iter().map(|p| p.clone() ).collect();

    let retval = ffi_string::string_vec_to_cchar_ptr(part_types);

    unsafe {
        *ptypes = retval.0;
    }

    return retval.1;
}

#[no_mangle]
pub extern "C" fn cache_get_part_ipns( ptr: *mut *mut data::DataCache, ptype: *const c_char, ipns: *mut *mut u64 ) -> usize {
    if ptr.is_null() || ptype.is_null() || ipns.is_null(){
        return 0;
    }

    let metadata = get_cache_metadata( ptr ).unwrap();

    let ptype_str = ffi_string::const_cchar_to_string(ptype);
    let part_ipns: Vec<u64> = match  metadata.parts.get(&ptype_str) {
        Some(v) => v.iter().map(|x| *x as u64).collect(),
        None => return 0
    };

    let retval = ffi_string::vec_to_ptr::<u64>(part_ipns);

    unsafe{
        *ipns = retval.0;
    }

    return retval.1;
}

#[no_mangle]
pub extern "C" fn cache_ptype_get_all_parts( ptr: *mut *mut data::DataCache, ptype: *const c_char, parts: *mut *mut *mut *mut parts::Part ) -> usize {
    if ptr.is_null() || ptype.is_null() || parts.is_null() {
        return 0;
    }

    let cache_ref: &mut data::DataCache;
    unsafe{
        cache_ref = &mut **ptr;
    }

    let ptype_str = ffi_string::const_cchar_to_string(ptype);
    
    let read_lock = cache_ref.read().unwrap();
    let part_type = match read_lock.part_type.get_value(&ptype_str) {
        Some(v) => v,
        None => return 0
    };

    let part_vec = part_type.values().iter().map(|x| x.clone()).collect();

    let retval = ffi_string::vec_to_tptr::<parts::Part>(part_vec);
    unsafe {
        *parts = retval.0;
    }
    return retval.1;
}

#[no_mangle]
pub extern "C" fn cache_get_part_mpns( ptr: *mut *mut data::DataCache, ptype: *const c_char, mpns: *mut *mut *mut c_char ) -> usize {
    if ptr.is_null() || ptype.is_null() || mpns.is_null(){
        return 0;
    }
    let cache_ref: &mut data::DataCache;
    unsafe{
        cache_ref = &mut **ptr;
    }

    let metadata = get_cache_metadata( ptr ).unwrap();

    let ptype_str = ffi_string::const_cchar_to_string(ptype);
    let part_ipns = match  metadata.parts.get(&ptype_str) {
        Some(v) => v.clone(),
        None => return 0
    };
    let read_lock = cache_ref.read().unwrap();
    let part_mpns = part_ipns.iter()
        .map( |ipn|  {
        read_lock.part_type.get_value_inner(&ptype_str, &ipn).unwrap().mpn.clone()
    }).collect();

    let retval = ffi_string::string_vec_to_cchar_ptr(part_mpns);

    unsafe{
        *mpns = retval.0;
    }

    return retval.1;
}


#[no_mangle]
pub extern "C" fn cache_get_bom_ipns( ptr: *mut *mut data::DataCache, ipns: *mut *mut u64 ) -> usize {
    if ptr.is_null() || ipns.is_null(){
        return 0;
    }

    let metadata = get_cache_metadata( ptr ).unwrap();
    let bom_ipns: Vec<u64> = metadata.boms.iter().map(|x| *x as u64).collect();
    let retval = ffi_string::vec_to_ptr::<u64>(bom_ipns);
    unsafe{
        *ipns = retval.0;
    }

    return retval.1;
}

#[no_mangle]
pub extern "C" fn cache_get_prj_ipns( ptr: *mut *mut data::DataCache, ipns: *mut *mut u64 ) -> usize {
    if ptr.is_null() || ipns.is_null(){
        return 0;
    }

    let metadata = get_cache_metadata( ptr ).unwrap();
    let prj_ipns: Vec<u64> = metadata.prjs.iter().map(|x| *x as u64).collect();

    let retval = ffi_string::vec_to_ptr::<u64>(prj_ipns);
    unsafe{
        *ipns = retval.0;
    }

    return retval.1;
}

#[no_mangle]
pub extern "C" fn cache_get_all_prj_names( ptr: *mut *mut data::DataCache, names: *mut *mut *mut c_char ) -> usize {
    if ptr.is_null() || names.is_null() {
        return 0;
    }

    let cache_ref: &mut data::DataCache;
    unsafe{
        cache_ref = &mut **ptr;
    }

    let prj_names = cache_ref.read().unwrap().prj.values().iter().map(|x| x.name.clone()).collect();
    let retval = ffi_string::string_vec_to_cchar_ptr(prj_names);

    unsafe{
        *names = retval.0;
    }

    return retval.1;
}

#[no_mangle]
pub extern "C" fn cache_get_inv_names( ptr: *mut *mut data::DataCache, names: *mut *mut *mut c_char ) -> usize {
    if ptr.is_null() || names.is_null(){
        return 0;
    }

    let metadata = get_cache_metadata( ptr ).unwrap();
    let inv_names = metadata.part_types.iter().map(|p| p.clone() ).collect();
    let retval = ffi_string::string_vec_to_cchar_ptr(inv_names);
    unsafe {
        *names = retval.0;
    }

    return retval.1;
}


#[no_mangle]
pub extern "C" fn cache_add_part_type( ptr: *mut *mut data::DataCache, name: *const c_char, maxparts: usize, info_keys: *const *const c_char, num_info_keys: usize ) -> bool {
    if ptr.is_null() || name.is_null() {
        return false;
    }

    let cache_ref: &mut data::DataCache;
    unsafe{
        cache_ref = &mut **ptr;
    }

    let name_str = ffi_string::const_cchar_to_string(name);

    /* Convert C string array to Vec<String> */
    let keys: Vec<String> = if info_keys.is_null() || num_info_keys == 0 {
        Vec::new()
    } else {
        (0..num_info_keys).map(|i| {
            unsafe { ffi_string::const_cchar_to_string(*info_keys.add(i)) }
        }).collect()
    };

    /* Writethrough: if logged in, push to server first */
    if cache_ref.check_login() {
        let client = cache_ref.client();
        let config = cache_ref.read().unwrap().config.clone();
        let token = match cache_ref.read().unwrap().token.clone() {
            Some(t) => t,
            None => return false
        };

        let new_pt = api::part_type::NewPartType {
            name: name_str.clone(),
            info_keys: keys,
        };

        match api::part_type::new(client, &config, &token, &new_pt) {
            Ok(pt) => {
                cache_ref.write().unwrap().part_type.new_ptype_with_meta(pt, Some(maxparts));
            },
            Err(e) => {
                eprintln!("[wc-api] cache_add_part_type: server push failed: {}", e);
                return false;
            }
        }
    } else {
        /* Local-only: create with id=-1 */
        cache_ref.write().unwrap().part_type.new_ptype(&name_str, keys, Some(maxparts));
    }

    return true;
}

#[no_mangle]
pub extern "C" fn cache_rm_part_type( ptr: *mut *mut data::DataCache, name: *const c_char ) -> bool {
    if ptr.is_null() {
        return false;
    }

    let cache_ref: &mut data::DataCache;
    unsafe{
        cache_ref = &mut **ptr;
    }

    let name_str = ffi_string::const_cchar_to_string(name);

    if cache_ref.check_login() {
        let client = cache_ref.client();
        let config = cache_ref.get_config();
        let token = match cache_ref.get_token() {
            Some(t) => t,
            None => {
                cache_ref.write().unwrap().part_type.rm(&name_str);
                return true;
            }
        };
        return cache_ref.write().unwrap().part_type.rm_remote(client, &config, &token, &name_str);
    }

    cache_ref.write().unwrap().part_type.rm(&name_str);
    return true;
}

#[no_mangle]
pub extern "C" fn cache_part_type_len( ptr: *mut *mut data::DataCache ) -> usize {
    if ptr.is_null() {
        return 0;
    }

    let cache_ref: &mut data::DataCache;
    unsafe{
        cache_ref = &mut **ptr;
    }

    return cache_ref.read().unwrap().part_type.len();
}

#[no_mangle]
pub extern "C" fn cache_part_type_parts_len( ptr: *mut *mut data::DataCache, name: *const c_char ) -> usize {
    if ptr.is_null() || name.is_null() {
        return 0;
    }

    let cache_ref: &mut data::DataCache;
    unsafe{
        cache_ref = &mut **ptr;
    }

    let name_str = ffi_string::const_cchar_to_string(name).clone();
    return cache_ref.read().unwrap().part_type.len_inner(&name_str);

}

/// Get info keys for a part type from the local cache by name.
/// Out-param pattern: writes string array to `keys`, returns count.
#[no_mangle]
pub extern "C" fn cache_get_part_type_info_keys( ptr: *mut *mut data::DataCache, ptype_name: *const c_char, keys: *mut *mut *mut c_char ) -> usize {
    if ptr.is_null() || ptype_name.is_null() || keys.is_null() {
        return 0;
    }

    let cache_ref: &mut data::DataCache;
    unsafe {
        if (*ptr).is_null() {
            return 0;
        }
        cache_ref = &mut **ptr;
    }

    let name_str = ffi_string::const_cchar_to_string(ptype_name);

    match cache_ref.read().unwrap().part_type.get_info_keys(&name_str) {
        Some(info_keys) => {
            let retval = ffi_string::string_vec_to_cchar_ptr(info_keys.to_vec());
            unsafe {
                *keys = retval.0;
            }
            retval.1
        },
        None => 0
    }
}

/// Get the server-assigned ID for a part type by name from the local cache.
/// Returns -1 if the part type is not found or was created locally (unsynced).
#[no_mangle]
pub extern "C" fn cache_get_part_type_id( ptr: *mut *mut data::DataCache, name: *const c_char ) -> i32 {
    if ptr.is_null() || name.is_null() {
        return -1;
    }

    let cache_ref: &mut data::DataCache;
    unsafe {
        if (*ptr).is_null() {
            return -1;
        }
        cache_ref = &mut **ptr;
    }

    let name_str = ffi_string::const_cchar_to_string(name);
    cache_ref.read().unwrap().part_type.get_part_type_id(&name_str).unwrap_or(-1)
}

/// Get the parent_id for a part type by name from the local cache.
/// Returns -1 if the part type is not found or has no parent.
#[no_mangle]
pub extern "C" fn cache_get_part_type_parent_id( ptr: *mut *mut data::DataCache, name: *const c_char ) -> i32 {
    if ptr.is_null() || name.is_null() {
        return -1;
    }

    let cache_ref: &mut data::DataCache;
    unsafe {
        if (*ptr).is_null() {
            return -1;
        }
        cache_ref = &mut **ptr;
    }

    let name_str = ffi_string::const_cchar_to_string(name);
    cache_ref.read().unwrap().part_type.get_parent_id(&name_str).unwrap_or(-1)
}

#[no_mangle]
pub extern "C" fn cache_add_part( ptr: *mut *mut data::DataCache, ptype: *const c_char, part: *mut *mut parts::Part ) -> u64 {
    if ptr.is_null() {
        return 0;
    }

    if part.is_null() {
        return 0;
    }

    let cache_ref: &mut data::DataCache;
    unsafe{
        if (*ptr).is_null(){
            return 0;
        }
        cache_ref = &mut **ptr;
    }
    let ptype_str = ffi_string::const_cchar_to_string(ptype);

    let part_ref: &mut parts::Part;
    unsafe{
        if (*part).is_null(){
            return 0;
        }
        part_ref = &mut **part;
    }
    let client = cache_ref.client();
    let config = cache_ref.read().unwrap().config.clone();
    let token = match cache_ref.read().unwrap().token.clone() {
        Some(t) => t,
        None => return 0
    };
    match cache_ref.write().unwrap().part_type.add_remote_inner(client, &config, &token, &ptype_str, &part_ref.ipn, &part_ref.clone()) {
        Some(v) => v as u64,
        None => 0
    }
}

#[no_mangle]
pub extern "C" fn cache_rm_part( ptr: *mut *mut data::DataCache, ptype: *const c_char, ipn: u64 ) -> bool {
    if ptr.is_null() {
        return false;
    }

    let cache_ref: &mut data::DataCache;
    unsafe{
        cache_ref = &mut **ptr;
    }

    let ptype_str = ffi_string::const_cchar_to_string(ptype);
    let client = cache_ref.client();
    let config = cache_ref.read().unwrap().config.clone();
    let token = match cache_ref.read().unwrap().token.clone() {
        Some(t) => t,
        None => return false
    };

    let ipn_i64 = ipn as i64;
    cache_ref.write().unwrap().part_type.rm_remote_inner(client, &config, &token, &ptype_str, &ipn_i64);


    return true;
}

#[no_mangle]
pub extern "C" fn cache_get_part( ptr: *mut *mut data::DataCache, ptype: *const c_char, ipn: u64 ) -> *mut *mut parts::Part {

    if ptr.is_null() || ptype.is_null() {
        return ptr::null_mut();
    }

    let cache_ref: &mut data::DataCache;
    unsafe{
        cache_ref = &mut **ptr;
    }

    // let cache_ref = match ffi_string::from_dptr(&ptr) {
    //     Ok(v) => v,
    //     Err(_) => return ptr::null_mut()
    // };

    let ptype_str = ffi_string::const_cchar_to_string(ptype);
    let ipn_i64 = ipn as i64;
    let client = cache_ref.client();
    let config = cache_ref.read().unwrap().config.clone();
    let token = match cache_ref.read().unwrap().token.clone() {
        Some(t) => t,
        None => return ptr::null_mut()
    };

    /* Check if it exists in the local cache */
    if !cache_ref.read().unwrap().part_type.exists_inner(&ptype_str, &ipn_i64) {
        /* Try to get from remote */
        if !cache_ref.write().unwrap().part_type.get_remote_inner(client, &config, &token, &ptype_str, &ipn_i64) {
            /* Couldn't get the part from the remote, it doesn't exist */
            return ptr::null_mut()
        }
    }

    /* Whether or not the cache was updated properly from the remote, try and get the new part */
    match cache_ref.read().unwrap().part_type.get_value_inner(&ptype_str, &ipn_i64) {
        Some(v) => return Box::into_raw(Box::new(Box::into_raw(Box::new(v.clone())))),
        /* Something weird happened, just return a null pointer */
        None => return ptr::null_mut()
    }

}

#[no_mangle]
pub extern "C" fn cache_edit_part( ptr: *mut *mut data::DataCache, ptype: *const c_char, part: *mut *mut parts::Part ) -> u64 {
    if ptr.is_null() {
        return 0;
    }

    if part.is_null() {
        return 0;
    }

    let cache_ref: &mut data::DataCache;
    unsafe{
        if (*ptr).is_null(){
            return 0;
        }
        cache_ref = &mut **ptr;
    }
    let ptype_str = ffi_string::const_cchar_to_string(ptype);

    let part_ref: &mut parts::Part;
    unsafe{
        if (*part).is_null(){
            return 0;
        }
        part_ref = &mut **part;
    }
    let client = cache_ref.client();
    let config = cache_ref.read().unwrap().config.clone();
    let token = match cache_ref.read().unwrap().token.clone() {
        Some(t) => t,
        None => return 0
    };

    let mut write_lock = cache_ref.write().unwrap();
    if !(write_lock.part_type.edit_inner(&ptype_str, &part_ref.ipn, &part_ref.clone()) ){
        return 0;
    }

    if write_lock.part_type.edit_remote_inner(client, &config, &token, &ptype_str, &part_ref.ipn) {
        return part_ref.ipn as u64;
    }
    else {
        return 0;
    }
}


#[no_mangle]
pub extern "C" fn cache_get_part_from_mpn( ptr: *mut *mut data::DataCache, ptype: *const c_char, mpn: *const c_char ) -> *mut *mut parts::Part {

    if ptr.is_null() || ptype.is_null() {
        return ptr::null_mut();
    }

    let cache_ref: &mut data::DataCache;
    unsafe{
        cache_ref = &mut **ptr;
    }

    let ptype_str = ffi_string::const_cchar_to_string(ptype);
    let mpn_str = ffi_string::const_cchar_to_string(mpn);


    /* Search for parts  */
    match cache_ref.read().unwrap().part_type.find_ipn_from_mpn(&ptype_str, &mpn_str) {
        Some(ipn) => cache_get_part(ptr, ptype, ipn as u64),
        None => ptr::null_mut()
    }
}


#[no_mangle]
pub extern "C" fn cache_add_bom( ptr: *mut *mut data::DataCache, bom: *mut *mut boms::Bom ) -> u64 {
    if ptr.is_null() {
        return 0;
    }

    if bom.is_null() {
        return 0;
    }

    let cache_ref: &mut data::DataCache;
    unsafe{
        cache_ref = &mut **ptr;
    }

    let bom_ref: &mut boms::Bom;
    unsafe{
        bom_ref = &mut **bom;
    }

    let client = cache_ref.client();
    let config = cache_ref.read().unwrap().config.clone();
    let token = match cache_ref.read().unwrap().token.clone() {
        Some(t) => t,
        None => return 0
    };

    match cache_ref.write().unwrap().bom.add_remote(client, &config, &token, &bom_ref.ipn, &bom_ref.clone()){
        Some(v) => v as u64,
        None => 0
    }

}

#[no_mangle]
pub extern "C" fn cache_rm_bom( ptr: *mut *mut data::DataCache, ipn: u64 ) -> bool {
    if ptr.is_null() {
        return false;
    }

    let cache_ref: &mut data::DataCache;
    unsafe{
        cache_ref = &mut **ptr;
    }
    let client = cache_ref.client();
    let config = cache_ref.read().unwrap().config.clone();
    let token = match cache_ref.read().unwrap().token.clone() {
        Some(t) => t,
        None => return false
    };

    let ipn_i64 = ipn as i64;
    cache_ref.write().unwrap().bom.rm_remote(client, &config, &token, &ipn_i64)
}

#[no_mangle]
pub extern "C" fn cache_get_bom( ptr: *mut *mut data::DataCache, ipn: u64 ) -> *mut *mut boms::Bom {

    if ptr.is_null() {
        return ptr::null_mut();
    }

    let cache_ref: &mut data::DataCache;
    unsafe{
        cache_ref = &mut **ptr;
    }

    let client = cache_ref.client();
    let config = cache_ref.read().unwrap().config.clone();
    let token = match cache_ref.read().unwrap().token.clone() {
        Some(t) => t,
        None => return ptr::null_mut()
    };

    let ipn_i64 = ipn as i64;
    /* Check if the BOM exists in the local cache; try to get from the remote if not found */
    if !cache_ref.read().unwrap().bom.exists(&ipn_i64) {
        /* Not found locally, get from remote */
        if !cache_ref.write().unwrap().bom.get_remote(client, &config, &token, &ipn_i64) {
            /* Was not found on remote, doesn't exist */
            return ptr::null_mut()
        }
    }

    /* At this point, either the bom is already present in the cache or was updated from the remote */
    let bom = match cache_ref.read().unwrap().bom.get_value(&ipn_i64) {
        Some(v) => v.clone(),
        /* Something weird happened, should have returned something at this point so just give a null pointer */
        None => return ptr::null_mut()
    };

    return Box::into_raw(Box::new(Box::into_raw(Box::new(bom))));
}

#[no_mangle]
pub extern "C" fn cache_bom_len( ptr: *mut *mut data::DataCache ) -> usize {
    if ptr.is_null() {
        return 0;
    }

    let cache_ref: &mut data::DataCache;
    unsafe{
        cache_ref = &mut **ptr;
    }

    return cache_ref.read().unwrap().bom.len();
}

#[no_mangle]
pub extern "C" fn cache_add_prj( ptr: *mut *mut data::DataCache, prj: *mut *mut prjs::Prj ) -> bool {
    if ptr.is_null() {
        return false;
    }

    if prj.is_null() {
        return false;
    }

    let cache_ref: &mut data::DataCache;
    unsafe{
        cache_ref = &mut **ptr;
    }

    let prj_ref: &mut prjs::Prj;
    unsafe{
        prj_ref = &mut **prj;
    }
    let client = cache_ref.client();
    let config = cache_ref.read().unwrap().config.clone();
    let token = match cache_ref.read().unwrap().token.clone() {
        Some(t) => t,
        None => return false
    };

    match cache_ref.write().unwrap().prj.add_remote(client, &config, &token, &prj_ref.ipn, &prj_ref.clone()) {
        Some(new_ipn) => {
            prj_ref.ipn = new_ipn;
            true
        }
        None => false
    }
}

#[no_mangle]
pub extern "C" fn cache_edit_prj( ptr: *mut *mut data::DataCache, prj: *mut *mut prjs::Prj ) -> bool {
    if ptr.is_null() {
        return false;
    }

    if prj.is_null() {
        return false;
    }

    let cache_ref: &mut data::DataCache;
    unsafe{
        cache_ref = &mut **ptr;
    }

    let prj_ref: &mut prjs::Prj;
    unsafe{
        prj_ref = &mut **prj;
    }

    let client = cache_ref.client();
    let config = cache_ref.read().unwrap().config.clone();
    let token = match cache_ref.read().unwrap().token.clone() {
        Some(t) => t,
        None => return false
    };


    if !cache_ref.write().unwrap().prj.edit(&prj_ref.ipn, &prj_ref) {
        return false;
    }

    return cache_ref.write().unwrap().prj.edit_remote(client, &config, &token, &prj_ref.ipn);

}

#[no_mangle]
pub extern "C" fn cache_prj_add_version( ptr: *mut *mut data::DataCache, prj: *mut *mut prjs::Prj, version: *const c_char ) -> bool {
    if ptr.is_null() {
        return false;
    }

    if prj.is_null() {
        return false;
    }

    let cache_ref: &mut data::DataCache;
    unsafe{
        cache_ref = &mut **ptr;
    }

    let prj_ref: &mut prjs::Prj;
    unsafe{
        prj_ref = &mut **prj;
    }

    let version_str= ffi_string::const_cchar_to_string(version);

    let prjver = match prj_ref.get_ver(&version_str) {
        Some(v) => v,
        None => return false
    };

    let client = cache_ref.client();
    let config = cache_ref.read().unwrap().config.clone();
    let token = match cache_ref.read().unwrap().token.clone() {
        Some(t) => t,
        None => return false
    };


    cache_ref.write().unwrap().prj.add_version_remote(client, &config, &token, &prj_ref.ipn, &prjver)
}



#[no_mangle]
pub extern "C" fn cache_get_all_toplevel_prj( ptr: *mut *mut data::DataCache, prjs: *mut *mut *mut *mut prjs::Prj) -> usize {
    if ptr.is_null() || prjs.is_null() {
        return 0;
    }

    let cache_ref: &mut data::DataCache;
    unsafe{
        cache_ref = &mut **ptr;
    }

    let tmp_vec: Vec<prjs::Prj> = cache_ref.read().unwrap().prj.get_toplevel_prjs();
    let retval = ffi_string::vec_to_tptr::<prjs::Prj>(tmp_vec);

    unsafe{
        *prjs = retval.0;
    }

    return retval.1;
}

#[no_mangle]
pub extern "C" fn cache_get_all_toplevel_prj_ipns( ptr: *mut *mut data::DataCache, prjs: *mut *mut u64) -> usize {
    if ptr.is_null() || prjs.is_null() {
        return 0;
    }

    let cache_ref: &mut data::DataCache;
    unsafe{
        cache_ref = &mut **ptr;
    }
    let tmp_vec: Vec<u64> = cache_ref.read().unwrap().prj.get_toplevel_ipns().into_iter().map(|x| x as u64).collect();
    let retval = ffi_string::vec_to_ptr(tmp_vec);

    /* Save the vector to an outside pointer */
    unsafe{
        *prjs = retval.0;
    }
    return retval.1;
}

/// Free the toplevel project vector
#[no_mangle]
pub extern "C" fn cache_free_toplevel_prj_vec( ptr: *mut *mut *mut prjs::Prj, len: usize ) -> bool {
    if ptr.is_null() {
        return false;
    }
    return ffi_string::free_vec(ptr, len);
}


#[no_mangle]
pub extern "C" fn cache_rm_prj( ptr: *mut *mut data::DataCache, ipn: u64 ) -> bool {
    if ptr.is_null() {
        return false;
    }

    let cache_ref: &mut data::DataCache;
    unsafe{
        cache_ref = &mut **ptr;
    }

    let client = cache_ref.client();
    let config = cache_ref.read().unwrap().config.clone();
    let token = match cache_ref.read().unwrap().token.clone() {
        Some(t) => t,
        None => return false
    };

    let ipn_i64 = ipn as i64;
    cache_ref.write().unwrap().prj.rm_remote(client, &config, &token, &ipn_i64);

    return true;
}

#[no_mangle]
pub extern "C" fn cache_get_prj( ptr: *mut *mut data::DataCache, ipn: u64 ) -> *mut *mut prjs::Prj {
    let prj: &prjs::Prj;

    if ptr.is_null() {
        return ptr::null_mut();
    }

    let cache_ref: &mut data::DataCache;
    unsafe{
        cache_ref = &mut **ptr;
    }

    let client = cache_ref.client();
    let config = cache_ref.read().unwrap().config.clone();
    let token = match cache_ref.read().unwrap().token.clone() {
        Some(t) => t,
        None => return ptr::null_mut()
    };


    let ipn_i64 = ipn as i64;
    /* Getting a bit repetitive, just checking to see where the hell the project is and trying
     * to get it from the remote if not found */
    if !cache_ref.read().unwrap().prj.exists(&ipn_i64) {
        if !cache_ref.write().unwrap().prj.get_remote(client, &config, &token, &ipn_i64) {
            /* Nada; null pointers for you! */
            return ptr::null_mut()
        }
    }
    let read_lock = cache_ref.read().unwrap();

    prj = match read_lock.prj.get_value(&ipn_i64) {
        Some(v) => v,
        None => return ptr::null_mut()
    };

    return Box::into_raw(Box::new(Box::into_raw(Box::new(prj.clone()))));
}

#[no_mangle]
pub extern "C" fn cache_prj_len( ptr: *mut *mut data::DataCache ) -> usize {
    if ptr.is_null() {
        return 0;
    }

    let cache_ref: &mut data::DataCache;
    unsafe{
        cache_ref = &mut **ptr;
    }

    return cache_ref.read().unwrap().prj.len();
}

#[no_mangle]
pub extern "C" fn cache_unselect_all( ptr: *mut *mut data::DataCache) -> bool {
    if ptr.is_null() {
        return false;
    }

    let cache_ref: &mut data::DataCache;
    unsafe{
        cache_ref = &mut **ptr;
    }
    cache_ref.clear_selections();
    return true;
}

#[no_mangle]
pub extern "C" fn cache_select_part_type( ptr: *mut *mut data::DataCache, ptype: *const c_char ) -> bool {
    if ptr.is_null() || ptype.is_null() {
        return false;
    }

    let cache_ref: &mut data::DataCache;
    unsafe{
        cache_ref = &mut **ptr;
    }

    let ptype_str = ffi_string::const_cchar_to_string(ptype).clone();

    cache_ref.write().unwrap().part_type.select(&ptype_str)
}

#[no_mangle]
pub extern "C" fn cache_unselect_part_type( ptr: *mut *mut data::DataCache ) -> bool {
    if ptr.is_null() {
        return false;
    }

    let cache_ref: &mut data::DataCache;
    unsafe{
        cache_ref = &mut **ptr;
    }

    cache_ref.write().unwrap().part_type.unselect();
    return true;
}


#[no_mangle]
pub extern "C" fn cache_select_part( ptr: *mut *mut data::DataCache, ptype: *const c_char, ipn: u64  ) -> bool {
    if ptr.is_null() || ptype.is_null() {
        return false;
    }

    let cache_ref: &mut data::DataCache;
    unsafe{
        cache_ref = &mut **ptr;
    }

    let ptype_str = ffi_string::const_cchar_to_string(ptype);

    let ipn_i64 = ipn as i64;
    cache_ref.write().unwrap().part_type.select_inner(&ptype_str, &ipn_i64)
}

#[no_mangle]
pub extern "C" fn cache_unselect_part( ptr: *mut *mut data::DataCache ) -> bool {
    if ptr.is_null() {
        return false;
    }

    let cache_ref: &mut data::DataCache;
    unsafe{
        cache_ref = &mut **ptr;
    }
    let selected = cache_ref.read().unwrap().part_type.get_selected();
    match selected {
        Some(v) => {
            cache_ref.write().unwrap().part_type.unselect_inner(&v);
            return true;
        },
        None => {
            return false;
        }
    }
}

#[no_mangle]
pub extern "C" fn cache_is_selected_part_type( ptr: *mut *mut data::DataCache, ptype: *const c_char ) -> bool {
    if ptr.is_null() || ptype.is_null() {
        return false;
    }

    let cache_ref: &mut data::DataCache;
    unsafe{
        cache_ref = &mut **ptr;
    }

    let ptype_str = ffi_string::const_cchar_to_string(ptype);

    return cache_ref.read().unwrap().part_type.is_selected(&ptype_str);
}

#[no_mangle]
pub extern "C" fn cache_is_selected_part( ptr: *mut *mut data::DataCache, ptype: *const c_char, ipn: u64  ) -> bool {
    if ptr.is_null() || ptype.is_null() {
        return false;
    }

    let cache_ref: &mut data::DataCache;
    unsafe{
        cache_ref = &mut **ptr;
    }

    let ptype_str = ffi_string::const_cchar_to_string(ptype);

    let ipn_i64 = ipn as i64;
    return cache_ref.read().unwrap().part_type.is_selected_inner(&ptype_str, &ipn_i64);
}

#[no_mangle]
pub extern "C" fn cache_get_selected_part( ptr: *mut *mut data::DataCache) -> *mut *mut parts::Part{
    if ptr.is_null() {
        return ptr::null_mut();
    }

    let cache_ref: &mut data::DataCache;
    unsafe{
        cache_ref = &mut **ptr;
    }

    let selected_ptype = match cache_ref.read().unwrap().part_type.get_selected() {
        Some(v) => v,
        None => return ptr::null_mut()
    };

    let selected_part = match cache_ref.read().unwrap().part_type.get_selected_inner(&selected_ptype) {
        Some(v) => v,
        None => return ptr::null_mut()
    };

    match cache_ref.read().unwrap().part_type.get_value_inner(&selected_ptype, &selected_part){
        Some(v) => return Box::into_raw(Box::new(Box::into_raw(Box::new(v.clone())))),
        None => return ptr::null_mut()
    }
}

#[no_mangle]
pub extern "C" fn cache_get_selected_part_type( ptr: *mut *mut data::DataCache) -> *mut *mut c_char{
    if ptr.is_null() {
        return ptr::null_mut();
    }

    let cache_ref: &mut data::DataCache;
    unsafe{
        cache_ref = &mut **ptr;
    }

    match cache_ref.read().unwrap().part_type.get_selected() {
        Some(v) => return ffi_string::string_to_cchar_ptr(v),
        None => return ptr::null_mut()
    }
}

#[no_mangle]
pub extern "C" fn cache_select_bom( ptr: *mut *mut data::DataCache, ipn: u64 ) -> bool {
    if ptr.is_null() {
        return false;
    }

    let cache_ref: &mut data::DataCache;
    unsafe{
        cache_ref = &mut **ptr;
    }

    let ipn_i64 = ipn as i64;
    cache_ref.write().unwrap().bom.select(&ipn_i64)
}

#[no_mangle]
pub extern "C" fn cache_unselect_bom( ptr: *mut *mut data::DataCache ) -> bool {
    if ptr.is_null() {
        return false;
    }

    let cache_ref: &mut data::DataCache;
    unsafe{
        cache_ref = &mut **ptr;
    }

    cache_ref.write().unwrap().bom.unselect();
    return true;
}

#[no_mangle]
pub extern "C" fn cache_is_selected_bom( ptr: *mut *mut data::DataCache, ipn: u64 ) -> bool {
    if ptr.is_null() {
        return false;
    }

    let cache_ref: &mut data::DataCache;
    unsafe{
        cache_ref = &mut **ptr;
    }

    let ipn_i64 = ipn as i64;
    return cache_ref.read().unwrap().bom.is_selected(&ipn_i64);
}

#[no_mangle]
pub extern "C" fn cache_get_selected_bom( ptr: *mut *mut data::DataCache) -> *mut *mut boms::Bom{
    if ptr.is_null() {
        return ptr::null_mut();
    }

    let cache_ref: &mut data::DataCache;
    unsafe{
        cache_ref = &mut **ptr;
    }

    let ipn = match cache_ref.read().unwrap().bom.get_selected() {
        Some(v) => v,
        None => return ptr::null_mut()
    };

    match cache_ref.read().unwrap().bom.get_value(&ipn) {
        Some(v) => return Box::into_raw(Box::new(Box::into_raw(Box::new(v.clone())))),
        None => return ptr::null_mut()
    }
}

#[no_mangle]
pub extern "C" fn cache_select_prj( ptr: *mut *mut data::DataCache, ipn: u64 ) -> bool {
    if ptr.is_null() {
        return false;
    }

    let cache_ref: &mut data::DataCache;
    unsafe{
        cache_ref = &mut **ptr;
    }

    let ipn_i64 = ipn as i64;
    cache_ref.write().unwrap().prj.select(&ipn_i64);
    return true;
}

#[no_mangle]
pub extern "C" fn cache_unselect_prj( ptr: *mut *mut data::DataCache ) -> bool {
    if ptr.is_null() {
        return false;
    }

    let cache_ref: &mut data::DataCache;
    unsafe{
        cache_ref = &mut **ptr;
    }

    cache_ref.write().unwrap().prj.unselect();
    return true;
}

#[no_mangle]
pub extern "C" fn cache_is_selected_prj( ptr: *mut *mut data::DataCache, ipn: u64 ) -> bool {
    if ptr.is_null() {
        return false;
    }

    let cache_ref: &mut data::DataCache;
    unsafe{
        cache_ref = &mut **ptr;
    }

    let ipn_i64 = ipn as i64;
    return cache_ref.read().unwrap().prj.is_selected(&ipn_i64);
}

#[no_mangle]
pub extern "C" fn cache_get_selected_prj( ptr: *mut *mut data::DataCache) -> *mut *mut prjs::Prj {
    if ptr.is_null() {
        return ptr::null_mut();
    }

    let cache_ref: &mut data::DataCache;
    unsafe{
        cache_ref = &mut **ptr;
    }

    let ipn = match cache_ref.read().unwrap().prj.get_selected() {
        Some(v) => v,
        None => return ptr::null_mut()
    };

    match cache_ref.read().unwrap().prj.get_value(&ipn) {
        Some(v) => return Box::into_raw(Box::new(Box::into_raw(Box::new(v.clone())))),
        None => return ptr::null_mut()
    }
}

/// Use Query string to search for part based off of MPN
#[no_mangle]
pub extern "C" fn cache_search_ptype_part_mpn( ptr: *mut *mut data::DataCache, ptype: *const c_char, query: *const c_char, parts: *mut *mut *mut *mut parts::Part ) -> usize {
    if ptr.is_null() || ptype.is_null() || query.is_null() || parts.is_null() {
        return 0;
    }

    let cache_ref: &mut data::DataCache;
    unsafe{
        cache_ref = &mut **ptr;
    }

    let ptype_str = ffi_string::const_cchar_to_string(ptype);
    let query_str = ffi_string::const_cchar_to_string(query);

    let part_vec = match cache_ref.read().unwrap().part_type.get_value(&ptype_str) {
        Some(v) => {
            v.search(&query_str)
        }
        None => return 0
    };

    let retval = ffi_string::vec_to_tptr(part_vec);
    unsafe {
        *parts = retval.0;
    }
    return retval.1;
}

/// Search for parts by MPN across all part types
#[no_mangle]
pub extern "C" fn cache_search_all_part_mpn( ptr: *mut *mut data::DataCache, query: *const c_char, parts: *mut *mut *mut *mut parts::Part ) -> usize {
    if ptr.is_null() || query.is_null() || parts.is_null() {
        return 0;
    }

    let cache_ref: &mut data::DataCache;
    unsafe{
        cache_ref = &mut **ptr;
    }

    let query_str = ffi_string::const_cchar_to_string(query);

    let part_vec = cache_ref.read().unwrap().part_type.search_all_inner(&query_str);

    let retval = ffi_string::vec_to_tptr(part_vec);
    unsafe {
        *parts = retval.0;
    }
    return retval.1;
}

/// Use Query string to search for part type
#[no_mangle]
pub extern "C" fn cache_search_ptype( ptr: *mut *mut data::DataCache, query: *const c_char, ptypes: *mut *mut *mut c_char) -> usize {
    if ptr.is_null() || query.is_null() || ptypes.is_null() {
        return 0;
    }

    let cache_ref: &mut data::DataCache;
    unsafe{
        cache_ref = &mut **ptr;
    }

    let query_str = ffi_string::const_cchar_to_string(query);

    let ptype_vec = cache_ref.read().unwrap().part_type
                        .search(&query_str)
                        .iter()
                        .map(|x| x.ptype.clone() )
                        .collect();

    let retval = ffi_string::string_vec_to_cchar_ptr(ptype_vec);
    unsafe {
        *ptypes = retval.0;
    }
    return retval.1;
}

/// Use Query string to search for project by name
#[no_mangle]
pub extern "C" fn cache_search_project_name( ptr: *mut *mut data::DataCache, query: *const c_char, prjs: *mut *mut *mut c_char) -> usize {
    if ptr.is_null() || query.is_null() || prjs.is_null() {
        return 0;
    }

    let cache_ref: &mut data::DataCache;
    unsafe{
        cache_ref = &mut **ptr;
    }

    let query_str = ffi_string::const_cchar_to_string(query);
    let query_name: data::prjcache::PrjName = query_str.as_str().into();


    let prj_vec = cache_ref.read().unwrap().prj
                        .search(&query_name)
                        .iter()
                        .map(|x| x.name.clone() )
                        .collect();

    let retval = ffi_string::string_vec_to_cchar_ptr(prj_vec);
    unsafe {
        *prjs = retval.0;
    }
    return retval.1;
}

/// Use Query string to search for project by part number (given part number, not ipn)
#[no_mangle]
pub extern "C" fn cache_search_project_pn( ptr: *mut *mut data::DataCache, query: *const c_char, prjs: *mut *mut *mut c_char) -> usize {
    if ptr.is_null() || query.is_null() || prjs.is_null() {
        return 0;
    }

    let cache_ref: &mut data::DataCache;
    unsafe{
        cache_ref = &mut **ptr;
    }

    let query_str = ffi_string::const_cchar_to_string(query);
    let query_pn: data::prjcache::PrjPn = query_str.as_str().into();


    let ptype_vec = cache_ref.read().unwrap().prj
                        .search(&query_pn)
                        .iter()
                        .map(|x| x.pn.clone() )
                        .collect();

    let retval = ffi_string::string_vec_to_cchar_ptr(ptype_vec);
    unsafe {
        *prjs = retval.0;
    }
    return retval.1;
}

/// Get project ipn from name
#[no_mangle]
pub extern "C" fn cache_get_prj_ipn_from_name( ptr: *mut *mut data::DataCache, query: *const c_char) -> u64 {
    if ptr.is_null() || query.is_null() {
        return 0;
    }

    let cache_ref: &mut data::DataCache;
    unsafe{
        cache_ref = &mut **ptr;
    }

    let query_str = ffi_string::const_cchar_to_string(query);

    match cache_ref.read().unwrap().prj.iter().find(|x| x.value.name == query_str ) {
        Some(v) => v.value.ipn as u64,
        None => 0
    }
}

/// Get all Boms from project version
#[no_mangle]
pub extern "C" fn cache_get_boms_from_prjver( ptr: *mut *mut data::DataCache, ipn: u64, version: *const c_char, boms: *mut *mut *mut *mut boms::Bom ) -> usize {
    if ptr.is_null() || version.is_null() {
        return 0;
    }

    let cache_ref: &mut data::DataCache;
    unsafe{
        cache_ref = &mut **ptr;
    }

    let ver_str = ffi_string::const_cchar_to_string(version);

    let bom_vec = cache_ref.get_boms_for_prj_version(ipn as i64, &ver_str);

    let ffi_boms = ffi_string::vec_to_tptr(bom_vec);

    unsafe {
        *boms = ffi_boms.0;
    }

    return ffi_boms.1;

}

#[no_mangle]
pub extern "C" fn cache_get_bom_names_for_prj_version( ptr: *mut *mut data::DataCache, ipn: u64, version: *const c_char, boms: *mut *mut *mut c_char ) -> usize {
    if ptr.is_null() || version.is_null() {
        return 0;
    }

    let cache_ref: &mut data::DataCache;
    unsafe{
        cache_ref = &mut **ptr;
    }

    let ver_str = ffi_string::const_cchar_to_string(version);

    let bom_vec = cache_ref.get_bom_names_for_prj_version(ipn as i64, &ver_str);

    let ffi_boms = ffi_string::string_vec_to_cchar_ptr(bom_vec);

    unsafe {
        *boms = ffi_boms.0;
    }

    return ffi_boms.1;

}

#[no_mangle]
pub extern "C" fn cache_get_bom_from_prj_version( ptr: *mut *mut data::DataCache, ipn: u64, version: *const c_char, name: *const c_char ) -> *mut *mut boms::Bom  {
    if ptr.is_null() || version.is_null() || name.is_null() {
        return std::ptr::null_mut();
    }

    let cache_ref: &mut data::DataCache;
    unsafe{
        cache_ref = &mut **ptr;
    }

    let ver_str = ffi_string::const_cchar_to_string(version);
    let name_str = ffi_string::const_cchar_to_string(name);

    let boms = cache_ref.get_boms_for_prj_version(ipn as i64, &ver_str);

    match boms.into_iter().find(|b| b.name == name_str) {
        Some(bom) => Box::into_raw(Box::new(Box::into_raw(Box::new(bom)))),
        None => std::ptr::null_mut(),
    }
}

/// Use Query string to search for bom by name
#[no_mangle]
pub extern "C" fn cache_search_bom_name( ptr: *mut *mut data::DataCache, query: *const c_char, boms: *mut *mut *mut c_char) -> usize {
    if ptr.is_null() || query.is_null() || boms.is_null() {
        return 0;
    }

    let cache_ref: &mut data::DataCache;
    unsafe{
        cache_ref = &mut **ptr;
    }

    let query_str = ffi_string::const_cchar_to_string(query);

    let prj_vec = cache_ref.read().unwrap().bom
                        .search(&query_str)
                        .iter()
                        .map(|x| x.name.clone() )
                        .collect();

    let retval = ffi_string::string_vec_to_cchar_ptr(prj_vec);
    unsafe {
        *boms = retval.0;
    }
    return retval.1;
}

#[no_mangle]
pub extern "C" fn cache_get_parts_from_bom_version( ptr: *mut *mut data::DataCache, ipn: u64, version: *const c_char, parts: *mut *mut *mut *mut parts::Part) -> usize {

    if ptr.is_null() {
        return 0;
    }

    let cache_ref: &mut data::DataCache;
    unsafe{
        cache_ref = &mut **ptr;
    }

    let ver_string = ffi_string::const_cchar_to_string(version);
    let client = cache_ref.client();
    let config = cache_ref.read().unwrap().config.clone();
    let token = match cache_ref.read().unwrap().token.clone() {
        Some(t) => t,
        None => return 0
    };

    let ipn_i64 = ipn as i64;
    /* Check if the BOM exists in the local cache; try to get from the remote if not found */
    if !cache_ref.read().unwrap().bom.exists(&ipn_i64) {
        /* Not found locally, get from remote */
        if !cache_ref.write().unwrap().bom.get_remote(client, &config, &token, &ipn_i64) {
            /* Was not found on remote, doesn't exist */
            return 0;
        }
    }

    /* At this point, either the bom is already present in the cache or was updated from the remote */
    let mut bom = match cache_ref.read().unwrap().bom.get_value(&ipn_i64) {
        Some(v) => v.clone(),
        /* Something weird happened, should have returned something at this point so just give a null pointer */
        None => return 0
    };

    /* Convert each bom item into a part */
    let part_vec = cache_ref.get_parts_from_bom(&mut bom, &ver_string);

    let retval = ffi_string::vec_to_tptr::<parts::Part>(part_vec);
    unsafe {
        *parts = retval.0;
    }
    return retval.1;

}

#[no_mangle]
pub extern "C" fn cache_bom_line_to_part(ptr: *mut *mut data::DataCache, item: *mut *mut boms::Item) -> *mut *mut parts::Part {
    if ptr.is_null() || item.is_null() {
        return ptr::null_mut();
    }

    let item_ref: & boms::Item;
    unsafe{
        item_ref = & **item;
    }

    // let ptype = item_ref.type_field.clone();
    // let ipn = item_ref.ipn;

    let cache_ref: &mut data::DataCache;
    unsafe{
        cache_ref = &mut **ptr;
    }

    match cache_ref.bom_line_to_part(item_ref) {
        Some(v) => Box::into_raw(Box::new(Box::into_raw(Box::new(v.clone())))),
        None => ptr::null_mut()
    }


    // /* Check if it exists in the local cache */
    // if !cache_ref.part_type.exists_inner(&ptype, &ipn) {
    //     /* Try to get from remote */
    //     if !cache_ref.part_type.get_remote_inner(&cache_ref.config, &ptype, &ipn) {
    //         /* Couldn't get the part from the remote, it doesn't exist */
    //         return ptr::null_mut()
    //     }
    // }

    // /* Whether or not the cache was updated properly from the remote, try and get the new part */
    // match cache_ref.part_type.get_value_inner(&ptype, &ipn) {
    //     Some(v) => return Box::into_raw(Box::new(Box::into_raw(Box::new(v.clone())))),
    //     /* Something weird happened, just return a null pointer */
    //     None => return ptr::null_mut()
    // }
}

/// Update local cache from remote data
#[no_mangle]
pub extern "C" fn cache_update_local( ptr: *mut *mut data::DataCache ) {
    if ptr.is_null() {
        return;
    }

    let cache_ref: &mut data::DataCache;
    unsafe{
        cache_ref = &mut **ptr;
    }

    cache_ref.update_local();
}

#[no_mangle]
pub extern "C" fn cache_update_inv( ptr: *mut *mut data::DataCache ) {
    if ptr.is_null() {
        return;
    }

    let cache_ref: &mut data::DataCache;
    unsafe{
        cache_ref = &mut **ptr;
    }

    cache_ref.update_inv();
}

#[no_mangle]
pub extern "C" fn cache_update_parts( ptr: *mut *mut data::DataCache ) {
    if ptr.is_null() {
        return;
    }

    let cache_ref: &mut data::DataCache;
    unsafe{
        cache_ref = &mut **ptr;
    }

    cache_ref.update_parts();
}

#[no_mangle]
pub extern "C" fn cache_update_prjs( ptr: *mut *mut data::DataCache ) {
    if ptr.is_null() {
        return;
    }

    let cache_ref: &mut data::DataCache;
    unsafe{
        cache_ref = &mut **ptr;
    }

    cache_ref.update_prjs();
}


#[no_mangle]
pub extern "C" fn cache_get_container( ptr: *mut *mut data::DataCache, ipn: u64 ) -> *mut *mut containers::Container {
    if ptr.is_null() {
        return ptr::null_mut();
    }

    let cache_ref: &mut data::DataCache;
    unsafe{
        cache_ref = &mut **ptr;
    }

    let ipn_i64 = ipn as i64;
    match cache_ref.read().unwrap().container.get_value(&ipn_i64) {
        Some(v) => return Box::into_raw(Box::new(Box::into_raw(Box::new(v.clone())))),
        None => return ptr::null_mut()
    }

}

#[no_mangle]
pub extern "C" fn cache_get_container_ipns( ptr: *mut *mut data::DataCache, container_sns: *mut *mut u64 ) -> usize {
    if ptr.is_null() {
        return 0;
    }

    let metadata = get_cache_metadata( ptr ).unwrap();
    let ipns: Vec<u64> = metadata.containers.iter().map(|c| *c as u64).collect();

    let retval = ffi_string::u64_vec_to_ptr(ipns);

    unsafe {
        *container_sns = retval.0;
    }
    return retval.1;
}

#[no_mangle]
pub extern "C" fn cache_get_container_serials( ptr: *mut *mut data::DataCache, container_sns: *mut *mut *mut c_char ) -> usize {
    if ptr.is_null() {
        return 0;
    }

    let cache_ref: &mut data::DataCache;
    unsafe{
        cache_ref = &mut **ptr;
    }

    let serials = cache_ref.read().unwrap().container.iter().map(|c| c.value.sn.clone()).collect();
    let retval = ffi_string::string_vec_to_cchar_ptr(serials);
    unsafe {
        *container_sns = retval.0;
    }
    return retval.1;
}

#[no_mangle]
pub extern "C" fn cache_get_all_containers( ptr: *mut *mut data::DataCache, container_sns: *mut *mut *mut *mut containers::Container ) -> usize {
    if ptr.is_null() {
        return 0;
    }

    let cache_ref: &mut data::DataCache;
    unsafe{
        cache_ref = &mut **ptr;
    }

    let containers = cache_ref.read().unwrap().container.iter().map(|c| c.value.clone()).collect();
    let retval = ffi_string::vec_to_tptr::<containers::Container>(containers);
    unsafe {
        *container_sns = retval.0;
    }
    return retval.1;
}


#[no_mangle]
pub extern "C" fn free_container_vec( ptr: *mut *mut *mut containers::Container, len: usize ) -> bool {
    ffi_string::free_vec(ptr, len)
}

#[no_mangle]
pub extern "C" fn free_sensor_vec( ptr: *mut *mut *mut sensors::Sensor, len: usize ) -> bool {
    ffi_string::free_vec(ptr, len)
}

#[no_mangle]
pub extern "C" fn cache_get_num_container( ptr: *mut *mut data::DataCache ) -> usize {
    if ptr.is_null() {
        return 0;
    }

    let cache_ref: &mut data::DataCache;
    unsafe{
        cache_ref = &mut **ptr;
    }

    return cache_ref.read().unwrap().container.len();

}

#[no_mangle]
pub extern "C" fn cache_get_all_sensors( ptr: *mut *mut data::DataCache, sensors: *mut *mut *mut *mut sensors::Sensor ) -> usize {
    if ptr.is_null() {
        return 0;
    }

    let cache_ref: &mut data::DataCache;
    unsafe{
        cache_ref = &mut **ptr;
    }

    let sensors_vec = cache_ref.read().unwrap().sensor.iter().map(|c| c.value.clone()).collect();
    let retval = ffi_string::vec_to_tptr::<sensors::Sensor>(sensors_vec);
    unsafe {
        *sensors = retval.0;
    }
    return retval.1;
}

#[no_mangle]
pub extern "C" fn cache_get_num_sensor( ptr: *mut *mut data::DataCache ) -> usize {
    if ptr.is_null() {
        return 0;
    }

    let cache_ref: &mut data::DataCache;
    unsafe{
        cache_ref = &mut **ptr;
    }

    return cache_ref.read().unwrap().sensor.len();

}

// #[no_mangle]
// pub extern "C" fn cache_get_sensor_ipns( ptr: *mut *mut data::DataCache, sensor_sns: *mut *mut u64 ) -> usize {
//     if ptr.is_null() {
//         return 0;
//     }

//     let metadata = get_cache_metadata( ptr ).unwrap();
//     let ipns = metadata.sensors.iter().map(|c| c.clone()).collect();

//     let retval = ffi_string::u64_vec_to_ptr(ipns);

//     unsafe {
//         *sensor_sns = retval.0;
//     }
//     return retval.1;
// }

// pub extern "C" fn cache_get_container_for_sensor( ptr: *mut *mut data::DataCache, sn: *mut c_str );

#[no_mangle]
pub extern "C" fn cache_container_get_sensor( ptr: *mut *mut data::DataCache, container_ipn: u64, xpos: u16, ypos: u16 ) -> *mut *mut sensors::Sensor {
    if ptr.is_null() {
        return ptr::null_mut();
    }

    let cache_ref: &mut data::DataCache;
    unsafe{
        cache_ref = &mut **ptr;
    }

    let pos =  containers::ContainerPos {
        x: xpos,
        y: ypos
    };

    let container_ipn_i64 = container_ipn as i64;
    let read_lock = cache_ref.read().unwrap();
    let container = match read_lock.container.get_value(&container_ipn_i64) {
        Some(c) => c,
        None => return ptr::null_mut()
    };

    let sensor_sn = match container.sensors.get(&pos) {
        Some(v) => {
            match v {
                Some(sn) => sn.clone(),
                None => return ptr::null_mut()
            }
        },
        None => return ptr::null_mut()
    };

    // Sensor cache is keyed by serial number
    match read_lock.sensor.get_value(&sensor_sn) {
        Some(v) => return Box::into_raw(Box::new(Box::into_raw(Box::new(v.clone())))),
        None => return ptr::null_mut()
    }

}

#[no_mangle]
pub extern "C" fn cache_container_get_all_sensors( ptr: *mut *mut data::DataCache, container_ipn: u64, sensors: *mut *mut *mut *mut sensors::Sensor ) -> usize {
    if ptr.is_null() {
        return 0;
    }

    let cache_ref: &mut data::DataCache;
    unsafe{
        cache_ref = &mut **ptr;
    }

    let container_ipn_i64 = container_ipn as i64;
    let read_lock = cache_ref.read().unwrap();
    let container = match read_lock.container.get_value(&container_ipn_i64) {
        Some(c) => c,
        None => return 0
    };

    let mut sensor_vec: Vec<sensors::Sensor> = vec![];
    for sensor in container.sensors.iter() {
        if let Some(sn) = sensor.1 {
            // Sensor cache is keyed by serial number
            match read_lock.sensor.get_value(sn) {
                Some(v) => sensor_vec.push(v.clone()),
                None => return 0
            }
        }
    }
    let sensor_ptr = ffi_string::vec_to_tptr::<sensors::Sensor>(sensor_vec);
    let nsensors = sensor_ptr.1;
    unsafe {
        *sensors = sensor_ptr.0;
    }

    return nsensors;
}

#[no_mangle]
pub extern "C" fn cache_select_container( ptr: *mut *mut data::DataCache, ipn: u64  ) -> bool {
    if ptr.is_null() {
        return false;
    }

    let cache_ref: &mut data::DataCache;
    unsafe{
        cache_ref = &mut **ptr;
    }

    let ipn_i64 = ipn as i64;
    cache_ref.write().unwrap().container.select(&ipn_i64)
}

#[no_mangle]
pub extern "C" fn cache_unselect_container( ptr: *mut *mut data::DataCache ) -> bool {
    if ptr.is_null() {
        return false;
    }

    let cache_ref: &mut data::DataCache;
    unsafe{
        cache_ref = &mut **ptr;
    }

    cache_ref.write().unwrap().container.unselect();
    return true;

}

#[no_mangle]
pub extern "C" fn cache_get_selected_container( ptr: *mut *mut data::DataCache ) -> *mut *mut containers::Container {
    if ptr.is_null() {
        return ptr::null_mut();
    }

    let cache_ref: &mut data::DataCache;
    unsafe{
        cache_ref = &mut **ptr;
    }

    let ipn = match cache_ref.read().unwrap().container.get_selected() {
        Some(v) => v,
        None => return ptr::null_mut()
    };

    match cache_ref.read().unwrap().container.get_value(&ipn) {
        Some(v) => return Box::into_raw(Box::new(Box::into_raw(Box::new(v.clone())))),
        None => return ptr::null_mut()
    }
}

#[no_mangle]
pub extern "C" fn cache_is_selected_container( ptr: *mut *mut data::DataCache, ipn: u64) -> bool {
    if ptr.is_null() {
        return false;
    }

    let cache_ref: &mut data::DataCache;
    unsafe{
        cache_ref = &mut **ptr;
    }

    let ipn_i64 = ipn as i64;
    return cache_ref.read().unwrap().container.is_selected(&ipn_i64);
}

#[no_mangle]
pub extern "C" fn cache_get_sensor( ptr: *mut *mut data::DataCache, sn: *const c_char ) -> *mut *mut sensors::Sensor {
    if ptr.is_null() {
        return ptr::null_mut();
    }

    let sn_str = ffi_string::const_cchar_to_string(sn);


    let cache_ref: &mut data::DataCache;
    unsafe{
        cache_ref = &mut **ptr;
    }

    match cache_ref.read().unwrap().sensor.get_value(&sn_str) {
        Some(v) => return Box::into_raw(Box::new(Box::into_raw(Box::new(v.clone())))),
        None => return ptr::null_mut()
    }
}

#[no_mangle]
pub extern "C" fn cache_select_sensor( ptr: *mut *mut data::DataCache, sn: *const c_char ) -> bool {
    if ptr.is_null() {
        return false;
    }

    let sn_str = ffi_string::const_cchar_to_string(sn);


    let cache_ref: &mut data::DataCache;
    unsafe{
        cache_ref = &mut **ptr;
    }

    // match cache_ref.sensor.get_value(&sn_str) {
    //     Some(v) =>,
    //     None => return ptr::null_mut()
    // }
    let _ = sn;
    cache_ref.write().unwrap().sensor.select(&sn_str)
}

#[no_mangle]
pub extern "C" fn cache_unselect_sensor( ptr: *mut *mut data::DataCache ) -> bool {
    if ptr.is_null() {
        return false;
    }

    let cache_ref: &mut data::DataCache;
    unsafe{
        cache_ref = &mut **ptr;
    }

    cache_ref.write().unwrap().sensor.unselect();
    return true;

}

#[no_mangle]
pub extern "C" fn cache_get_selected_sensor( ptr: *mut *mut data::DataCache ) -> *mut *mut sensors::Sensor {
    if ptr.is_null() {
        return ptr::null_mut();
    }

    let cache_ref: &mut data::DataCache;
    unsafe{
        cache_ref = &mut **ptr;
    }

    let ipn = match cache_ref.read().unwrap().sensor.get_selected() {
        Some(v) => v,
        None => return ptr::null_mut()
    };

    match cache_ref.read().unwrap().sensor.get_value(&ipn) {
        Some(v) => return Box::into_raw(Box::new(Box::into_raw(Box::new(v.clone())))),
        None => return ptr::null_mut()
    }
}

#[no_mangle]
pub extern "C" fn cache_is_selected_sensor( ptr: *mut *mut data::DataCache, ipn: u64) -> bool {
    if ptr.is_null() {
        return false;
    }

    let cache_ref: &mut data::DataCache;
    unsafe{
        cache_ref = &mut **ptr;
    }

    let ipn_i64 = ipn as i64;
    return cache_ref.read().unwrap().container.is_selected(&ipn_i64);
}

#[no_mangle]
pub extern "C" fn cache_sensor_register_part( ptr: *mut *mut data::DataCache, sn: *const c_char, ptype: *const c_char, part_ipn: u64, quantity: u64) -> bool {
    if ptr.is_null() {
        return false;
    }

    let serial_num_str = ffi_string::const_cchar_to_string(sn);
    let ptype_str = ffi_string::const_cchar_to_string(ptype);

    let cache_ref: &mut data::DataCache;
    unsafe{
        cache_ref = &mut **ptr;
    }

    let client = cache_ref.client();
    let config = cache_ref.read().unwrap().config.clone();
    let token = match cache_ref.read().unwrap().token.clone() {
        Some(t) => t,
        None => return false
    };

    let retval = cache_ref.write().unwrap().sensor.register(client, &config, &token, &serial_num_str, &ptype_str, part_ipn as i64, Some(quantity as i64));

    return retval;

}

#[no_mangle]
pub extern "C" fn cache_sensor_unregister_part( ptr: *mut *mut data::DataCache, sn: *const c_char) -> bool {
    if ptr.is_null() {
        return false;
    }

    let serial_num_str = ffi_string::const_cchar_to_string(sn);
    let cache_ref: &mut data::DataCache;
    unsafe{
        cache_ref = &mut **ptr;
    }
    let client = cache_ref.client();
    let config = cache_ref.read().unwrap().config.clone();
    let token = match cache_ref.read().unwrap().token.clone() {
        Some(t) => t,
        None => return false
    };

    let retval = cache_ref.write().unwrap().sensor.unregister(client, &config, &token, &serial_num_str);

    return retval;
}

#[no_mangle]
pub extern "C" fn cache_sensor_reset( ptr: *mut *mut data::DataCache, sn: *const c_char) -> bool {
    if ptr.is_null() {
        return false;
    }

    let serial_num_str = ffi_string::const_cchar_to_string(sn);
    let cache_ref: &mut data::DataCache;
    unsafe{
        cache_ref = &mut **ptr;
    }
    let client = cache_ref.client();
    let config = cache_ref.read().unwrap().config.clone();
    let token = match cache_ref.read().unwrap().token.clone() {
        Some(t) => t,
        None => return false
    };

    let retval = cache_ref.write().unwrap().sensor.reset(client, &config, &token, &serial_num_str);

    return retval;
}

#[no_mangle]
// pub extern "C" fn cache_sensor_get_part( ptr: *mut *mut data::DataCache, sn: *mut c_char) -> *mut *mut parts::Part {
pub extern "C" fn cache_sensor_get_part( ptr: *mut *mut data::DataCache, sn: *mut *mut c_char) -> *mut *mut parts::Part {

    if ptr.is_null() || sn.is_null() {
        return ptr::null_mut();
    }

    // let serial_num_str = ffi_string::cchar_to_string(sn);
    let serial_num_str = ffi_string::cchar_ptr_to_string(sn);
    let cache_ref: &mut data::DataCache;
    unsafe{
        cache_ref = &mut **ptr;
    }

    let sensor = match cache_ref.read().unwrap().sensor.get(&serial_num_str) {
        Some(v) => v.value.clone(),
        None => return ptr::null_mut()
    };

    let ptype = match sensor.part_type {
        Some(ref v) => v.clone(),
        None => return ptr::null_mut()
    };
    let part_ipn = match sensor.part_ipn {
        Some(v) => v,
        None => return ptr::null_mut()
    };

    if ptype.is_empty() || part_ipn == 0 {
        return ptr::null_mut();
    }
    let client = cache_ref.client();
    let config = cache_ref.read().unwrap().config.clone();
    let token = match cache_ref.read().unwrap().token.clone() {
        Some(t) => t,
        None => return ptr::null_mut()
    };

    /* Check if it exists in the local cache */
    if !cache_ref.read().unwrap().part_type.exists_inner(&ptype, &part_ipn) {
        /* Try to get from remote */
        if !cache_ref.write().unwrap().part_type.get_remote_inner(client, &config, &token, &ptype, &part_ipn) {
            /* Couldn't get the part from the remote, it doesn't exist */
            return ptr::null_mut()
        }
    }

    /* Whether or not the cache was updated properly from the remote, try and get the new part */
    match cache_ref.read().unwrap().part_type.get_value_inner(&ptype, &part_ipn) {
        Some(v) => return Box::into_raw(Box::new(Box::into_raw(Box::new(v.clone())))),
        /* Something weird happened, just return a null pointer */
        None => return ptr::null_mut()
    }
}

/// Get all sensors for a given part. Returns the number of sensors found, and stores the array in "sensors"
#[no_mangle]
pub extern "C" fn cache_part_get_all_sensor( ptr: *mut *mut data::DataCache, ptype: *const c_char, ipn: u64, sensors: *mut *mut *mut *mut sensors::Sensor) -> usize {
    if ptr.is_null() || ptype.is_null() || sensors.is_null() {
        return 0;
    }

    let cache_ref: &mut data::DataCache;
    unsafe{
        cache_ref = &mut **ptr;
    }

    let ptype = ffi_string::const_cchar_to_string(ptype);

    let client = cache_ref.client();
    let config = cache_ref.read().unwrap().config.clone();
    let token = match cache_ref.read().unwrap().token.clone() {
        Some(t) => t,
        None => return 0
    };

    let ipn_i64 = ipn as i64;
    /* Check if it exists in the local cache */
    if !cache_ref.read().unwrap().part_type.exists_inner(&ptype, &ipn_i64) {
        /* Try to get from remote */
        if !cache_ref.write().unwrap().part_type.get_remote_inner(client, &config, &token, &ptype, &ipn_i64) {
            /* Couldn't get the part from the remote, it doesn't exist */
            return 0;
        }
    }

    let vec_sensors = cache_ref.get_all_sensors_for_part(&ptype, ipn_i64);

    let sensor_ptr = ffi_string::vec_to_tptr::<sensors::Sensor>(vec_sensors);
    let nsensors = sensor_ptr.1;
    unsafe {
        *sensors = sensor_ptr.0;
    }

    return nsensors;

}

#[no_mangle]
pub extern "C" fn cache_get_part_all_sensor_quantity( ptr: *mut *mut data::DataCache, ptype: *const c_char, ipn: u64, quantity: *mut u64) -> bool {
    if ptr.is_null() || ptype.is_null() || quantity.is_null() {
        return false;
    }

    let cache_ref: &mut data::DataCache;
    unsafe{
        cache_ref = &mut **ptr;
    }

    let ptype = ffi_string::const_cchar_to_string(ptype);

    let client = cache_ref.client();
    let config = cache_ref.read().unwrap().config.clone();
    let token = match cache_ref.read().unwrap().token.clone() {
        Some(t) => t,
        None => return false
    };

    let ipn_i64 = ipn as i64;
    /* Check if it exists in the local cache */
    if !cache_ref.read().unwrap().part_type.exists_inner(&ptype, &ipn_i64) {
        /* Try to get from remote */
        if !cache_ref.write().unwrap().part_type.get_remote_inner(client, &config, &token, &ptype, &ipn_i64) {
            /* Couldn't get the part from the remote, it doesn't exist */
            return false;
        }
    }

    let result = match cache_ref.get_part_all_sensor_quantity(&ptype, ipn_i64) {
        Some(q) => {
            unsafe {
                *quantity = q as u64;
                true
            }
        },
        None => {
            false
        }
    };
    return result;

}

#[no_mangle]
pub extern "C" fn container_new_cert( ptr: *mut *mut data::DataCache,  container: *mut *mut containers::Container, cert: *mut *mut c_char, privkey: *mut *mut c_char ) -> bool {
    if ptr.is_null() || container.is_null() || cert.is_null() || privkey.is_null() {
        return false;
    }

    let cache_ref: &mut data::DataCache;
    unsafe{
        cache_ref = &mut **ptr;
    }

    let container_ref: &mut containers::Container;
    unsafe {
        container_ref = &mut **container;
    }
    let client = cache_ref.client();
    let config = cache_ref.read().unwrap().config.clone();
    let token = match cache_ref.read().unwrap().token.clone() {
        Some(t) => t,
        None => return false
    };

    let result = match api::container::get_new_cert(client, &config, &token, &container_ref.sn, &container_ref.location, &container_ref.container_type) {
        Ok(v) => v,
        Err(_) => return false
    };

    let cert_val = ffi_string::vec_to_ptr_unsorted(result.cert);
    let privkey_val = ffi_string::vec_to_ptr_unsorted(result.privkey);

    unsafe {
        *cert = cert_val.0 as *mut c_char;
        *privkey = privkey_val.0 as *mut c_char;
    }
    return true;

}

#[no_mangle]
pub extern "C" fn cache_get_container_type_names(
    ptr: *mut *mut data::DataCache,
    names: *mut *mut *mut c_char,
) -> usize {
    if ptr.is_null() || names.is_null() {
        return 0;
    }

    let cache_ref: &data::DataCache;
    unsafe {
        cache_ref = & **ptr;
    }

    if !cache_ref.check_login() {
        return 0;
    }

    let client = cache_ref.client();
    let config = cache_ref.read().unwrap().config.clone();
    let token = match cache_ref.read().unwrap().token.clone() {
        Some(t) => t,
        None => return 0
    };

    let ctypes = match api::container_type::get_all(client, &config, &token) {
        Ok(v) => v,
        Err(_) => return 0
    };

    let name_vec: Vec<String> = ctypes.iter().map(|ct| ct.product_name.clone()).collect();
    let retval = ffi_string::string_vec_to_cchar_ptr(name_vec);
    unsafe {
        *names = retval.0;
    }
    return retval.1;
}

#[no_mangle]
pub extern "C" fn cache_create_container_type(
    ptr: *mut *mut data::DataCache,
    product_name: *const c_char,
    n_x: i32,
    n_y: i32,
) -> bool {
    if ptr.is_null() || product_name.is_null() {
        return false;
    }

    let cache_ref: &data::DataCache;
    unsafe {
        cache_ref = & **ptr;
    }

    if !cache_ref.check_login() {
        return false;
    }

    let client = cache_ref.client();
    let config = cache_ref.read().unwrap().config.clone();
    let token = match cache_ref.read().unwrap().token.clone() {
        Some(t) => t,
        None => return false
    };

    let name_str = ffi_string::const_cchar_to_string(product_name);
    let new_ctype = api::container_type::NewContainerType {
        product_name: name_str,
        n_x,
        n_y,
    };

    match api::container_type::new(client, &config, &token, &new_ctype) {
        Ok(_) => true,
        Err(_) => false
    }
}

#[no_mangle]
pub extern "C" fn cache_setup_container(
    ptr: *mut *mut data::DataCache,
    sn: *const c_char,
    location: *const c_char,
    container_type: *const c_char,
    save_dir: *const c_char,
) -> bool {
    if ptr.is_null() || sn.is_null() || location.is_null() || container_type.is_null() || save_dir.is_null() {
        return false;
    }

    let cache_ref: &mut data::DataCache;
    unsafe {
        cache_ref = &mut **ptr;
    }

    if !cache_ref.check_login() {
        return false;
    }

    let client = cache_ref.client();
    let config = cache_ref.read().unwrap().config.clone();
    let token = match cache_ref.read().unwrap().token.clone() {
        Some(t) => t,
        None => return false
    };

    let sn_str = ffi_string::const_cchar_to_string(sn);
    let location_str = ffi_string::const_cchar_to_string(location);
    let ctype_str = ffi_string::const_cchar_to_string(container_type);
    let dir_str = ffi_string::const_cchar_to_string(save_dir);

    match api::container::setup_container(client, &config, &token, &sn_str, &location_str, &ctype_str, &dir_str) {
        Ok(_) => true,
        Err(_) => false
    }
}

/// Delete a container by serial number via the cache layer.
#[no_mangle]
pub extern "C" fn cache_delete_container(
    ptr: *mut *mut data::DataCache,
    sn: *const c_char,
) -> bool {
    if ptr.is_null() || sn.is_null() {
        return false;
    }

    let cache_ref: &data::DataCache;
    unsafe {
        if (*ptr).is_null() { return false; }
        cache_ref = & **ptr;
    }

    if !cache_ref.check_login() {
        return false;
    }

    let sn_str = ffi_string::const_cchar_to_string(sn);
    let client = cache_ref.client();
    let config = cache_ref.read().unwrap().config.clone();
    let token = match cache_ref.read().unwrap().token.clone() {
        Some(t) => t,
        None => return false
    };

    cache_ref.write().unwrap().container.delete_by_sn(client, &config, &token, &sn_str)
}

/// Edit a container's location by serial number via the cache layer.
/// Returns the updated Container or null on failure.
#[no_mangle]
pub extern "C" fn cache_edit_container(
    ptr: *mut *mut data::DataCache,
    sn: *const c_char,
    location: *const c_char,
) -> *mut *mut containers::Container {
    if ptr.is_null() || sn.is_null() {
        return std::ptr::null_mut();
    }

    let cache_ref: &data::DataCache;
    unsafe {
        if (*ptr).is_null() { return std::ptr::null_mut(); }
        cache_ref = & **ptr;
    }

    if !cache_ref.check_login() {
        return std::ptr::null_mut();
    }

    let sn_str = ffi_string::const_cchar_to_string(sn);
    let loc = if !location.is_null() {
        Some(ffi_string::const_cchar_to_string(location))
    } else {
        None
    };

    let client = cache_ref.client();
    let config = cache_ref.read().unwrap().config.clone();
    let token = match cache_ref.read().unwrap().token.clone() {
        Some(t) => t,
        None => return std::ptr::null_mut(),
    };

    match cache_ref.write().unwrap().container.edit_location(client, &config, &token, &sn_str, loc.as_deref()) {
        Ok(updated) => {
            Box::into_raw(Box::new(Box::into_raw(Box::new(updated))))
        },
        Err(e) => {
            eprintln!("[wc-api] cache_edit_container: {}", e);
            std::ptr::null_mut()
        }
    }
}

#[no_mangle]
pub extern "C" fn cache_dump_to_file( ptr: *mut *mut data::DataCache, filepath: *const c_char ) -> bool {
    if ptr.is_null() || filepath.is_null() {
        return false;
    }

    let cache_ref: &data::DataCache;
    unsafe{
        cache_ref = & **ptr;
    }

    let path = ffi_string::const_cchar_to_string(filepath);
    return cache_ref.dump_to_file(&path);
}

#[no_mangle]
pub extern "C" fn cache_load_from_file( ptr: *mut *mut data::DataCache, filepath: *const c_char ) -> bool {
    if ptr.is_null() || filepath.is_null() {
        return false;
    }

    let cache_ref: &data::DataCache;
    unsafe{
        cache_ref = & **ptr;
    }

    let path = ffi_string::const_cchar_to_string(filepath);
    return cache_ref.load_from_file(&path);
}

// ─── Sync hooks ─────────────────────────────────────────────

/// Check if incremental sync is needed (changelog has entries since last sync)
#[no_mangle]
pub extern "C" fn cache_check_sync_needed(ptr: *mut *mut data::DataCache) -> bool {
    if ptr.is_null() {
        return false;
    }
    let cache_ref: &data::DataCache;
    unsafe { cache_ref = & **ptr; }
    cache_ref.check_sync_needed()
}

/// Run incremental sync — fetches changelog entries since last sync and applies them
#[no_mangle]
pub extern "C" fn cache_sync_incremental(ptr: *mut *mut data::DataCache) -> bool {
    if ptr.is_null() {
        return false;
    }
    let cache_ref: &data::DataCache;
    unsafe { cache_ref = & **ptr; }
    cache_ref.sync_incremental()
}

/// Get the last sync time as Unix epoch seconds (u64), 0 if never synced
#[no_mangle]
pub extern "C" fn cache_get_last_sync_time(ptr: *mut *mut data::DataCache) -> u64 {
    if ptr.is_null() {
        return 0;
    }
    let cache_ref: &data::DataCache;
    unsafe { cache_ref = & **ptr; }
    cache_ref.get_last_sync_time() as u64
}

/* ────────────────────────────────────────────────────────────────────────────
 *  Stock History FFI
 * ──────────────────────────────────────────────────────────────────────────── */

/// Fetch the stock history for a part from the server.
/// Returns a PartStockHistory** on success, NULL on failure.
#[no_mangle]
pub extern "C" fn cache_get_stock_history(
    ptr: *mut *mut data::DataCache,
    ptype: *const c_char,
    ipn: u64,
) -> *mut *mut history::PartStockHistory {
    if ptr.is_null() || ptype.is_null() {
        return ptr::null_mut();
    }

    let cache_ref: &data::DataCache;
    unsafe { cache_ref = & **ptr; }

    let ptype_str = ffi_string::const_cchar_to_string(ptype);
    let client = cache_ref.client();
    let config = cache_ref.read().unwrap().config.clone();
    let token = match cache_ref.read().unwrap().token.clone() {
        Some(t) => t,
        None => return ptr::null_mut()
    };

    match api::part::get_stock_history(client, &config, &token, &ptype_str, ipn as i64) {
        Ok(h) => Box::into_raw(Box::new(Box::into_raw(Box::new(h)))),
        Err(e) => {
            eprintln!("[wc-api] cache_get_stock_history failed: {}", e);
            ptr::null_mut()
        }
    }
}

/// Free a PartStockHistory allocated by cache_get_stock_history.
#[no_mangle]
pub extern "C" fn free_stock_history( ptr: *mut *mut history::PartStockHistory ) -> bool {
    if ptr.is_null() {
        return false;
    }
    unsafe {
        let inner = Box::from_raw(ptr);
        if !(*inner).is_null() {
            let _ = Box::from_raw(*inner);
        }
    }
    true
}

/// Get the Part from a PartStockHistory.
/// The returned Part** is a new allocation that must be freed with free_part.
#[no_mangle]
pub extern "C" fn stock_history_get_part( ptr: *mut *mut history::PartStockHistory ) -> *mut *mut parts::Part {
    if ptr.is_null() {
        return ptr::null_mut();
    }
    unsafe {
        if (*ptr).is_null() {
            return ptr::null_mut();
        }
        let history_ref = &**ptr;
        Box::into_raw(Box::new(Box::into_raw(Box::new(history_ref.part.clone()))))
    }
}

/// Get the number of entries in a PartStockHistory.
#[no_mangle]
pub extern "C" fn stock_history_get_entry_count( ptr: *mut *mut history::PartStockHistory ) -> usize {
    if ptr.is_null() {
        return 0;
    }
    unsafe {
        if (*ptr).is_null() {
            return 0;
        }
        (**ptr).entries.len()
    }
}

/// Get a stock history entry by index.
/// The returned PartStockHistoryEntry** is a new allocation that must be freed with free_stock_history_entry.
#[no_mangle]
pub extern "C" fn stock_history_get_entry(
    ptr: *mut *mut history::PartStockHistory,
    index: usize,
) -> *mut *mut history::PartStockHistoryEntry {
    if ptr.is_null() {
        return ptr::null_mut();
    }
    unsafe {
        if (*ptr).is_null() {
            return ptr::null_mut();
        }
        let history_ref = &**ptr;
        if index >= history_ref.entries.len() {
            return ptr::null_mut();
        }
        Box::into_raw(Box::new(Box::into_raw(Box::new(history_ref.entries[index].clone()))))
    }
}

/// Free a PartStockHistoryEntry allocated by stock_history_get_entry.
#[no_mangle]
pub extern "C" fn free_stock_history_entry( ptr: *mut *mut history::PartStockHistoryEntry ) -> bool {
    if ptr.is_null() {
        return false;
    }
    unsafe {
        let inner = Box::from_raw(ptr);
        if !(*inner).is_null() {
            let _ = Box::from_raw(*inner);
        }
    }
    true
}

/// Get the sensor serial number from a stock history entry.
#[no_mangle]
pub extern "C" fn stock_history_entry_get_sensor_sn( ptr: *mut *mut history::PartStockHistoryEntry ) -> *mut *mut c_char {
    if ptr.is_null() {
        return ptr::null_mut();
    }
    unsafe {
        if (*ptr).is_null() {
            return ptr::null_mut();
        }
        ffi_string::string_to_cchar_ptr((**ptr).sensor_sn.clone())
    }
}

/// Get the quantity from a stock history entry.
#[no_mangle]
pub extern "C" fn stock_history_entry_get_quantity( ptr: *mut *mut history::PartStockHistoryEntry ) -> i64 {
    if ptr.is_null() {
        return 0;
    }
    unsafe {
        if (*ptr).is_null() {
            return 0;
        }
        (**ptr).quantity
    }
}

/// Get the timestamp (unix seconds) from a stock history entry.
#[no_mangle]
pub extern "C" fn stock_history_entry_get_timestamp( ptr: *mut *mut history::PartStockHistoryEntry ) -> i64 {
    if ptr.is_null() {
        return 0;
    }
    unsafe {
        if (*ptr).is_null() {
            return 0;
        }
        (**ptr).timestamp.timestamp()
    }
}

/// Get the part type from a stock history entry. Returns NULL if not set.
#[no_mangle]
pub extern "C" fn stock_history_entry_get_part_type( ptr: *mut *mut history::PartStockHistoryEntry ) -> *mut *mut c_char {
    if ptr.is_null() {
        return ptr::null_mut();
    }
    unsafe {
        if (*ptr).is_null() {
            return ptr::null_mut();
        }
        match &(**ptr).part_type {
            Some(pt) => ffi_string::string_to_cchar_ptr(pt.clone()),
            None => ptr::null_mut()
        }
    }
}

/// Get the part IPN from a stock history entry. Returns -1 if not set.
#[no_mangle]
pub extern "C" fn stock_history_entry_get_part_ipn( ptr: *mut *mut history::PartStockHistoryEntry ) -> i64 {
    if ptr.is_null() {
        return -1;
    }
    unsafe {
        if (*ptr).is_null() {
            return -1;
        }
        match (**ptr).part_ipn {
            Some(ipn) => ipn,
            None => -1
        }
    }
}


/* ── User Management FFI ────────────────────────────────────────────── */

#[no_mangle]
pub extern "C" fn cache_get_user( ptr: *mut *mut data::DataCache, username: *const c_char ) -> *mut *mut api::user::User {
    if ptr.is_null() || username.is_null() {
        return ptr::null_mut();
    }

    let cache_ref: &data::DataCache;
    unsafe {
        cache_ref = & **ptr;
    }

    if !cache_ref.check_login() {
        return ptr::null_mut();
    }

    let username_str = ffi_string::const_cchar_to_string(username);
    let client = cache_ref.client();
    let config = cache_ref.read().unwrap().config.clone();
    let token = match cache_ref.read().unwrap().token.clone() {
        Some(t) => t,
        None => return ptr::null_mut()
    };

    match api::user::get(client, &config, &token, &username_str) {
        Ok(user) => Box::into_raw(Box::new(Box::into_raw(Box::new(user)))),
        Err(_) => ptr::null_mut()
    }
}

#[no_mangle]
pub extern "C" fn cache_get_all_users( ptr: *mut *mut data::DataCache, users_out: *mut *mut *mut *mut api::user::User ) -> usize {
    if ptr.is_null() || users_out.is_null() {
        return 0;
    }

    let cache_ref: &data::DataCache;
    unsafe {
        cache_ref = & **ptr;
    }

    if !cache_ref.check_login() {
        return 0;
    }

    let client = cache_ref.client();
    let config = cache_ref.read().unwrap().config.clone();
    let token = match cache_ref.read().unwrap().token.clone() {
        Some(t) => t,
        None => return 0
    };

    match api::user::get_all(client, &config, &token) {
        Ok(users) => {
            let retval = ffi_string::vec_to_tptr::<api::user::User>(users);
            unsafe {
                *users_out = retval.0;
            }
            retval.1
        },
        Err(_) => 0
    }
}

#[no_mangle]
pub extern "C" fn cache_create_user(
    ptr: *mut *mut data::DataCache,
    username: *const c_char,
    email: *const c_char,
    first_name: *const c_char,
    last_name: *const c_char,
    passwd: *const c_char,
    role: i32,
) -> bool {
    if ptr.is_null() || username.is_null() || email.is_null() || first_name.is_null() || last_name.is_null() || passwd.is_null() {
        return false;
    }

    let cache_ref: &data::DataCache;
    unsafe {
        cache_ref = & **ptr;
    }

    if !cache_ref.check_login() {
        return false;
    }

    let user_role = match role {
        0 => api::user::UserRole::GuestRole,
        1 => api::user::UserRole::DefaultRole,
        2 => api::user::UserRole::AdminRole,
        _ => api::user::UserRole::DefaultRole,
    };

    let new_user = api::user::NewUser {
        username: ffi_string::const_cchar_to_string(username),
        email: ffi_string::const_cchar_to_string(email),
        first_name: ffi_string::const_cchar_to_string(first_name),
        last_name: ffi_string::const_cchar_to_string(last_name),
        passwd: ffi_string::const_cchar_to_string(passwd),
        role: user_role,
    };

    let client = cache_ref.client();
    let config = cache_ref.read().unwrap().config.clone();
    let token = match cache_ref.read().unwrap().token.clone() {
        Some(t) => t,
        None => return false
    };

    match api::user::new(client, &config, &token, &new_user) {
        Ok(_) => true,
        Err(_) => false
    }
}

#[no_mangle]
pub extern "C" fn cache_edit_user( ptr: *mut *mut data::DataCache, username: *const c_char, user: *mut *mut api::user::User ) -> bool {
    if ptr.is_null() || username.is_null() || user.is_null() {
        return false;
    }

    let cache_ref: &data::DataCache;
    unsafe {
        cache_ref = & **ptr;
    }

    if !cache_ref.check_login() {
        return false;
    }

    let username_str = ffi_string::const_cchar_to_string(username);
    let user_ref: &api::user::User;
    unsafe {
        if (*user).is_null() {
            return false;
        }
        user_ref = & **user;
    }

    let client = cache_ref.client();
    let config = cache_ref.read().unwrap().config.clone();
    let token = match cache_ref.read().unwrap().token.clone() {
        Some(t) => t,
        None => return false
    };

    match api::user::edit(client, &config, &token, &username_str, user_ref) {
        Ok(_) => true,
        Err(_) => false
    }
}

#[no_mangle]
pub extern "C" fn cache_update_user_role( ptr: *mut *mut data::DataCache, username: *const c_char, role: i32 ) -> bool {
    if ptr.is_null() || username.is_null() {
        return false;
    }

    let cache_ref: &data::DataCache;
    unsafe {
        cache_ref = & **ptr;
    }

    if !cache_ref.check_login() {
        return false;
    }

    let username_str = ffi_string::const_cchar_to_string(username);
    let client = cache_ref.client();
    let config = cache_ref.read().unwrap().config.clone();
    let token = match cache_ref.read().unwrap().token.clone() {
        Some(t) => t,
        None => return false
    };

    match api::user::update_role(client, &config, &token, &username_str, role) {
        Ok(_) => true,
        Err(_) => false
    }
}

#[no_mangle]
pub extern "C" fn cache_change_user_password( ptr: *mut *mut data::DataCache, username: *const c_char, old_pw: *const c_char, new_pw: *const c_char ) -> bool {
    if ptr.is_null() || username.is_null() || old_pw.is_null() || new_pw.is_null() {
        return false;
    }

    let cache_ref: &data::DataCache;
    unsafe {
        cache_ref = & **ptr;
    }

    if !cache_ref.check_login() {
        return false;
    }

    let username_str = ffi_string::const_cchar_to_string(username);
    let old_pw_str = ffi_string::const_cchar_to_string(old_pw);
    let new_pw_str = ffi_string::const_cchar_to_string(new_pw);

    let client = cache_ref.client();
    let config = cache_ref.read().unwrap().config.clone();
    let token = match cache_ref.read().unwrap().token.clone() {
        Some(t) => t,
        None => return false
    };

    match api::user::change_password(client, &config, &token, &username_str, &old_pw_str, &new_pw_str) {
        Ok(_) => true,
        Err(_) => false
    }
}

/* ────────────────────────────────────────────────────────────────────────────
 *  Production Orders FFI
 * ──────────────────────────────────────────────────────────────────────────── */

// ─── Order Sources ──────────────────────────────────────────

/// Read all order sources from the local cache.
#[no_mangle]
pub extern "C" fn cache_get_all_order_sources(
    ptr: *mut *mut data::DataCache,
    sources_out: *mut *mut *mut *mut production::OrderSource,
) -> usize {
    if ptr.is_null() || sources_out.is_null() {
        return 0;
    }

    let cache_ref: &data::DataCache;
    unsafe {
        cache_ref = & **ptr;
    }

    let sources = cache_ref.read().unwrap().production_sources.values();
    let retval = ffi_string::vec_to_tptr::<production::OrderSource>(sources);
    unsafe {
        *sources_out = retval.0;
    }
    retval.1
}

/// Read a single order source from the local cache; falls back to remote if not found.
#[no_mangle]
pub extern "C" fn cache_get_order_source(
    ptr: *mut *mut data::DataCache,
    name: *const c_char,
) -> *mut *mut production::OrderSource {
    if ptr.is_null() || name.is_null() {
        return ptr::null_mut();
    }

    let cache_ref: &data::DataCache;
    unsafe {
        cache_ref = & **ptr;
    }

    let name_str = ffi_string::const_cchar_to_string(name);

    // Try local cache first
    if let Some(src) = cache_ref.read().unwrap().production_sources.get_value(&name_str) {
        return Box::into_raw(Box::new(Box::into_raw(Box::new(src.clone()))));
    }

    // Fall back to remote
    if !cache_ref.check_login() {
        return ptr::null_mut();
    }
    let client = cache_ref.client();
    let config = cache_ref.read().unwrap().config.clone();
    let token = match cache_ref.read().unwrap().token.clone() {
        Some(t) => t,
        None => return ptr::null_mut()
    };

    if cache_ref.write().unwrap().production_sources.get_remote(client, &config, &token, &name_str) {
        if let Some(src) = cache_ref.read().unwrap().production_sources.get_value(&name_str) {
            return Box::into_raw(Box::new(Box::into_raw(Box::new(src.clone()))));
        }
    }
    ptr::null_mut()
}

/// Create an order source via the cache layer (updates local cache + remote).
#[no_mangle]
pub extern "C" fn cache_create_order_source(
    ptr: *mut *mut data::DataCache,
    name: *const c_char,
    contact_info: *const c_char,
) -> bool {
    if ptr.is_null() || name.is_null() {
        return false;
    }

    let cache_ref: &data::DataCache;
    unsafe {
        cache_ref = & **ptr;
    }

    if !cache_ref.check_login() {
        return false;
    }

    let name_str = ffi_string::const_cchar_to_string(name);

    let ci = if contact_info.is_null() {
        None
    } else {
        let ci_str = ffi_string::const_cchar_to_string(contact_info);
        if ci_str.is_empty() {
            None
        } else {
            match serde_json::from_str(&ci_str) {
                Ok(v) => Some(v),
                Err(_) => Some(serde_json::Value::String(ci_str)),
            }
        }
    };

    let src = production::OrderSource {
        name: name_str.clone(),
        contact_info: ci,
    };

    let client = cache_ref.client();
    let config = cache_ref.read().unwrap().config.clone();
    let token = match cache_ref.read().unwrap().token.clone() {
        Some(t) => t,
        None => return false
    };

    cache_ref.write().unwrap().production_sources.add_remote(client, &config, &token, &name_str, &src).is_some()
}

/// Delete an order source via the cache layer (updates local cache + remote).
#[no_mangle]
pub extern "C" fn cache_delete_order_source(
    ptr: *mut *mut data::DataCache,
    name: *const c_char,
) -> bool {
    if ptr.is_null() || name.is_null() {
        return false;
    }

    let cache_ref: &data::DataCache;
    unsafe {
        cache_ref = & **ptr;
    }

    if !cache_ref.check_login() {
        return false;
    }

    let name_str = ffi_string::const_cchar_to_string(name);
    let client = cache_ref.client();
    let config = cache_ref.read().unwrap().config.clone();
    let token = match cache_ref.read().unwrap().token.clone() {
        Some(t) => t,
        None => return false
    };

    cache_ref.write().unwrap().production_sources.rm_remote(client, &config, &token, &name_str)
}

/// Edit an order source via the server API and update local cache.
/// Returns the updated OrderSource or null on failure.
#[no_mangle]
pub extern "C" fn cache_edit_order_source(
    ptr: *mut *mut data::DataCache,
    name: *const c_char,
    new_name: *const c_char,
    contact_info: *const c_char,
) -> *mut *mut production::OrderSource {
    if ptr.is_null() || name.is_null() || new_name.is_null() {
        return std::ptr::null_mut();
    }

    let cache_ref: &data::DataCache;
    unsafe {
        if (*ptr).is_null() { return std::ptr::null_mut(); }
        cache_ref = & **ptr;
    }

    if !cache_ref.check_login() {
        return std::ptr::null_mut();
    }

    let name_str = ffi_string::const_cchar_to_string(name);
    let new_name_str = ffi_string::const_cchar_to_string(new_name);
    let ci = if !contact_info.is_null() {
        Some(serde_json::Value::String(ffi_string::const_cchar_to_string(contact_info)))
    } else {
        None
    };

    let client = cache_ref.client();
    let config = cache_ref.read().unwrap().config.clone();
    let token = match cache_ref.read().unwrap().token.clone() {
        Some(t) => t,
        None => return std::ptr::null_mut(),
    };

    let edit = production::NewOrderSource { name: new_name_str.clone(), contact_info: ci };
    match api::production::edit_source(client, &config, &token, &name_str, &edit) {
        Ok(updated) => {
            let mut cache = cache_ref.write().unwrap();
            if name_str != new_name_str {
                cache.production_sources.rm(&name_str);
                cache.production_sources.add(&new_name_str, &updated);
            } else {
                cache.production_sources.edit(&name_str, &updated);
            }
            drop(cache);
            Box::into_raw(Box::new(Box::into_raw(Box::new(updated))))
        },
        Err(e) => {
            eprintln!("[wc-api] cache_edit_order_source: {}", e);
            std::ptr::null_mut()
        }
    }
}

// ─── Distributors ───────────────────────────────────────────

/// Create a new distributor via the cache layer (updates local cache + remote).
#[no_mangle]
pub extern "C" fn cache_add_distributor(
    ptr: *mut *mut data::DataCache,
    name: *const c_char,
    plugin: *const c_char,
) -> bool {
    if ptr.is_null() || name.is_null() || plugin.is_null() {
        return false;
    }

    let cache_ref: &data::DataCache;
    unsafe {
        cache_ref = & **ptr;
    }

    if !cache_ref.check_login() {
        return false;
    }

    let name_str = ffi_string::const_cchar_to_string(name);
    let plugin_str = ffi_string::const_cchar_to_string(plugin);

    let dist = api::distributor::Distributor {
        id: 0,
        name: name_str.clone(),
        plugin: plugin_str,
        plugin_enabled: false,
        last_synced: None,
        part_types: Vec::new(),
    };

    let client = cache_ref.client();
    let config = cache_ref.read().unwrap().config.clone();
    let token = match cache_ref.read().unwrap().token.clone() {
        Some(t) => t,
        None => return false
    };

    cache_ref.write().unwrap().distributors.add_remote(client, &config, &token, &name_str, &dist).is_some()
}

/// Delete a distributor via the cache layer (updates local cache + remote).
#[no_mangle]
pub extern "C" fn cache_rm_distributor(
    ptr: *mut *mut data::DataCache,
    name: *const c_char,
) -> bool {
    if ptr.is_null() || name.is_null() {
        return false;
    }

    let cache_ref: &data::DataCache;
    unsafe {
        cache_ref = & **ptr;
    }

    if !cache_ref.check_login() {
        return false;
    }

    let name_str = ffi_string::const_cchar_to_string(name);
    let client = cache_ref.client();
    let config = cache_ref.read().unwrap().config.clone();
    let token = match cache_ref.read().unwrap().token.clone() {
        Some(t) => t,
        None => return false
    };

    cache_ref.write().unwrap().distributors.rm_remote(client, &config, &token, &name_str)
}

/// Edit a distributor via the server API and update local cache.
/// part_types: array of C strings (nullable if nptypes==0), nptypes: length.
/// plugin: nullable C string (NULL = don't change). plugin_enabled: -1 = don't change, 0 = false, 1 = true.
/// Returns the updated Distributor or null on failure.
#[no_mangle]
pub extern "C" fn cache_edit_distributor(
    ptr: *mut *mut data::DataCache,
    name: *const c_char,
    part_types: *const *const c_char,
    nptypes: usize,
    plugin: *const c_char,
    plugin_enabled: i32,
) -> *mut *mut api::distributor::Distributor {
    if ptr.is_null() || name.is_null() {
        return std::ptr::null_mut();
    }

    let cache_ref: &data::DataCache;
    unsafe {
        if (*ptr).is_null() { return std::ptr::null_mut(); }
        cache_ref = & **ptr;
    }

    if !cache_ref.check_login() {
        return std::ptr::null_mut();
    }

    let name_str = ffi_string::const_cchar_to_string(name);
    let client = cache_ref.client();
    let config = cache_ref.read().unwrap().config.clone();
    let token = match cache_ref.read().unwrap().token.clone() {
        Some(t) => t,
        None => return std::ptr::null_mut()
    };

    let dist_id = match cache_ref.read().unwrap().distributors.get_value(&name_str) {
        Some(d) => d.id,
        None => return std::ptr::null_mut()
    };

    let pt = if nptypes > 0 && !part_types.is_null() {
        let mut v = Vec::with_capacity(nptypes);
        for i in 0..nptypes {
            unsafe {
                let s = *part_types.add(i);
                if s.is_null() { return std::ptr::null_mut(); }
                v.push(ffi_string::const_cchar_to_string(s));
            }
        }
        Some(v)
    } else if nptypes == 0 && !part_types.is_null() {
        Some(vec![])
    } else {
        None
    };

    let pl = if !plugin.is_null() { Some(ffi_string::const_cchar_to_string(plugin)) } else { None };
    let pe = match plugin_enabled { 0 => Some(false), 1 => Some(true), _ => None };

    let edit = api::distributor::EditDistributor { part_types: pt, plugin: pl, plugin_enabled: pe };
    match api::distributor::edit(client, &config, &token, dist_id, &edit) {
        Ok(updated) => {
            cache_ref.write().unwrap().distributors.edit(&name_str, &updated);
            Box::into_raw(Box::new(Box::into_raw(Box::new(updated))))
        },
        Err(e) => {
            eprintln!("[wc-api] cache_edit_distributor: {}", e);
            std::ptr::null_mut()
        }
    }
}

/// Read all distributors from the local cache.
#[no_mangle]
pub extern "C" fn cache_get_all_distributors(
    ptr: *mut *mut data::DataCache,
    dists_out: *mut *mut *mut *mut api::distributor::Distributor,
) -> usize {
    if ptr.is_null() || dists_out.is_null() {
        return 0;
    }

    let cache_ref: &data::DataCache;
    unsafe {
        cache_ref = & **ptr;
    }

    let dists = cache_ref.read().unwrap().distributors.values();
    let retval = ffi_string::vec_to_tptr::<api::distributor::Distributor>(dists);
    unsafe {
        *dists_out = retval.0;
    }
    retval.1
}

/// Read a single distributor from the local cache by name.
#[no_mangle]
pub extern "C" fn cache_get_distributor(
    ptr: *mut *mut data::DataCache,
    name: *const c_char,
) -> *mut *mut api::distributor::Distributor {
    if ptr.is_null() || name.is_null() {
        return ptr::null_mut();
    }

    let cache_ref: &data::DataCache;
    unsafe {
        cache_ref = & **ptr;
    }

    let name_str = ffi_string::const_cchar_to_string(name);

    if let Some(dist) = cache_ref.read().unwrap().distributors.get_value(&name_str) {
        return Box::into_raw(Box::new(Box::into_raw(Box::new(dist.clone()))));
    }

    ptr::null_mut()
}

/// Get field mappings for a distributor (looks up id from cache, calls API).
#[no_mangle]
pub extern "C" fn cache_get_field_mappings(
    ptr: *mut *mut data::DataCache,
    dist_name: *const c_char,
    out: *mut *mut *mut *mut api::distributor::FieldMap,
) -> usize {
    if ptr.is_null() || dist_name.is_null() || out.is_null() {
        return 0;
    }

    let cache_ref: &data::DataCache;
    unsafe {
        cache_ref = & **ptr;
    }

    if !cache_ref.check_login() {
        return 0;
    }

    let name_str = ffi_string::const_cchar_to_string(dist_name);
    let dist_id = match cache_ref.read().unwrap().distributors.get_value(&name_str) {
        Some(d) => d.id,
        None => return 0,
    };

    let client = cache_ref.client();
    let config = cache_ref.read().unwrap().config.clone();
    let token = match cache_ref.read().unwrap().token.clone() {
        Some(t) => t,
        None => return 0,
    };

    match api::distributor::get_field_mappings(client, &config, &token, dist_id) {
        Ok(mappings) => {
            let retval = ffi_string::vec_to_tptr::<api::distributor::FieldMap>(mappings);
            unsafe { *out = retval.0; }
            retval.1
        },
        Err(_) => 0,
    }
}

/// Get field mappings for a distributor filtered by part type id.
#[no_mangle]
pub extern "C" fn cache_get_field_mappings_by_ptype(
    ptr: *mut *mut data::DataCache,
    dist_name: *const c_char,
    ptype_id: i32,
    out: *mut *mut *mut *mut api::distributor::FieldMap,
) -> usize {
    if ptr.is_null() || dist_name.is_null() || out.is_null() {
        return 0;
    }

    let cache_ref: &data::DataCache;
    unsafe {
        cache_ref = & **ptr;
    }

    if !cache_ref.check_login() {
        return 0;
    }

    let name_str = ffi_string::const_cchar_to_string(dist_name);
    let dist_id = match cache_ref.read().unwrap().distributors.get_value(&name_str) {
        Some(d) => d.id,
        None => return 0,
    };

    let client = cache_ref.client();
    let config = cache_ref.read().unwrap().config.clone();
    let token = match cache_ref.read().unwrap().token.clone() {
        Some(t) => t,
        None => return 0,
    };

    match api::distributor::get_field_mappings_by_ptype(client, &config, &token, dist_id, ptype_id) {
        Ok(mappings) => {
            let retval = ffi_string::vec_to_tptr::<api::distributor::FieldMap>(mappings);
            unsafe { *out = retval.0; }
            retval.1
        },
        Err(_) => 0,
    }
}

/// Create a single field mapping for a distributor.
#[no_mangle]
pub extern "C" fn cache_create_field_mapping(
    ptr: *mut *mut data::DataCache,
    dist_name: *const c_char,
    ptype: *const c_char,
    dist_field: *const c_char,
    wc_field: *const c_char,
) -> bool {
    if ptr.is_null() || dist_name.is_null() || ptype.is_null() || dist_field.is_null() || wc_field.is_null() {
        return false;
    }

    let cache_ref: &data::DataCache;
    unsafe {
        cache_ref = & **ptr;
    }

    if !cache_ref.check_login() {
        return false;
    }

    let name_str = ffi_string::const_cchar_to_string(dist_name);
    let dist_id = match cache_ref.read().unwrap().distributors.get_value(&name_str) {
        Some(d) => d.id,
        None => return false,
    };

    let mapping = api::distributor::NewFieldMap {
        ptype: ffi_string::const_cchar_to_string(ptype),
        dist_field_name: ffi_string::const_cchar_to_string(dist_field),
        wc_field_name: ffi_string::const_cchar_to_string(wc_field),
    };

    let client = cache_ref.client();
    let config = cache_ref.read().unwrap().config.clone();
    let token = match cache_ref.read().unwrap().token.clone() {
        Some(t) => t,
        None => return false,
    };

    match api::distributor::create_field_mappings(client, &config, &token, dist_id, &vec![mapping]) {
        Ok(_) => true,
        Err(e) => {
            eprintln!("[wc-api] cache_create_field_mapping: {}", e);
            false
        },
    }
}

/// Create multiple field mappings for a distributor (parallel arrays).
#[no_mangle]
pub extern "C" fn cache_create_field_mappings(
    ptr: *mut *mut data::DataCache,
    dist_name: *const c_char,
    ptypes: *const *const c_char,
    dist_fields: *const *const c_char,
    wc_fields: *const *const c_char,
    count: usize,
    out: *mut *mut *mut *mut api::distributor::FieldMap,
) -> usize {
    if ptr.is_null() || dist_name.is_null() || ptypes.is_null() || dist_fields.is_null() || wc_fields.is_null() || out.is_null() || count == 0 {
        return 0;
    }

    let cache_ref: &data::DataCache;
    unsafe {
        cache_ref = & **ptr;
    }

    if !cache_ref.check_login() {
        return 0;
    }

    let name_str = ffi_string::const_cchar_to_string(dist_name);
    let dist_id = match cache_ref.read().unwrap().distributors.get_value(&name_str) {
        Some(d) => d.id,
        None => return 0,
    };

    let mut mappings = Vec::with_capacity(count);
    for i in 0..count {
        unsafe {
            mappings.push(api::distributor::NewFieldMap {
                ptype: ffi_string::const_cchar_to_string(*ptypes.add(i)),
                dist_field_name: ffi_string::const_cchar_to_string(*dist_fields.add(i)),
                wc_field_name: ffi_string::const_cchar_to_string(*wc_fields.add(i)),
            });
        }
    }

    let client = cache_ref.client();
    let config = cache_ref.read().unwrap().config.clone();
    let token = match cache_ref.read().unwrap().token.clone() {
        Some(t) => t,
        None => return 0,
    };

    match api::distributor::create_field_mappings(client, &config, &token, dist_id, &mappings) {
        Ok(created) => {
            let retval = ffi_string::vec_to_tptr::<api::distributor::FieldMap>(created);
            unsafe { *out = retval.0; }
            retval.1
        },
        Err(_) => 0,
    }
}

/// Delete a field mapping for a distributor.
#[no_mangle]
pub extern "C" fn cache_delete_field_mapping(
    ptr: *mut *mut data::DataCache,
    dist_name: *const c_char,
    ptype: *const c_char,
    dist_field: *const c_char,
) -> bool {
    if ptr.is_null() || dist_name.is_null() || ptype.is_null() || dist_field.is_null() {
        return false;
    }

    let cache_ref: &data::DataCache;
    unsafe {
        cache_ref = & **ptr;
    }

    if !cache_ref.check_login() {
        return false;
    }

    let name_str = ffi_string::const_cchar_to_string(dist_name);
    let dist_id = match cache_ref.read().unwrap().distributors.get_value(&name_str) {
        Some(d) => d.id,
        None => return false,
    };

    let ptype_str = ffi_string::const_cchar_to_string(ptype);
    let dist_field_str = ffi_string::const_cchar_to_string(dist_field);

    let client = cache_ref.client();
    let config = cache_ref.read().unwrap().config.clone();
    let token = match cache_ref.read().unwrap().token.clone() {
        Some(t) => t,
        None => return false,
    };

    api::distributor::delete_field_mapping(client, &config, &token, dist_id, &ptype_str, &dist_field_str).is_ok()
}

/// Edit a field mapping for a distributor.
/// Returns the updated FieldMap or null on failure.
#[no_mangle]
pub extern "C" fn cache_edit_field_mapping(
    ptr: *mut *mut data::DataCache,
    dist_name: *const c_char,
    ptype: *const c_char,
    dist_field: *const c_char,
    wc_field: *const c_char,
) -> *mut *mut api::distributor::FieldMap {
    if ptr.is_null() || dist_name.is_null() || ptype.is_null() || dist_field.is_null() || wc_field.is_null() {
        return std::ptr::null_mut();
    }

    let cache_ref: &data::DataCache;
    unsafe {
        if (*ptr).is_null() { return std::ptr::null_mut(); }
        cache_ref = & **ptr;
    }

    if !cache_ref.check_login() {
        return std::ptr::null_mut();
    }

    let name_str = ffi_string::const_cchar_to_string(dist_name);
    let dist_id = match cache_ref.read().unwrap().distributors.get_value(&name_str) {
        Some(d) => d.id,
        None => return std::ptr::null_mut(),
    };

    let client = cache_ref.client();
    let config = cache_ref.read().unwrap().config.clone();
    let token = match cache_ref.read().unwrap().token.clone() {
        Some(t) => t,
        None => return std::ptr::null_mut(),
    };

    let edit = api::distributor::EditFieldMappingRequest {
        ptype: ffi_string::const_cchar_to_string(ptype),
        dist_field_name: ffi_string::const_cchar_to_string(dist_field),
        wc_field_name: ffi_string::const_cchar_to_string(wc_field),
    };

    match api::distributor::edit_field_mapping(client, &config, &token, dist_id, &edit) {
        Ok(fm) => Box::into_raw(Box::new(Box::into_raw(Box::new(fm)))),
        Err(e) => {
            eprintln!("[wc-api] cache_edit_field_mapping: {}", e);
            std::ptr::null_mut()
        }
    }
}

/// Discover fields for a distributor.
#[no_mangle]
pub extern "C" fn cache_discover_fields(
    ptr: *mut *mut data::DataCache,
    dist_name: *const c_char,
    out: *mut *mut *mut *mut api::distributor::DiscoveryResult,
) -> usize {
    if ptr.is_null() || dist_name.is_null() || out.is_null() {
        return 0;
    }

    let cache_ref: &data::DataCache;
    unsafe {
        cache_ref = & **ptr;
    }

    if !cache_ref.check_login() {
        return 0;
    }

    let name_str = ffi_string::const_cchar_to_string(dist_name);
    let dist_id = match cache_ref.read().unwrap().distributors.get_value(&name_str) {
        Some(d) => d.id,
        None => return 0,
    };

    let client = cache_ref.client();
    let config = cache_ref.read().unwrap().config.clone();
    let token = match cache_ref.read().unwrap().token.clone() {
        Some(t) => t,
        None => return 0,
    };

    match api::distributor::discover_fields(client, &config, &token, dist_id) {
        Ok(results) => {
            let retval = ffi_string::vec_to_tptr::<api::distributor::DiscoveryResult>(results);
            unsafe { *out = retval.0; }
            retval.1
        },
        Err(e) => {
            eprintln!("[wc-api] cache_discover_fields: {}", e);
            0
        },
    }
}

/// Trigger sync for a distributor.
#[no_mangle]
pub extern "C" fn cache_trigger_sync(
    ptr: *mut *mut data::DataCache,
    dist_name: *const c_char,
) -> bool {
    if ptr.is_null() || dist_name.is_null() {
        return false;
    }

    let cache_ref: &data::DataCache;
    unsafe {
        cache_ref = & **ptr;
    }

    if !cache_ref.check_login() {
        return false;
    }

    let name_str = ffi_string::const_cchar_to_string(dist_name);
    let dist_id = match cache_ref.read().unwrap().distributors.get_value(&name_str) {
        Some(d) => d.id,
        None => return false,
    };

    let client = cache_ref.client();
    let config = cache_ref.read().unwrap().config.clone();
    let token = match cache_ref.read().unwrap().token.clone() {
        Some(t) => t,
        None => return false,
    };

    api::distributor::trigger_sync(client, &config, &token, dist_id).is_ok()
}

// ─── Production Orders ──────────────────────────────────────

/// Read all production orders from the local cache.
#[no_mangle]
pub extern "C" fn cache_get_all_orders(
    ptr: *mut *mut data::DataCache,
    orders_out: *mut *mut *mut *mut production::ProductionOrder,
) -> usize {
    if ptr.is_null() || orders_out.is_null() {
        return 0;
    }

    let cache_ref: &data::DataCache;
    unsafe {
        cache_ref = & **ptr;
    }

    let orders = cache_ref.read().unwrap().production_orders.values();
    let retval = ffi_string::vec_to_tptr::<production::ProductionOrder>(orders);
    unsafe {
        *orders_out = retval.0;
    }
    retval.1
}

/// Read a single order from the local cache; falls back to remote if not found.
#[no_mangle]
pub extern "C" fn cache_get_order(
    ptr: *mut *mut data::DataCache,
    id: i32,
) -> *mut *mut production::ProductionOrder {
    if ptr.is_null() {
        return ptr::null_mut();
    }

    let cache_ref: &data::DataCache;
    unsafe {
        cache_ref = & **ptr;
    }

    // Try local cache first
    if let Some(order) = cache_ref.read().unwrap().production_orders.get_value(&id) {
        return Box::into_raw(Box::new(Box::into_raw(Box::new(order.clone()))));
    }

    // Fall back to remote
    if !cache_ref.check_login() {
        return ptr::null_mut();
    }
    let client = cache_ref.client();
    let config = cache_ref.read().unwrap().config.clone();
    let token = match cache_ref.read().unwrap().token.clone() {
        Some(t) => t,
        None => return ptr::null_mut()
    };

    if cache_ref.write().unwrap().production_orders.get_remote(client, &config, &token, &id) {
        if let Some(order) = cache_ref.read().unwrap().production_orders.get_value(&id) {
            return Box::into_raw(Box::new(Box::into_raw(Box::new(order.clone()))));
        }
    }
    ptr::null_mut()
}

/// Create an order via the cache layer (updates local cache + remote).
#[no_mangle]
pub extern "C" fn cache_create_order(
    ptr: *mut *mut data::DataCache,
    requestor: *const c_char,
    mpns: *const *const c_char,
    versions: *const *const c_char,
    quantities: *const i32,
    nlines: usize,
) -> bool {
    if ptr.is_null() || requestor.is_null() {
        return false;
    }
    if nlines > 0 && (mpns.is_null() || versions.is_null() || quantities.is_null()) {
        return false;
    }

    let cache_ref: &data::DataCache;
    unsafe {
        cache_ref = & **ptr;
    }

    if !cache_ref.check_login() {
        return false;
    }

    let requestor_str = ffi_string::const_cchar_to_string(requestor);

    let mut lines = Vec::with_capacity(nlines);
    for i in 0..nlines {
        unsafe {
            let mpn_ptr = *mpns.add(i);
            let ver_ptr = *versions.add(i);
            if mpn_ptr.is_null() || ver_ptr.is_null() {
                return false;
            }
            lines.push(production::OrderLine {
                project_mpn: ffi_string::const_cchar_to_string(mpn_ptr),
                project_version: ffi_string::const_cchar_to_string(ver_ptr),
                q_ordered: *quantities.add(i),
                q_completed: 0,
            });
        }
    }

    // Build a temporary ProductionOrder for add_remote (id=0 signals new)
    let temp_order = production::ProductionOrder {
        id: 0,
        requestor: requestor_str,
        status: production::ProductionStatus::Draft,
        lines,
        time_created: chrono::Utc::now(),
        time_completed: None,
    };

    let client = cache_ref.client();
    let config = cache_ref.read().unwrap().config.clone();
    let token = match cache_ref.read().unwrap().token.clone() {
        Some(t) => t,
        None => return false
    };

    cache_ref.write().unwrap().production_orders.add_remote(client, &config, &token, &0, &temp_order).is_some()
}

/// Update order status via the cache layer (updates local cache + remote).
#[no_mangle]
pub extern "C" fn cache_update_order_status(
    ptr: *mut *mut data::DataCache,
    id: i32,
    status: i32,
) -> bool {
    if ptr.is_null() {
        return false;
    }

    let cache_ref: &data::DataCache;
    unsafe {
        cache_ref = & **ptr;
    }

    if !cache_ref.check_login() {
        return false;
    }

    let ps = match status {
        0 => production::ProductionStatus::Draft,
        1 => production::ProductionStatus::Pending,
        2 => production::ProductionStatus::Confirmed,
        3 => production::ProductionStatus::InProgress,
        4 => production::ProductionStatus::Completed,
        5 => production::ProductionStatus::Cancelled,
        _ => return false,
    };

    let client = cache_ref.client();
    let config = cache_ref.read().unwrap().config.clone();
    let token = match cache_ref.read().unwrap().token.clone() {
        Some(t) => t,
        None => return false
    };

    // Update remote first; only update local cache on success
    let status_update = production::StatusUpdate { status: ps.clone() };
    match api::production::update_order_status(client, &config, &token, id, &status_update) {
        Ok(updated_order) => {
            cache_ref.write().unwrap().production_orders.edit(&id, &updated_order);
            // On Confirmed, produced items were auto-created on the server — refresh cache
            // On Cancelled, pending produced items were deleted on the server — refresh cache
            if ps == production::ProductionStatus::Confirmed || ps == production::ProductionStatus::Cancelled {
                cache_ref.write().unwrap().produced_projects.import_remote(client, &config, &token);
            }
            true
        }
        Err(_) => false
    }
}

/// Delete an order via the cache layer (updates local cache + remote).
#[no_mangle]
pub extern "C" fn cache_delete_order(
    ptr: *mut *mut data::DataCache,
    id: i32,
) -> bool {
    if ptr.is_null() {
        return false;
    }

    let cache_ref: &data::DataCache;
    unsafe {
        cache_ref = & **ptr;
    }

    if !cache_ref.check_login() {
        return false;
    }

    let client = cache_ref.client();
    let config = cache_ref.read().unwrap().config.clone();
    let token = match cache_ref.read().unwrap().token.clone() {
        Some(t) => t,
        None => return false
    };

    cache_ref.write().unwrap().production_orders.rm_remote(client, &config, &token, &id)
}

// ─── Produced Projects ──────────────────────────────────────

/// Get all produced projects — no local cache exists for these, so this hits the API.
#[no_mangle]
pub extern "C" fn cache_get_all_produced(
    ptr: *mut *mut data::DataCache,
    produced_out: *mut *mut *mut *mut production::ProducedProject,
) -> usize {
    if ptr.is_null() || produced_out.is_null() {
        return 0;
    }

    let cache_ref: &data::DataCache;
    unsafe {
        cache_ref = & **ptr;
    }

    if !cache_ref.check_login() {
        return 0;
    }

    let produced = cache_ref.read().unwrap().produced_projects.values();
    let retval = ffi_string::vec_to_tptr::<production::ProducedProject>(produced);
    unsafe {
        *produced_out = retval.0;
    }
    retval.1
}

/// Get produced projects filtered by project MPN and version from the local cache.
#[no_mangle]
pub extern "C" fn cache_get_produced_for_project(
    ptr: *mut *mut data::DataCache,
    project_mpn: *const c_char,
    project_version: *const c_char,
    produced_out: *mut *mut *mut *mut production::ProducedProject,
) -> usize {
    if ptr.is_null() || project_mpn.is_null() || project_version.is_null() || produced_out.is_null() {
        return 0;
    }

    let cache_ref: &data::DataCache;
    unsafe {
        cache_ref = & **ptr;
    }

    if !cache_ref.check_login() {
        return 0;
    }

    let mpn_str = ffi_string::const_cchar_to_string(project_mpn);
    let ver_str = ffi_string::const_cchar_to_string(project_version);

    let all = cache_ref.read().unwrap().produced_projects.values();
    let filtered: Vec<production::ProducedProject> = all.into_iter()
        .filter(|p| p.project_mpn == mpn_str && p.project_version == ver_str)
        .collect();

    let retval = ffi_string::vec_to_tptr::<production::ProducedProject>(filtered);
    unsafe {
        *produced_out = retval.0;
    }
    retval.1
}

/// Produced items are now auto-created when an order transitions to Confirmed.
/// This function is kept as a stub to avoid C++ build breakage.
#[no_mangle]
pub extern "C" fn cache_create_produced(
    _ptr: *mut *mut data::DataCache,
    _project_mpn: *const c_char,
    _project_version: *const c_char,
    _order_id: i32,
) -> bool {
    eprintln!("[wc-api] cache_create_produced: no-op — produced items are auto-created on Confirmed");
    false
}

/// Mark a produced project as completed. Server sets time_completed = NOW().
#[no_mangle]
pub extern "C" fn cache_produced_complete(
    ptr: *mut *mut data::DataCache,
    id: i32,
) -> bool {
    if ptr.is_null() {
        return false;
    }

    let cache_ref: &data::DataCache;
    unsafe {
        cache_ref = & **ptr;
    }

    if !cache_ref.check_login() {
        return false;
    }

    let client = cache_ref.client();
    let config = cache_ref.read().unwrap().config.clone();
    let token = match cache_ref.read().unwrap().token.clone() {
        Some(t) => t,
        None => return false
    };

    let result = cache_ref.write().unwrap().produced_projects.edit_remote(client, &config, &token, &id);
    if result {
        // Refresh the produced item and its order — status may have auto-transitioned
        let order_id = cache_ref.read().unwrap().produced_projects.get_value(&id)
            .map(|p| p.order_id);
        if let Some(oid) = order_id {
            cache_ref.write().unwrap().production_orders.update_local(client, &config, &token, &oid);
        }
        cache_ref.write().unwrap().produced_projects.update_local(client, &config, &token, &id);
    }
    result
}

/// Search parts by MPN across all part types.
/// Returns a vector of matching parts via out-param, count as return value.
#[no_mangle]
pub extern "C" fn cache_search_parts_by_mpn(
    ptr: *mut *mut data::DataCache,
    mpn: *const c_char,
    parts_out: *mut *mut *mut *mut parts::Part,
) -> usize {
    if ptr.is_null() || mpn.is_null() || parts_out.is_null() {
        return 0;
    }

    let cache_ref: &data::DataCache;
    unsafe {
        cache_ref = & **ptr;
    }

    if !cache_ref.check_login() {
        return 0;
    }

    let mpn_str = ffi_string::const_cchar_to_string(mpn);
    let client = cache_ref.client();
    let config = cache_ref.read().unwrap().config.clone();
    let token = match cache_ref.read().unwrap().token.clone() {
        Some(t) => t,
        None => return 0
    };

    match api::part::search_by_mpn(client, &config, &token, &mpn_str) {
        Ok(found) => {
            let retval = ffi_string::vec_to_tptr::<parts::Part>(found);
            unsafe {
                *parts_out = retval.0;
            }
            retval.1
        },
        Err(_) => 0,
    }
}

/// Get the status of a production order.
/// Returns the status as an i32 (0=Draft..5=Cancelled), -1 on error.
#[no_mangle]
pub extern "C" fn cache_get_order_status(
    ptr: *mut *mut data::DataCache,
    id: i32,
) -> i32 {
    if ptr.is_null() {
        return -1;
    }

    let cache_ref: &data::DataCache;
    unsafe {
        cache_ref = & **ptr;
    }

    if !cache_ref.check_login() {
        return -1;
    }

    let client = cache_ref.client();
    let config = cache_ref.read().unwrap().config.clone();
    let token = match cache_ref.read().unwrap().token.clone() {
        Some(t) => t,
        None => return -1
    };

    match api::production::get_order_status(client, &config, &token, id) {
        Ok(resp) => match resp.status {
            production::ProductionStatus::Draft => 0,
            production::ProductionStatus::Pending => 1,
            production::ProductionStatus::Confirmed => 2,
            production::ProductionStatus::InProgress => 3,
            production::ProductionStatus::Completed => 4,
            production::ProductionStatus::Cancelled => 5,
        },
        Err(_) => -1,
    }
}

/// Get orphaned produced projects (completed items on cancelled orders).
/// Returns a vector via out-param, count as return value.
#[no_mangle]
pub extern "C" fn cache_get_orphaned_produced(
    ptr: *mut *mut data::DataCache,
    produced_out: *mut *mut *mut *mut production::ProducedProject,
) -> usize {
    if ptr.is_null() || produced_out.is_null() {
        return 0;
    }

    let cache_ref: &data::DataCache;
    unsafe {
        cache_ref = & **ptr;
    }

    if !cache_ref.check_login() {
        return 0;
    }

    let client = cache_ref.client();
    let config = cache_ref.read().unwrap().config.clone();
    let token = match cache_ref.read().unwrap().token.clone() {
        Some(t) => t,
        None => return 0
    };

    match api::production::get_orphaned_produced(client, &config, &token) {
        Ok(orphaned) => {
            let retval = ffi_string::vec_to_tptr::<production::ProducedProject>(orphaned);
            unsafe {
                *produced_out = retval.0;
            }
            retval.1
        },
        Err(_) => 0,
    }
}

/// Reassign a completed produced project to a different order.
/// Returns true on success, false on failure.
#[no_mangle]
pub extern "C" fn cache_reassign_produced(
    ptr: *mut *mut data::DataCache,
    id: i32,
    new_order_id: i32,
) -> bool {
    if ptr.is_null() {
        return false;
    }

    let cache_ref: &data::DataCache;
    unsafe {
        cache_ref = & **ptr;
    }

    if !cache_ref.check_login() {
        return false;
    }

    let client = cache_ref.client();
    let config = cache_ref.read().unwrap().config.clone();
    let token = match cache_ref.read().unwrap().token.clone() {
        Some(t) => t,
        None => return false
    };

    match api::production::reassign_produced(client, &config, &token, id, new_order_id) {
        Ok(updated) => {
            // Update both the old and new order caches, plus the produced item
            let old_order_id = cache_ref.read().unwrap().produced_projects.get_value(&id)
                .map(|p| p.order_id);
            cache_ref.write().unwrap().produced_projects.add(&updated.id, &updated);
            if let Some(oid) = old_order_id {
                cache_ref.write().unwrap().production_orders.update_local(client, &config, &token, &oid);
            }
            cache_ref.write().unwrap().production_orders.update_local(client, &config, &token, &new_order_id);
            true
        },
        Err(_) => false,
    }
}

/// Update production order lines (Draft orders only).
/// Returns true on success, false on failure.
#[no_mangle]
pub extern "C" fn cache_update_order_lines(
    ptr: *mut *mut data::DataCache,
    id: i32,
    lines_json: *const c_char,
) -> bool {
    if ptr.is_null() || lines_json.is_null() {
        return false;
    }

    let cache_ref: &data::DataCache;
    unsafe {
        cache_ref = & **ptr;
    }

    if !cache_ref.check_login() {
        return false;
    }

    let json_str = ffi_string::const_cchar_to_string(lines_json);
    let update: production::LinesUpdate = match serde_json::from_str(&json_str) {
        Ok(v) => v,
        Err(_) => return false,
    };

    let client = cache_ref.client();
    let config = cache_ref.read().unwrap().config.clone();
    let token = match cache_ref.read().unwrap().token.clone() {
        Some(t) => t,
        None => return false
    };

    match api::production::update_order_lines(client, &config, &token, id, &update) {
        Ok(updated_order) => {
            cache_ref.write().unwrap().production_orders.add(&updated_order.id, &updated_order);
            true
        },
        Err(_) => false,
    }
}

/* ────────────────────────────────────────────────────────────────────────────
 *  Batch "get many" FFI
 * ──────────────────────────────────────────────────────────────────────────── */

/// FFI-safe composite key for part batch lookups: (ptype, ipn).
#[repr(C)]
pub struct PartIdFfi {
    pub ptype: *const c_char,
    pub ipn: i64,
}

/// FFI-safe composite key for version batch lookups: (ipn, version).
#[repr(C)]
pub struct VersionIdFfi {
    pub ipn: i32,
    pub version: *const c_char,
}

#[no_mangle]
pub extern "C" fn free_i32_vec( ptr: *mut i32, len: usize ) -> bool {
    if ptr.is_null() {
        return false;
    }
    unsafe {
        let _ = Vec::from_raw_parts(ptr, len, len);
    }
    return true;
}

#[no_mangle]
pub extern "C" fn free_part_id_vec( ptr: *mut PartIdFfi, len: usize ) -> bool {
    if ptr.is_null() {
        return false;
    }
    unsafe {
        let vec = Vec::from_raw_parts(ptr, len, len);
        for item in vec {
            if !item.ptype.is_null() {
                let _ = std::ffi::CString::from_raw(item.ptype as *mut c_char);
            }
        }
    }
    return true;
}

#[no_mangle]
pub extern "C" fn free_version_id_vec( ptr: *mut VersionIdFfi, len: usize ) -> bool {
    if ptr.is_null() {
        return false;
    }
    unsafe {
        let vec = Vec::from_raw_parts(ptr, len, len);
        for item in vec {
            if !item.version.is_null() {
                let _ = std::ffi::CString::from_raw(item.version as *mut c_char);
            }
        }
    }
    return true;
}

/// Batch-fetch parts by (ptype, ipn) pairs.
/// Returns found count. Found items in `found_out` (T***), missing keys in `missing_out`.
#[no_mangle]
pub extern "C" fn cache_get_many_parts(
    ptr: *mut *mut data::DataCache,
    ids: *const PartIdFfi, ids_len: usize,
    found_out: *mut *mut *mut *mut parts::Part,
    missing_out: *mut *mut PartIdFfi, missing_len: *mut usize,
) -> usize {
    if ptr.is_null() || ids.is_null() || found_out.is_null() || missing_out.is_null() || missing_len.is_null() {
        return 0;
    }

    let cache_ref: &data::DataCache;
    unsafe { cache_ref = & **ptr; }

    let rust_ids: Vec<(String, i64)> = unsafe {
        (0..ids_len).map(|i| {
            let id = &*ids.add(i);
            (ffi_string::const_cchar_to_string(id.ptype), id.ipn)
        }).collect()
    };

    match cache_ref.get_many_parts(&rust_ids) {
        Ok(resp) => {
            let found_count = resp.found.len();
            let retval = ffi_string::vec_to_tptr::<parts::Part>(resp.found);
            unsafe { *found_out = retval.0; }

            let mut missing_vec: Vec<PartIdFfi> = resp.missing.iter().map(|(ptype, ipn)| {
                PartIdFfi {
                    ptype: ffi_string::string_to_cchar(ptype.clone()),
                    ipn: *ipn,
                }
            }).collect();
            missing_vec.shrink_to_fit();
            let m_ptr = missing_vec.as_mut_ptr();
            let m_len = missing_vec.len();
            std::mem::forget(missing_vec);
            unsafe {
                *missing_out = m_ptr;
                *missing_len = m_len;
            }

            found_count
        },
        Err(_) => 0
    }
}

/// Batch-fetch projects by IPN.
#[no_mangle]
pub extern "C" fn cache_get_many_prjs(
    ptr: *mut *mut data::DataCache,
    ipns: *const i32, ipns_len: usize,
    found_out: *mut *mut *mut *mut prjs::Prj,
    missing_out: *mut *mut i32, missing_len: *mut usize,
) -> usize {
    if ptr.is_null() || ipns.is_null() || found_out.is_null() || missing_out.is_null() || missing_len.is_null() {
        return 0;
    }

    let cache_ref: &data::DataCache;
    unsafe { cache_ref = & **ptr; }

    let rust_ids: Vec<i32> = unsafe {
        std::slice::from_raw_parts(ipns, ipns_len).to_vec()
    };

    match cache_ref.get_many_prjs(&rust_ids) {
        Ok(resp) => {
            let found_count = resp.found.len();
            let retval = ffi_string::vec_to_tptr::<prjs::Prj>(resp.found);
            unsafe { *found_out = retval.0; }

            let mut missing_vec = resp.missing;
            missing_vec.shrink_to_fit();
            let m_ptr = missing_vec.as_mut_ptr();
            let m_len = missing_vec.len();
            std::mem::forget(missing_vec);
            unsafe {
                *missing_out = m_ptr;
                *missing_len = m_len;
            }

            found_count
        },
        Err(_) => 0
    }
}

/// Batch-fetch project versions by (ipn, version) pairs.
#[no_mangle]
pub extern "C" fn cache_get_many_prj_versions(
    ptr: *mut *mut data::DataCache,
    ids: *const VersionIdFfi, ids_len: usize,
    found_out: *mut *mut *mut *mut prjs::PrjVersion,
    missing_out: *mut *mut VersionIdFfi, missing_len: *mut usize,
) -> usize {
    if ptr.is_null() || ids.is_null() || found_out.is_null() || missing_out.is_null() || missing_len.is_null() {
        return 0;
    }

    let cache_ref: &data::DataCache;
    unsafe { cache_ref = & **ptr; }

    let rust_ids: Vec<(i32, String)> = unsafe {
        (0..ids_len).map(|i| {
            let id = &*ids.add(i);
            (id.ipn, ffi_string::const_cchar_to_string(id.version))
        }).collect()
    };

    match cache_ref.get_many_prj_versions(&rust_ids) {
        Ok(resp) => {
            let found_count = resp.found.len();
            let retval = ffi_string::vec_to_tptr::<prjs::PrjVersion>(resp.found);
            unsafe { *found_out = retval.0; }

            let mut missing_vec: Vec<VersionIdFfi> = resp.missing.iter().map(|(ipn, ver)| {
                VersionIdFfi {
                    ipn: *ipn,
                    version: ffi_string::string_to_cchar(ver.clone()),
                }
            }).collect();
            missing_vec.shrink_to_fit();
            let m_ptr = missing_vec.as_mut_ptr();
            let m_len = missing_vec.len();
            std::mem::forget(missing_vec);
            unsafe {
                *missing_out = m_ptr;
                *missing_len = m_len;
            }

            found_count
        },
        Err(_) => 0
    }
}

/// Batch-fetch BOMs by IPN.
#[no_mangle]
pub extern "C" fn cache_get_many_boms(
    ptr: *mut *mut data::DataCache,
    ipns: *const i32, ipns_len: usize,
    found_out: *mut *mut *mut *mut boms::Bom,
    missing_out: *mut *mut i32, missing_len: *mut usize,
) -> usize {
    if ptr.is_null() || ipns.is_null() || found_out.is_null() || missing_out.is_null() || missing_len.is_null() {
        return 0;
    }

    let cache_ref: &data::DataCache;
    unsafe { cache_ref = & **ptr; }

    let rust_ids: Vec<i32> = unsafe {
        std::slice::from_raw_parts(ipns, ipns_len).to_vec()
    };

    match cache_ref.get_many_boms(&rust_ids) {
        Ok(resp) => {
            let found_count = resp.found.len();
            let retval = ffi_string::vec_to_tptr::<boms::Bom>(resp.found);
            unsafe { *found_out = retval.0; }

            let mut missing_vec = resp.missing;
            missing_vec.shrink_to_fit();
            let m_ptr = missing_vec.as_mut_ptr();
            let m_len = missing_vec.len();
            std::mem::forget(missing_vec);
            unsafe {
                *missing_out = m_ptr;
                *missing_len = m_len;
            }

            found_count
        },
        Err(_) => 0
    }
}

/// Batch-fetch BOM versions by (ipn, version) pairs.
#[no_mangle]
pub extern "C" fn cache_get_many_bom_versions(
    ptr: *mut *mut data::DataCache,
    ids: *const VersionIdFfi, ids_len: usize,
    found_out: *mut *mut *mut *mut boms::BomVersion,
    missing_out: *mut *mut VersionIdFfi, missing_len: *mut usize,
) -> usize {
    if ptr.is_null() || ids.is_null() || found_out.is_null() || missing_out.is_null() || missing_len.is_null() {
        return 0;
    }

    let cache_ref: &data::DataCache;
    unsafe { cache_ref = & **ptr; }

    let rust_ids: Vec<(i32, String)> = unsafe {
        (0..ids_len).map(|i| {
            let id = &*ids.add(i);
            (id.ipn, ffi_string::const_cchar_to_string(id.version))
        }).collect()
    };

    match cache_ref.get_many_bom_versions(&rust_ids) {
        Ok(resp) => {
            let found_count = resp.found.len();
            let retval = ffi_string::vec_to_tptr::<boms::BomVersion>(resp.found);
            unsafe { *found_out = retval.0; }

            let mut missing_vec: Vec<VersionIdFfi> = resp.missing.iter().map(|(ipn, ver)| {
                VersionIdFfi {
                    ipn: *ipn,
                    version: ffi_string::string_to_cchar(ver.clone()),
                }
            }).collect();
            missing_vec.shrink_to_fit();
            let m_ptr = missing_vec.as_mut_ptr();
            let m_len = missing_vec.len();
            std::mem::forget(missing_vec);
            unsafe {
                *missing_out = m_ptr;
                *missing_len = m_len;
            }

            found_count
        },
        Err(_) => 0
    }
}

/// Batch-fetch containers by serial number.
#[no_mangle]
pub extern "C" fn cache_get_many_containers(
    ptr: *mut *mut data::DataCache,
    sns: *const *const c_char, sns_len: usize,
    found_out: *mut *mut *mut *mut containers::Container,
    missing_out: *mut *mut *mut c_char, missing_len: *mut usize,
) -> usize {
    if ptr.is_null() || sns.is_null() || found_out.is_null() || missing_out.is_null() || missing_len.is_null() {
        return 0;
    }

    let cache_ref: &data::DataCache;
    unsafe { cache_ref = & **ptr; }

    let rust_sns: Vec<String> = unsafe {
        (0..sns_len).map(|i| ffi_string::const_cchar_to_string(*sns.add(i))).collect()
    };

    match cache_ref.get_many_containers(&rust_sns) {
        Ok(resp) => {
            let found_count = resp.found.len();
            let retval = ffi_string::vec_to_tptr::<containers::Container>(resp.found);
            unsafe { *found_out = retval.0; }

            let mut missing_vec: Vec<*mut c_char> = resp.missing.iter()
                .map(|s| ffi_string::string_to_cchar(s.clone()))
                .collect();
            missing_vec.shrink_to_fit();
            let m_ptr = missing_vec.as_mut_ptr();
            let m_len = missing_vec.len();
            std::mem::forget(missing_vec);
            unsafe {
                *missing_out = m_ptr;
                *missing_len = m_len;
            }

            found_count
        },
        Err(_) => 0
    }
}

/// Batch-fetch sensors by serial number.
#[no_mangle]
pub extern "C" fn cache_get_many_sensors(
    ptr: *mut *mut data::DataCache,
    sns: *const *const c_char, sns_len: usize,
    found_out: *mut *mut *mut *mut sensors::Sensor,
    missing_out: *mut *mut *mut c_char, missing_len: *mut usize,
) -> usize {
    if ptr.is_null() || sns.is_null() || found_out.is_null() || missing_out.is_null() || missing_len.is_null() {
        return 0;
    }

    let cache_ref: &data::DataCache;
    unsafe { cache_ref = & **ptr; }

    let rust_sns: Vec<String> = unsafe {
        (0..sns_len).map(|i| ffi_string::const_cchar_to_string(*sns.add(i))).collect()
    };

    match cache_ref.get_many_sensors(&rust_sns) {
        Ok(resp) => {
            let found_count = resp.found.len();
            let retval = ffi_string::vec_to_tptr::<sensors::Sensor>(resp.found);
            unsafe { *found_out = retval.0; }

            let mut missing_vec: Vec<*mut c_char> = resp.missing.iter()
                .map(|s| ffi_string::string_to_cchar(s.clone()))
                .collect();
            missing_vec.shrink_to_fit();
            let m_ptr = missing_vec.as_mut_ptr();
            let m_len = missing_vec.len();
            std::mem::forget(missing_vec);
            unsafe {
                *missing_out = m_ptr;
                *missing_len = m_len;
            }

            found_count
        },
        Err(_) => 0
    }
}

/// Batch-fetch production orders by ID.
#[no_mangle]
pub extern "C" fn cache_get_many_production_orders(
    ptr: *mut *mut data::DataCache,
    ids: *const i32, ids_len: usize,
    found_out: *mut *mut *mut *mut production::ProductionOrder,
    missing_out: *mut *mut i32, missing_len: *mut usize,
) -> usize {
    if ptr.is_null() || ids.is_null() || found_out.is_null() || missing_out.is_null() || missing_len.is_null() {
        return 0;
    }

    let cache_ref: &data::DataCache;
    unsafe { cache_ref = & **ptr; }

    let rust_ids: Vec<i32> = unsafe {
        std::slice::from_raw_parts(ids, ids_len).to_vec()
    };

    match cache_ref.get_many_production_orders(&rust_ids) {
        Ok(resp) => {
            let found_count = resp.found.len();
            let retval = ffi_string::vec_to_tptr::<production::ProductionOrder>(resp.found);
            unsafe { *found_out = retval.0; }

            let mut missing_vec = resp.missing;
            missing_vec.shrink_to_fit();
            let m_ptr = missing_vec.as_mut_ptr();
            let m_len = missing_vec.len();
            std::mem::forget(missing_vec);
            unsafe {
                *missing_out = m_ptr;
                *missing_len = m_len;
            }

            found_count
        },
        Err(_) => 0
    }
}

/// Batch-fetch production sources by name.
#[no_mangle]
pub extern "C" fn cache_get_many_production_sources(
    ptr: *mut *mut data::DataCache,
    names: *const *const c_char, names_len: usize,
    found_out: *mut *mut *mut *mut production::OrderSource,
    missing_out: *mut *mut *mut c_char, missing_len: *mut usize,
) -> usize {
    if ptr.is_null() || names.is_null() || found_out.is_null() || missing_out.is_null() || missing_len.is_null() {
        return 0;
    }

    let cache_ref: &data::DataCache;
    unsafe { cache_ref = & **ptr; }

    let rust_names: Vec<String> = unsafe {
        (0..names_len).map(|i| ffi_string::const_cchar_to_string(*names.add(i))).collect()
    };

    match cache_ref.get_many_production_sources(&rust_names) {
        Ok(resp) => {
            let found_count = resp.found.len();
            let retval = ffi_string::vec_to_tptr::<production::OrderSource>(resp.found);
            unsafe { *found_out = retval.0; }

            let mut missing_vec: Vec<*mut c_char> = resp.missing.iter()
                .map(|s| ffi_string::string_to_cchar(s.clone()))
                .collect();
            missing_vec.shrink_to_fit();
            let m_ptr = missing_vec.as_mut_ptr();
            let m_len = missing_vec.len();
            std::mem::forget(missing_vec);
            unsafe {
                *missing_out = m_ptr;
                *missing_len = m_len;
            }

            found_count
        },
        Err(_) => 0
    }
}

#[cfg(test)]
mod tests{
    use boms::mock_bom;
    // use sensors::mock_sensor;
    use super::*;

    fn setup_cache() -> data::DataCache {
        let mock_config = api::config::mock_config();
        let maxprjs = 10;
        let maxboms = 10;
        let maxptypes = 10;
        let cache = data::DataCache::new(&mock_config, maxprjs, maxboms, maxptypes);
        cache.write().unwrap().token = Some(api::auth::AuthToken::new("dummy-test-token".to_string(), 0));
        return cache;
    }

    fn setup_full_cache() -> data::DataCache {
        let cache = setup_cache();
        let part = parts::mock_part();
        let bom = mock_bom();
        let prj = prjs::mock_prj();
        cache.write().unwrap().part_type.add_inner(&String::from("opamp"), &part.ipn, &part);
        cache.write().unwrap().bom.add(&bom.ipn, &bom);
        cache.write().unwrap().prj.add(&prj.ipn, &prj);
        return cache;
    }

    #[test]
    fn part_type_tests(){
        let maxparts = 10;

        /* Setup data cache */
        let dc = setup_cache();

        /* Add new part type and check it is present */
        let ptype_test_name = String::from("opamp");
        dc.write().unwrap().part_type.new_ptype(&ptype_test_name, Vec::new(), Some(maxparts));

        /* Check that the part type exists, should not be any parts there */
        assert!( dc.read().unwrap().part_type.exists(&ptype_test_name) );
        assert!( dc.read().unwrap().part_type.is_empty_inner(&ptype_test_name) );

        let mock = parts::mock_part();

        /* Add mock part locally (no server needed) */
        dc.write().unwrap().part_type.add_inner(&ptype_test_name, &mock.ipn, &mock);

        /* Should now contain the part */
        assert!( !(dc.read().unwrap().part_type.get_value(&ptype_test_name).unwrap().is_empty()) );
        assert!( dc.read().unwrap().part_type.exists_inner(&ptype_test_name, &mock.ipn) );

        /* Get part back from cache and compare */
        let part_dut = dc.read().unwrap().part_type.get_value_inner(&ptype_test_name, &mock.ipn).unwrap().clone();
        assert_eq!(mock, part_dut);

        /* Delete part locally */
        dc.write().unwrap().part_type.rm_inner(&ptype_test_name, &mock.ipn);

        /* Should no longer have any parts in the cache */
        assert!( dc.read().unwrap().part_type.is_empty_inner(&ptype_test_name) );
    }

    // #[test]
    // fn prj_tests(){
    //     /* Setup data cache */
    //     let mut dc = setup_cache();
    //     let mock = prjs::mock_prj();

    //     /* Ensure no projects in cache */
    //     assert!(dc.prj.is_empty());

    //     /* Add project */
    //     dc.prj.add( &mock.ipn, &mock.clone());

    //     /* Check that project was added */
    //     assert!(!(dc.prj.is_empty()));
    //     assert!(dc.prj.exists(&mock.ipn));

    //     /* Get project from cache and compare */
    //     let dut = dc.prj.get_value(&mock.ipn).unwrap();
    //     assert_eq!(dut, &mock);

    //     /* Remove project from cache */
    //     dc.prj.rm(&mock.ipn);

    //     /* Ensure that nothing remains */
    //     assert!(dc.prj.is_empty());

    // }

    // #[test]
    // fn bom_tests(){
    //     /* Setup data cache */
    //     let mut dc = setup_cache();
    //     let mock = boms::mock_bom();

    //     /* Ensure no projects in cache */
    //     assert!(dc.bom.is_empty());

    //     /* Add project */
    //     dc.bom.add( &mock.ipn, &mock.clone());

    //     /* Check that project was added */
    //     assert!(!(dc.bom.is_empty()));
    //     assert!(dc.bom.exists(&mock.ipn));

    //     /* Get project from cache and compare */
    //     let dut = dc.bom.get_value(&mock.ipn).unwrap();
    //     assert_eq!(dut, &mock);

    //     /* Remove project from cache */
    //     dc.bom.rm(&mock.ipn);

    //     /* Ensure that nothing remains */
    //     assert!(dc.bom.is_empty());

    // }

    // #[test]
    // fn inv_tests(){
    //     /* Setup data cache */
    //     let mut dc = setup_cache();
    //     let mock = invs::mock_inv();

    //     /* Ensure no projects in cache */
    //     assert!(dc.inv.is_empty());

    //     /* Add project */
    //     dc.inv.add( &mock.name, &mock.clone());

    //     /* Check that project was added */
    //     assert!(!(dc.inv.is_empty()));
    //     assert!(dc.inv.exists(&mock.name));

    //     /* Get project from cache and compare */
    //     let dut = dc.inv.get_value(&mock.name).unwrap();
    //     assert_eq!(dut, &mock);

    //     /* Remove project from cache */
    //     dc.inv.rm(&mock.name);

    //     /* Ensure that nothing remains */
    //     assert!(dc.inv.is_empty());

    // }

    #[test]
    fn cache_dump_and_load(){
        let dc = setup_full_cache();
        let part = parts::mock_part();
        let bom = mock_bom();
        let prj = prjs::mock_prj();

        /* Dump to a temporary file */
        let path = "/tmp/wc_api_test_cache_dump.json";
        assert!(dc.dump_to_file(path));

        /* Load into a fresh cache */
        let mock_config = api::config::mock_config();
        let dc2 = data::DataCache::new(&mock_config, 10, 10, 10);
        assert!(dc2.load_from_file(path));

        /* Verify data round-tripped */
        let read_lock = dc2.read().unwrap();
        assert!(read_lock.state.load(std::sync::atomic::Ordering::SeqCst));
        assert!(read_lock.part_type.exists(&String::from("opamp")));
        assert!(read_lock.part_type.exists_inner(&String::from("opamp"), &part.ipn));
        assert!(read_lock.bom.exists(&bom.ipn));
        assert!(read_lock.prj.exists(&prj.ipn));

        /* Token should NOT be persisted */
        assert!(read_lock.token.is_none());

        /* Clean up */
        std::mem::drop(read_lock);
        let _ = std::fs::remove_file(path);
    }

    #[test]
    fn metadata_ffi(){
        let dc = setup_full_cache();

        /* Convert cache into pointer to use for ffi */
        let dc_ptr = Box::into_raw(Box::new(Box::into_raw(Box::new(dc))));

        let metadata = get_cache_metadata(dc_ptr).unwrap();

        assert_eq!( metadata.part_types.len(), 1);
        assert_eq!( metadata.parts.len(), 1);
        assert_eq!( metadata.parts["opamp"].len(), 1);
        assert_eq!( metadata.boms.len(), 1);
        assert_eq!( metadata.prjs.len(), 1);

    }

    #[test]
    fn metadata_parts_ffi(){
        let dc = setup_full_cache();

        /* Convert cache into pointer to use for ffi */
        let dc_ptr = Box::into_raw(Box::new(Box::into_raw(Box::new(dc))));

        let metadata = get_cache_metadata(dc_ptr).unwrap();
        let ptype = "opamp";
        assert_eq!( metadata.part_types.len(), 1);
        assert_eq!( metadata.parts.len(), 1);
        assert_eq!( metadata.parts[ptype].len(), 1);
        assert_eq!( metadata.boms.len(), 1);
        assert_eq!( metadata.prjs.len(), 1);
        /* Test getting data from each field */

        let part_ipns: *mut *mut u64 = Box::into_raw(Box::new( Box::into_raw( Box::new( 64)) ));
        let nipns = cache_get_part_ipns(dc_ptr, ffi_string::string_to_cchar(ptype.to_string()), part_ipns);

        assert_eq!(nipns, 1);
        assert!(!part_ipns.is_null());
        unsafe {
            assert!(! (*part_ipns).is_null() );
            assert_eq!( 100, **part_ipns);
        }

    }

    /* ── Helper: mock ProducedProject ────────────────────────────── */

    fn mock_produced(id: i32, serial: i32, mpn: &str, ver: &str, ipn: i32, order: i32) -> production::ProducedProject {
        production::ProducedProject {
            id,
            serial_number: serial,
            project_mpn: mpn.to_string(),
            project_version: ver.to_string(),
            prj_ipn: ipn,
            order_id: order,
            time_completed: None,
        }
    }

    fn setup_cache_logged_in() -> data::DataCache {
        let cache = setup_cache();
        cache.logged_in.store(true, std::sync::atomic::Ordering::Relaxed);
        cache
    }

    /* ── ProducedProjectCache local operations ───────────────────── */

    #[test]
    fn produced_project_cache_local_ops(){
        let dc = setup_cache();
        let pp1 = mock_produced(1, 100, "PRJ-A", "1.0", 10, 1);
        let pp2 = mock_produced(2, 101, "PRJ-A", "1.0", 10, 1);
        let pp3 = mock_produced(3, 102, "PRJ-B", "2.0", 20, 2);

        /* Cache should start empty */
        assert!( dc.read().unwrap().produced_projects.is_empty() );

        /* Add items locally */
        dc.write().unwrap().produced_projects.add(&pp1.id, &pp1);
        dc.write().unwrap().produced_projects.add(&pp2.id, &pp2);
        dc.write().unwrap().produced_projects.add(&pp3.id, &pp3);

        /* Verify count */
        assert_eq!( dc.read().unwrap().produced_projects.len(), 3 );

        /* Verify existence */
        assert!( dc.read().unwrap().produced_projects.exists(&1) );
        assert!( dc.read().unwrap().produced_projects.exists(&2) );
        assert!( dc.read().unwrap().produced_projects.exists(&3) );
        assert!( !dc.read().unwrap().produced_projects.exists(&99) );

        /* Verify values round-trip */
        let got = dc.read().unwrap().produced_projects.get_value(&1).unwrap().clone();
        assert_eq!(got.serial_number, 100);
        assert_eq!(got.project_mpn, "PRJ-A");
        assert_eq!(got.project_version, "1.0");

        /* Verify values() returns all items */
        let all = dc.read().unwrap().produced_projects.values();
        assert_eq!(all.len(), 3);
    }

    /* ── cache_get_all_produced FFI ──────────────────────────────── */

    #[test]
    fn cache_get_all_produced_null_safety(){
        let mut out: *mut *mut *mut production::ProducedProject = std::ptr::null_mut();
        assert_eq!(cache_get_all_produced(std::ptr::null_mut(), &mut out), 0);
    }

    #[test]
    fn cache_get_all_produced_no_login(){
        let dc = setup_cache(); /* logged_in is false */
        let dc_ptr = Box::into_raw(Box::new(Box::into_raw(Box::new(dc))));
        let mut out: *mut *mut *mut production::ProducedProject = std::ptr::null_mut();
        assert_eq!(cache_get_all_produced(dc_ptr, &mut out), 0);
    }

    #[test]
    fn cache_get_all_produced_with_data(){
        let dc = setup_cache_logged_in();
        let pp1 = mock_produced(1, 100, "PRJ-A", "1.0", 10, 1);
        let pp2 = mock_produced(2, 101, "PRJ-B", "2.0", 20, 2);
        dc.write().unwrap().produced_projects.add(&pp1.id, &pp1);
        dc.write().unwrap().produced_projects.add(&pp2.id, &pp2);

        let dc_ptr = Box::into_raw(Box::new(Box::into_raw(Box::new(dc))));
        let mut out: *mut *mut *mut production::ProducedProject = std::ptr::null_mut();
        let count = cache_get_all_produced(dc_ptr, &mut out);
        assert_eq!(count, 2);
        assert!(!out.is_null());

        /* Verify data via getters */
        unsafe {
            let first = *out.add(0);
            let id0 = production::ffi::produced_project_get_id(first);
            assert!(id0 == 1 || id0 == 2);
        }

        /* Clean up */
        production::ffi::free_produced_project_vec(out, count);
    }

    #[test]
    fn cache_get_all_produced_empty(){
        let dc = setup_cache_logged_in();
        let dc_ptr = Box::into_raw(Box::new(Box::into_raw(Box::new(dc))));
        let mut out: *mut *mut *mut production::ProducedProject = std::ptr::null_mut();
        let count = cache_get_all_produced(dc_ptr, &mut out);
        assert_eq!(count, 0);
    }

    /* ── cache_get_produced_for_project FFI ──────────────────────── */

    #[test]
    fn cache_get_produced_for_project_null_safety(){
        let mut out: *mut *mut *mut production::ProducedProject = std::ptr::null_mut();
        let mpn = ffi_string::string_to_cchar("P".to_string());
        let ver = ffi_string::string_to_cchar("1".to_string());

        /* All-null */
        assert_eq!(cache_get_produced_for_project(std::ptr::null_mut(), std::ptr::null(), std::ptr::null(), &mut out), 0);
        /* Null cache */
        assert_eq!(cache_get_produced_for_project(std::ptr::null_mut(), mpn, ver, &mut out), 0);
    }

    #[test]
    fn cache_get_produced_for_project_filter(){
        let dc = setup_cache_logged_in();
        /* Add 3 items: 2 match PRJ-A/1.0, 1 matches PRJ-B/2.0 */
        let pp1 = mock_produced(1, 100, "PRJ-A", "1.0", 10, 1);
        let pp2 = mock_produced(2, 101, "PRJ-A", "1.0", 10, 1);
        let pp3 = mock_produced(3, 102, "PRJ-B", "2.0", 20, 2);
        dc.write().unwrap().produced_projects.add(&pp1.id, &pp1);
        dc.write().unwrap().produced_projects.add(&pp2.id, &pp2);
        dc.write().unwrap().produced_projects.add(&pp3.id, &pp3);

        let dc_ptr = Box::into_raw(Box::new(Box::into_raw(Box::new(dc))));

        /* Filter for PRJ-A/1.0 → should get 2 */
        let mpn_a = ffi_string::string_to_cchar("PRJ-A".to_string());
        let ver_a = ffi_string::string_to_cchar("1.0".to_string());
        let mut out: *mut *mut *mut production::ProducedProject = std::ptr::null_mut();
        let count = cache_get_produced_for_project(dc_ptr, mpn_a, ver_a, &mut out);
        assert_eq!(count, 2);
        assert!(!out.is_null());
        production::ffi::free_produced_project_vec(out, count);

        /* Filter for PRJ-B/2.0 → should get 1 */
        let mpn_b = ffi_string::string_to_cchar("PRJ-B".to_string());
        let ver_b = ffi_string::string_to_cchar("2.0".to_string());
        let mut out2: *mut *mut *mut production::ProducedProject = std::ptr::null_mut();
        let count2 = cache_get_produced_for_project(dc_ptr, mpn_b, ver_b, &mut out2);
        assert_eq!(count2, 1);
        assert!(!out2.is_null());
        unsafe {
            let pp = *out2.add(0);
            assert_eq!(production::ffi::produced_project_get_id(pp), 3);
            assert_eq!(production::ffi::produced_project_get_serial_number(pp), 102);
        }
        production::ffi::free_produced_project_vec(out2, count2);

        /* Filter for non-existent → should get 0 */
        let mpn_x = ffi_string::string_to_cchar("NOPE".to_string());
        let ver_x = ffi_string::string_to_cchar("0.0".to_string());
        let mut out3: *mut *mut *mut production::ProducedProject = std::ptr::null_mut();
        let count3 = cache_get_produced_for_project(dc_ptr, mpn_x, ver_x, &mut out3);
        assert_eq!(count3, 0);
    }

    #[test]
    fn cache_get_produced_for_project_version_mismatch(){
        let dc = setup_cache_logged_in();
        let pp = mock_produced(1, 100, "PRJ-A", "1.0", 10, 1);
        dc.write().unwrap().produced_projects.add(&pp.id, &pp);

        let dc_ptr = Box::into_raw(Box::new(Box::into_raw(Box::new(dc))));

        /* Same MPN, wrong version → 0 results */
        let mpn = ffi_string::string_to_cchar("PRJ-A".to_string());
        let ver = ffi_string::string_to_cchar("9.9".to_string());
        let mut out: *mut *mut *mut production::ProducedProject = std::ptr::null_mut();
        let count = cache_get_produced_for_project(dc_ptr, mpn, ver, &mut out);
        assert_eq!(count, 0);
    }

    /* ── cache_create_produced null safety ────────────────────────── */

    #[test]
    fn cache_create_produced_null_safety(){
        let mpn = ffi_string::string_to_cchar("P".to_string());
        let ver = ffi_string::string_to_cchar("1".to_string());

        assert!(!cache_create_produced(std::ptr::null_mut(), std::ptr::null(), std::ptr::null(), 1));
        assert!(!cache_create_produced(std::ptr::null_mut(), mpn, ver, 1));
    }

    #[test]
    fn cache_create_produced_no_login(){
        let dc = setup_cache(); /* logged_in is false */
        let dc_ptr = Box::into_raw(Box::new(Box::into_raw(Box::new(dc))));
        let mpn = ffi_string::string_to_cchar("P".to_string());
        let ver = ffi_string::string_to_cchar("1".to_string());
        /* Should fail because not logged in — no network call made */
        assert!(!cache_create_produced(dc_ptr, mpn, ver, 1));
    }

    /* ── cache_produced_complete null safety ─────────────────────── */

    #[test]
    fn cache_produced_complete_null_safety(){
        assert!(!cache_produced_complete(std::ptr::null_mut(), 1));
    }

    #[test]
    fn cache_produced_complete_no_login(){
        let dc = setup_cache(); /* logged_in is false */
        let dc_ptr = Box::into_raw(Box::new(Box::into_raw(Box::new(dc))));
        /* Should fail because not logged in — no network call made */
        assert!(!cache_produced_complete(dc_ptr, 1));
    }

    /* ── cache_create_produced stub behavior ─────────────────────── */

    #[test]
    fn cache_create_produced_stub_returns_false(){
        /* Even when logged in with valid args, the stub always returns false */
        let dc = setup_cache_logged_in();
        let dc_ptr = Box::into_raw(Box::new(Box::into_raw(Box::new(dc))));
        let mpn = ffi_string::string_to_cchar("PRJ-A".to_string());
        let ver = ffi_string::string_to_cchar("1.0".to_string());
        assert!(!cache_create_produced(dc_ptr, mpn, ver, 1));
    }

    /* ── ProducedProjectCache in dump/load round-trip ────────────── */

    #[test]
    fn cache_dump_load_with_produced(){
        let dc = setup_cache_logged_in();
        let pp1 = mock_produced(1, 100, "PRJ-A", "1.0", 10, 1);
        let pp2 = mock_produced(2, 101, "PRJ-B", "2.0", 20, 2);
        dc.write().unwrap().produced_projects.add(&pp1.id, &pp1);
        dc.write().unwrap().produced_projects.add(&pp2.id, &pp2);

        /* Dump to temp file */
        let path = "/tmp/wc_api_test_produced_dump.json";
        assert!(dc.dump_to_file(path));

        /* Load into fresh cache */
        let mock_config = api::config::mock_config();
        let dc2 = data::DataCache::new(&mock_config, 10, 10, 10);
        assert!(dc2.load_from_file(path));

        /* Verify produced projects survived the round-trip */
        let read_lock = dc2.read().unwrap();
        assert_eq!(read_lock.produced_projects.len(), 2);
        assert!(read_lock.produced_projects.exists(&1));
        assert!(read_lock.produced_projects.exists(&2));

        let got = read_lock.produced_projects.get_value(&1).unwrap();
        assert_eq!(got.serial_number, 100);
        assert_eq!(got.project_mpn, "PRJ-A");

        std::mem::drop(read_lock);
        let _ = std::fs::remove_file(path);
    }

    /// Mimics the C test_integration_cache_file_ops exactly, going through FFI functions
    #[test]
    fn ffi_cache_file_ops_roundtrip() {
        // Simulate accumulated state: create+use+free many caches first (like prior C tests)
        for i in 0..20 {
            let cfg = config::ConfigFfi {
                https: false,
                base_url: std::ffi::CString::new("localhost").unwrap().into_raw(),
                port: 8080,
                version: std::ffi::CString::new("v1").unwrap().into_raw(),
            };
            let c = new_cache(&cfg as *const _, 10, 10, 10);
            assert!(!c.is_null());
            let ptype = std::ffi::CString::new(format!("type_{}", i)).unwrap();
            cache_add_part_type(c, ptype.as_ptr(), 10, std::ptr::null(), 0);
            cache_select_part_type(c, ptype.as_ptr());
            cache_unselect_part_type(c);
            assert!(free_cache(c));
        }

        let cfg = config::ConfigFfi {
            https: false,
            base_url: std::ffi::CString::new("localhost").unwrap().into_raw(),
            port: 8080,
            version: std::ffi::CString::new("v1").unwrap().into_raw(),
        };

        let cache = new_cache(&cfg as *const _, 10, 10, 10);
        assert!(!cache.is_null());

        let opamp = std::ffi::CString::new("test_opamp").unwrap();
        let resistor = std::ffi::CString::new("test_resistor").unwrap();
        cache_add_part_type(cache, opamp.as_ptr(), 10, std::ptr::null(), 0);
        cache_add_part_type(cache, resistor.as_ptr(), 20, std::ptr::null(), 0);

        let filepath = std::ffi::CString::new("/tmp/wc_ffi_test_cache_dump.json").unwrap();
        assert!(cache_dump_to_file(cache, filepath.as_ptr()));

        let cfg2 = config::ConfigFfi {
            https: false,
            base_url: std::ffi::CString::new("localhost").unwrap().into_raw(),
            port: 8080,
            version: std::ffi::CString::new("v1").unwrap().into_raw(),
        };
        let cache2 = new_cache(&cfg2 as *const _, 10, 10, 10);
        assert!(!cache2.is_null());

        assert!(cache_load_from_file(cache2, filepath.as_ptr()));

        let len = cache_part_type_len(cache2);
        assert!(len >= 2, "Expected >= 2 part types, got {}", len);

        assert!(free_cache(cache2));
        assert!(free_cache(cache));
        let _ = std::fs::remove_file("/tmp/wc_ffi_test_cache_dump.json");
    }

    /* ── cache_get_part_type_parent_id ─────────────────────────── */

    #[test]
    fn cache_get_part_type_parent_id_null_safety(){
        assert_eq!(cache_get_part_type_parent_id(std::ptr::null_mut(), std::ptr::null()), -1);
    }

    #[test]
    fn cache_get_part_type_parent_id_not_found(){
        let dc = setup_cache();
        let dc_ptr = Box::into_raw(Box::new(Box::into_raw(Box::new(dc))));
        let name = std::ffi::CString::new("nonexistent").unwrap();
        assert_eq!(cache_get_part_type_parent_id(dc_ptr, name.as_ptr()), -1);
    }

    #[test]
    fn cache_get_part_type_parent_id_no_parent(){
        let dc = setup_cache();
        dc.write().unwrap().part_type.new_ptype("opamp", Vec::new(), Some(10));
        let dc_ptr = Box::into_raw(Box::new(Box::into_raw(Box::new(dc))));
        let name = std::ffi::CString::new("opamp").unwrap();
        assert_eq!(cache_get_part_type_parent_id(dc_ptr, name.as_ptr()), -1);
    }

    #[test]
    fn cache_get_part_type_parent_id_with_parent(){
        let dc = setup_cache();
        {
            let mut w = dc.write().unwrap();
            w.part_type.new_ptype("opamp", Vec::new(), Some(10));
            /* Set parent_id on the meta */
            let ptd = w.part_type.get_mut_value(&"opamp".to_string()).unwrap();
            ptd.meta.parent_id = Some(42);
        }
        let dc_ptr = Box::into_raw(Box::new(Box::into_raw(Box::new(dc))));
        let name = std::ffi::CString::new("opamp").unwrap();
        assert_eq!(cache_get_part_type_parent_id(dc_ptr, name.as_ptr()), 42);
    }

    /* ── cache_search_parts_by_mpn ─────────────────────────────── */

    #[test]
    fn cache_search_parts_by_mpn_null_safety(){
        let mut out: *mut *mut *mut parts::Part = std::ptr::null_mut();
        assert_eq!(cache_search_parts_by_mpn(std::ptr::null_mut(), std::ptr::null(), &mut out), 0);
    }

    #[test]
    fn cache_search_parts_by_mpn_no_login(){
        let dc = setup_cache();
        let dc_ptr = Box::into_raw(Box::new(Box::into_raw(Box::new(dc))));
        let mpn = std::ffi::CString::new("LM358").unwrap();
        let mut out: *mut *mut *mut parts::Part = std::ptr::null_mut();
        assert_eq!(cache_search_parts_by_mpn(dc_ptr, mpn.as_ptr(), &mut out), 0);
    }

    /* ── cache_get_order_status ─────────────────────────────────── */

    #[test]
    fn cache_get_order_status_null_safety(){
        assert_eq!(cache_get_order_status(std::ptr::null_mut(), 1), -1);
    }

    #[test]
    fn cache_get_order_status_no_login(){
        let dc = setup_cache();
        let dc_ptr = Box::into_raw(Box::new(Box::into_raw(Box::new(dc))));
        assert_eq!(cache_get_order_status(dc_ptr, 1), -1);
    }

    /* ── cache_get_orphaned_produced ────────────────────────────── */

    #[test]
    fn cache_get_orphaned_produced_null_safety(){
        let mut out: *mut *mut *mut production::ProducedProject = std::ptr::null_mut();
        assert_eq!(cache_get_orphaned_produced(std::ptr::null_mut(), &mut out), 0);
    }

    #[test]
    fn cache_get_orphaned_produced_no_login(){
        let dc = setup_cache();
        let dc_ptr = Box::into_raw(Box::new(Box::into_raw(Box::new(dc))));
        let mut out: *mut *mut *mut production::ProducedProject = std::ptr::null_mut();
        assert_eq!(cache_get_orphaned_produced(dc_ptr, &mut out), 0);
    }

    /* ── cache_reassign_produced ────────────────────────────────── */

    #[test]
    fn cache_reassign_produced_null_safety(){
        assert!(!cache_reassign_produced(std::ptr::null_mut(), 1, 2));
    }

    #[test]
    fn cache_reassign_produced_no_login(){
        let dc = setup_cache();
        let dc_ptr = Box::into_raw(Box::new(Box::into_raw(Box::new(dc))));
        assert!(!cache_reassign_produced(dc_ptr, 1, 2));
    }

    /* ── cache_update_order_lines ───────────────────────────────── */

    #[test]
    fn cache_update_order_lines_null_safety(){
        assert!(!cache_update_order_lines(std::ptr::null_mut(), 1, std::ptr::null()));
    }

    #[test]
    fn cache_update_order_lines_no_login(){
        let dc = setup_cache();
        let dc_ptr = Box::into_raw(Box::new(Box::into_raw(Box::new(dc))));
        let json = std::ffi::CString::new(r#"{"lines":[]}"#).unwrap();
        assert!(!cache_update_order_lines(dc_ptr, 1, json.as_ptr()));
    }

    #[test]
    fn cache_update_order_lines_bad_json(){
        let dc = setup_cache_logged_in();
        let dc_ptr = Box::into_raw(Box::new(Box::into_raw(Box::new(dc))));
        let json = std::ffi::CString::new("not json").unwrap();
        assert!(!cache_update_order_lines(dc_ptr, 1, json.as_ptr()));
    }

    /* ── cache_edit_distributor ──────────────────────────────── */

    #[test]
    fn cache_edit_distributor_null_safety(){
        assert!(cache_edit_distributor(std::ptr::null_mut(), std::ptr::null(), std::ptr::null(), 0, std::ptr::null(), -1).is_null());
    }

    #[test]
    fn cache_edit_distributor_no_login(){
        let dc = setup_cache();
        let dc_ptr = Box::into_raw(Box::new(Box::into_raw(Box::new(dc))));
        let name = std::ffi::CString::new("TestDist").unwrap();
        assert!(cache_edit_distributor(dc_ptr, name.as_ptr(), std::ptr::null(), 0, std::ptr::null(), -1).is_null());
    }

    /* ── cache_edit_field_mapping ─────────────────────────────── */

    #[test]
    fn cache_edit_field_mapping_null_safety(){
        assert!(cache_edit_field_mapping(std::ptr::null_mut(), std::ptr::null(), std::ptr::null(), std::ptr::null(), std::ptr::null()).is_null());
    }

    #[test]
    fn cache_edit_field_mapping_no_login(){
        let dc = setup_cache();
        let dc_ptr = Box::into_raw(Box::new(Box::into_raw(Box::new(dc))));
        let name = std::ffi::CString::new("TestDist").unwrap();
        let ptype = std::ffi::CString::new("resistor").unwrap();
        let df = std::ffi::CString::new("Resistance").unwrap();
        let wf = std::ffi::CString::new("resistance").unwrap();
        assert!(cache_edit_field_mapping(dc_ptr, name.as_ptr(), ptype.as_ptr(), df.as_ptr(), wf.as_ptr()).is_null());
    }

    /* ── cache_edit_order_source ──────────────────────────────── */

    #[test]
    fn cache_edit_order_source_null_safety(){
        assert!(cache_edit_order_source(std::ptr::null_mut(), std::ptr::null(), std::ptr::null(), std::ptr::null()).is_null());
    }

    #[test]
    fn cache_edit_order_source_no_login(){
        let dc = setup_cache();
        let dc_ptr = Box::into_raw(Box::new(Box::into_raw(Box::new(dc))));
        let name = std::ffi::CString::new("TestSrc").unwrap();
        let new_name = std::ffi::CString::new("NewSrc").unwrap();
        assert!(cache_edit_order_source(dc_ptr, name.as_ptr(), new_name.as_ptr(), std::ptr::null()).is_null());
    }

    /* ── cache_delete_container ──────────────────────────────── */

    #[test]
    fn cache_delete_container_null_safety(){
        assert!(!cache_delete_container(std::ptr::null_mut(), std::ptr::null()));
    }

    #[test]
    fn cache_delete_container_no_login(){
        let dc = setup_cache();
        let dc_ptr = Box::into_raw(Box::new(Box::into_raw(Box::new(dc))));
        let sn = std::ffi::CString::new("0123456789abcdef0123456789abcdef").unwrap();
        assert!(!cache_delete_container(dc_ptr, sn.as_ptr()));
    }

    /* ── cache_edit_container ──────────────────────────────── */

    #[test]
    fn cache_edit_container_null_safety(){
        assert!(cache_edit_container(std::ptr::null_mut(), std::ptr::null(), std::ptr::null()).is_null());
    }

    #[test]
    fn cache_edit_container_no_login(){
        let dc = setup_cache();
        let dc_ptr = Box::into_raw(Box::new(Box::into_raw(Box::new(dc))));
        let sn = std::ffi::CString::new("0123456789abcdef0123456789abcdef").unwrap();
        let loc = std::ffi::CString::new("Shelf B").unwrap();
        assert!(cache_edit_container(dc_ptr, sn.as_ptr(), loc.as_ptr()).is_null());
    }

    /* ── cache_login_token null safety ─────────────────────────── */

    #[test]
    fn cache_login_token_null_cache(){
        let token = ffi_string::string_to_cchar("wc_test123".to_string());
        assert!(!cache_login_token(std::ptr::null_mut(), token));
    }

    #[test]
    fn cache_login_token_null_token(){
        let dc = setup_cache();
        let dc_ptr = Box::into_raw(Box::new(Box::into_raw(Box::new(dc))));
        assert!(!cache_login_token(dc_ptr, std::ptr::null()));
    }

    #[test]
    fn cache_login_token_both_null(){
        assert!(!cache_login_token(std::ptr::null_mut(), std::ptr::null()));
    }

    /* ── cache_login_token behavioral ─────────────────────────── */

    #[test]
    fn cache_login_token_with_value(){
        let dc = setup_cache();
        let dc_ptr = Box::into_raw(Box::new(Box::into_raw(Box::new(dc))));

        /* Call login_token with a token string — result depends on server availability */
        let token = ffi_string::string_to_cchar("wc_test_fake_token_12345".to_string());
        let result = cache_login_token(dc_ptr, token);

        /* Verify post-login state matches the result */
        let after_login = cache_check_login(dc_ptr);
        let after_remaining = cache_get_token_remaining_seconds(dc_ptr);

        if result {
            /* Server accepted the token:
             * logged_in must be true, token stored with ttl=0 (never expires) */
            assert!(after_login, "check_login should be true after successful token login");
            assert!(!cache_is_token_expired(dc_ptr), "token with ttl=0 should not be expired");
            assert_eq!(after_remaining, -1, "ttl=0 means no expiry (-1)");
        } else {
            /* Server rejected or unreachable:
             * logged_in must be false, no token stored */
            assert!(!after_login, "check_login should be false after failed token login");
            assert_eq!(after_remaining, -1, "remaining should be -1 with no token");
        }
    }

}
