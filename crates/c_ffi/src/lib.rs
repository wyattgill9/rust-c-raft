#![allow(dead_code, unused_imports)]

use std::ffi::{c_char, c_int, c_void, CStr, CString};

unsafe extern "C" {
    fn add_numbers(a: c_int, b: c_int) -> c_int;

    fn kv_init(capacity: usize) -> *mut CKVStore;
    fn kv_free(store: *mut CKVStore) -> c_void;

    fn kv_put_t(store: *mut CKVStore, key: *mut c_char, value: *mut c_char) -> c_void;
    fn kv_get_t(store: *mut CKVStore, key: *mut c_char) -> *mut c_char;
}

#[repr(C)]
pub struct KVEntry {
    key:     *mut c_char,
    value:   *mut c_char,
    in_use: bool
}

#[repr(C)]
pub struct CKVStore {
    kv_entry_t: *mut KVEntry,
    capacity:   usize,
    size:       usize
}

#[inline]
fn to_raw<T: ToString>(val: T) -> *mut c_char {
    CString::new(val.to_string()).unwrap().into_raw()
}

pub struct KVStore {
    inner: *mut CKVStore
}

impl KVStore {
    pub fn new(capacity: usize) -> Option<Self> {
        let inner = unsafe { kv_init(capacity) };

        if inner.is_null() {
            None 
        } else {
            Some(Self { inner })
        }
    }

    pub fn insert<T: ToString>(&self, key: T, value: T) {
        let c_key:   *mut c_char = to_raw(key);
        let c_value: *mut c_char = to_raw(value);
       
        unsafe {
            kv_put_t(self.inner, c_key, c_value);
        }
    }

    pub fn get<T: ToString>(&self, key: T) -> Option<String> {
        let c_key: *mut c_char = to_raw(key);

        unsafe {
            let result = kv_get_t(self.inner, c_key);

            if result.is_null() {
                return None;
            }
           
            Some(CStr::from_ptr(result).to_str().unwrap().to_string())
        }
    }
}

impl Drop for KVStore {
    fn drop(&mut self) {
        unsafe {
            kv_free(self.inner);
        }
    }
}
