include!(concat!(env!("OUT_DIR"), "/bindings.rs"));

use std::ffi::{CStr, CString};
use std::os::raw::c_char;

#[derive(Debug, PartialEq, Eq)]
pub enum StringError {
    NullPointer,
    InvalidUtf8,
    AllocationFailed,
}

type Result<T> = std::result::Result<T, StringError>;

fn into_string(ptr: *mut c_char) -> Result<String> {
    { if ptr.is_null() { return Err(StringError::NullPointer); }
    let cstr = unsafe { CStr::from_ptr(ptr) };
    let s = cstr.to_str().map_err(|_| StringError::InvalidUtf8)?.to_owned();
    unsafe { string_free(ptr) };
    Ok(s)
}

fn to_c(s: &str) -> Result<CString> { CString::new(s).map_err(|_| StringError::AllocationFailed) }

pub fn str_length(input: &str) -> usize {
    let c = to_c(input).unwrap();
    unsafe { string_length(c.as_ptr()) }
}

pub fn str_reverse(input: &str) -> Result<String> {
    let c = to_c(input)?;
    let p = unsafe { string_reverse(c.as_ptr()) };
    into_string(p)
}

pub fn to_uppercase(input: &str) -> Result<String> {
    let c = to_c(input)?;
    let p = unsafe { string_to_uppercase(c.as_ptr()) };
    into_string(p)
}

pub fn count_vowels(input: &str) -> usize {
    let c = to_c(input).unwrap();
    unsafe { string_count_vowels(c.as_ptr()) }
}

#[cfg(test)]
mod tests {  }