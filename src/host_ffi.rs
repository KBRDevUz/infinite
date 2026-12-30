//! Trusted C ABI host bridge. Deliberately not available to ordinary INFINITE code.
use std::{ffi::c_void, path::Path};

#[cfg(unix)]
mod platform {
    use super::*;
    use std::{ffi::CString, os::unix::ffi::OsStrExt};
    #[cfg_attr(target_os = "linux", link(name = "dl"))]
    unsafe extern "C" {
        fn dlopen(path: *const std::ffi::c_char, flags: std::ffi::c_int) -> *mut c_void;
        fn dlsym(handle: *mut c_void, name: *const std::ffi::c_char) -> *mut c_void;
        fn dlclose(handle: *mut c_void) -> std::ffi::c_int;
    }
    pub unsafe fn open(path: &Path) -> Result<*mut c_void, String> {
        let path = CString::new(path.as_os_str().as_bytes()).map_err(|_| "invalid library path")?;
        let handle = unsafe { dlopen(path.as_ptr(), 2) };
        if handle.is_null() {
            Err("could not load native library".into())
        } else {
            Ok(handle)
        }
    }
    pub unsafe fn symbol(handle: *mut c_void, name: &str) -> Result<*mut c_void, String> {
        let name = CString::new(name).map_err(|_| "invalid symbol")?;
        let address = unsafe { dlsym(handle, name.as_ptr()) };
        if address.is_null() {
            Err("native symbol not found".into())
        } else {
            Ok(address)
        }
    }
    pub unsafe fn close(handle: *mut c_void) {
        unsafe {
            dlclose(handle);
        }
    }
}

#[cfg(windows)]
mod platform {
    use super::*;
    use std::{ffi::CString, os::windows::ffi::OsStrExt};
    #[link(name = "kernel32")]
    unsafe extern "system" {
        fn LoadLibraryExW(path: *const u16, file: *mut c_void, flags: u32) -> *mut c_void;
        fn GetProcAddress(module: *mut c_void, name: *const std::ffi::c_char) -> *mut c_void;
        fn FreeLibrary(module: *mut c_void) -> i32;
    }
    pub unsafe fn open(path: &Path) -> Result<*mut c_void, String> {
        let path: Vec<u16> = path.as_os_str().encode_wide().chain(Some(0)).collect();
        let handle = unsafe { LoadLibraryExW(path.as_ptr(), std::ptr::null_mut(), 0x100 | 0x1000) };
        if handle.is_null() {
            Err("could not load native library".into())
        } else {
            Ok(handle)
        }
    }
    pub unsafe fn symbol(handle: *mut c_void, name: &str) -> Result<*mut c_void, String> {
        let name = CString::new(name).map_err(|_| "invalid symbol")?;
        let address = unsafe { GetProcAddress(handle, name.as_ptr()) };
        if address.is_null() {
            Err("native symbol not found".into())
        } else {
            Ok(address)
        }
    }
    pub unsafe fn close(handle: *mut c_void) {
        unsafe {
            FreeLibrary(handle);
        }
    }
}

#[cfg(not(any(unix, windows)))]
mod platform {
    use super::*;
    pub unsafe fn open(_: &Path) -> Result<*mut c_void, String> {
        Err("native library bridge unavailable on this OS".into())
    }
    pub unsafe fn symbol(_: *mut c_void, _: &str) -> Result<*mut c_void, String> {
        Err("unsupported OS".into())
    }
    pub unsafe fn close(_: *mut c_void) {}
}

struct Library(*mut c_void);
impl Drop for Library {
    fn drop(&mut self) {
        unsafe {
            platform::close(self.0);
        }
    }
}
impl Library {
    unsafe fn open(path: &Path, symbol: &str) -> Result<Self, String> {
        if !path.is_absolute() {
            return Err("native library path must be absolute".into());
        }
        if symbol.is_empty()
            || symbol.len() > 128
            || !symbol
                .bytes()
                .all(|b| b.is_ascii_alphanumeric() || b == b'_')
        {
            return Err("invalid C symbol".into());
        }
        let path = path.canonicalize().map_err(|e| e.to_string())?;
        if !path.is_file() {
            return Err("native library must be a regular file".into());
        }
        let expected = if cfg!(windows) {
            "dll"
        } else if cfg!(target_os = "macos") {
            "dylib"
        } else {
            "so"
        };
        if !path
            .extension()
            .and_then(|e| e.to_str())
            .is_some_and(|e| e.eq_ignore_ascii_case(expected))
        {
            return Err(format!("expected .{expected} native library"));
        }
        Ok(Self(unsafe { platform::open(&path)? }))
    }
}

/// Call a trusted unary C function.
///
/// # Safety
/// The library (including initialization and dependencies) must be trusted.
/// The named symbol must have the exact ABI and signature `int64_t f(int64_t)`.
/// A wrong signature can cause undefined behavior.
pub unsafe fn call_i64(path: &Path, symbol: &str, value: i64) -> Result<i64, String> {
    let library = unsafe { Library::open(path, symbol)? };
    let address = unsafe { platform::symbol(library.0, symbol)? };
    let function =
        unsafe { std::mem::transmute::<*mut c_void, unsafe extern "C" fn(i64) -> i64>(address) };
    Ok(unsafe { function(value) })
}

/// Call a trusted unary C double function.
///
/// # Safety
/// The library (including initialization and dependencies) must be trusted.
/// The named symbol must have the exact ABI and signature `double f(double)`.
/// A wrong signature can cause undefined behavior.
pub unsafe fn call_f64(path: &Path, symbol: &str, value: f64) -> Result<f64, String> {
    if !value.is_finite() {
        return Err("FFI input must be finite".into());
    }
    let library = unsafe { Library::open(path, symbol)? };
    let address = unsafe { platform::symbol(library.0, symbol)? };
    let function =
        unsafe { std::mem::transmute::<*mut c_void, unsafe extern "C" fn(f64) -> f64>(address) };
    let result = unsafe { function(value) };
    if result.is_finite() {
        Ok(result)
    } else {
        Err("FFI result must be finite".into())
    }
}
