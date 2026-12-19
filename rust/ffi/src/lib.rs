//! C ABI. See README.md for pointer validity and ownership requirements.
#![allow(clippy::missing_safety_doc)]

use dimensional_config::core::{self, FormatAdapter};
use std::cell::RefCell;
use std::collections::HashMap;
use std::ffi::{c_char, CStr, CString};
use std::panic::{catch_unwind, AssertUnwindSafe};
use std::path::Path;
use std::ptr;

/// Input formats. Function parameters are integers to safely reject unknown values.
#[repr(i32)]
pub enum DcFormat {
    Hocon = 0,
    Json = 1,
    Toml = 2,
    Yaml = 3,
}

#[repr(i32)]
pub enum DcStatus {
    Ok = 0,
    InvalidArgument = 1,
    LoadError = 2,
    AccessError = 3,
    Panic = 4,
}

pub struct DcHandle {
    config: core::DimensionalConfig,
    values: HashMap<String, String>,
}

thread_local! {
    static LAST_ERROR: RefCell<CString> = RefCell::new(CString::default());
}

type Failure = (DcStatus, String);
type Result<T> = std::result::Result<T, Failure>;

fn fail(code: DcStatus, text: impl ToString) -> Failure {
    (code, text.to_string())
}

fn boundary(f: impl FnOnce() -> Result<()>) -> DcStatus {
    match catch_unwind(AssertUnwindSafe(f)) {
        Ok(Ok(())) => {
            LAST_ERROR.with(|e| *e.borrow_mut() = CString::default());
            DcStatus::Ok
        }
        Ok(Err((code, message))) => {
            LAST_ERROR.with(|e| {
                *e.borrow_mut() = CString::new(message.replace('\0', "\\0")).unwrap_or_default()
            });
            code
        }
        Err(_) => {
            LAST_ERROR.with(|e| *e.borrow_mut() = c"Rust panic caught at FFI boundary".to_owned());
            DcStatus::Panic
        }
    }
}

unsafe fn text<'a>(p: *const c_char) -> Result<&'a str> {
    if p.is_null() {
        return Err(fail(DcStatus::InvalidArgument, "null string"));
    }
    CStr::from_ptr(p)
        .to_str()
        .map_err(|e| fail(DcStatus::InvalidArgument, e))
}

unsafe fn output<'a, T>(p: *mut T) -> Result<&'a mut T> {
    p.as_mut()
        .ok_or_else(|| fail(DcStatus::InvalidArgument, "null output or handle"))
}

fn adapter(format: i32) -> Result<Box<dyn FormatAdapter>> {
    match format {
        0 => Ok(Box::new(core::HoconAdapter)),
        1 => Ok(Box::new(core::JsonAdapter)),
        2 => Ok(Box::new(core::TomlAdapter)),
        3 => Ok(Box::new(core::YamlAdapter)),
        _ => Err(fail(DcStatus::InvalidArgument, "unknown format")),
    }
}

unsafe fn load(
    input: *const c_char,
    format: i32,
    out: *mut *mut DcHandle,
    file: bool,
) -> Result<()> {
    let out = output(out)?;
    *out = ptr::null_mut();
    let input = text(input)?;
    let adapter = adapter(format)?;
    let parsed = if file {
        adapter.parse_file(Path::new(input))
    } else {
        adapter.parse(input)
    }
    .map_err(|e| fail(DcStatus::LoadError, e))?;
    let config =
        core::DimensionalConfig::from_config(parsed).map_err(|e| fail(DcStatus::LoadError, e))?;
    *out = Box::into_raw(Box::new(DcHandle {
        config,
        values: HashMap::new(),
    }));
    Ok(())
}

#[no_mangle]
pub unsafe extern "C" fn dc_load_string(
    input: *const c_char,
    format: i32,
    out: *mut *mut DcHandle,
) -> DcStatus {
    boundary(|| load(input, format, out, false))
}

#[no_mangle]
pub unsafe extern "C" fn dc_load_file(
    path: *const c_char,
    format: i32,
    out: *mut *mut DcHandle,
) -> DcStatus {
    boundary(|| load(path, format, out, true))
}

#[no_mangle]
pub unsafe extern "C" fn dc_selector_set(
    handle: *mut DcHandle,
    key: *const c_char,
    value: *const c_char,
) -> DcStatus {
    boundary(|| {
        let handle = output(handle)?;
        handle
            .values
            .insert(text(key)?.to_owned(), text(value)?.to_owned());
        Ok(())
    })
}

#[no_mangle]
pub unsafe extern "C" fn dc_selector_new(
    handle: *mut DcHandle,
    out: *mut *mut DcHandle,
) -> DcStatus {
    boundary(|| {
        let out = output(out)?;
        *out = ptr::null_mut();
        let handle = output(handle)?;
        *out = Box::into_raw(Box::new(DcHandle {
            config: handle.config.clone(),
            values: HashMap::new(),
        }));
        Ok(())
    })
}

fn json_value(value: &core::Value) -> std::result::Result<serde_json::Value, String> {
    Ok(match value {
        core::Value::Null => serde_json::Value::Null,
        core::Value::Bool(v) => (*v).into(),
        core::Value::Number(v) => serde_json::Value::Number(
            v.parse()
                .map_err(|e| format!("invalid JSON number {v}: {e}"))?,
        ),
        core::Value::String(v) => v.clone().into(),
        core::Value::Array(v) => serde_json::Value::Array(
            v.iter()
                .map(json_value)
                .collect::<std::result::Result<_, _>>()?,
        ),
        core::Value::Object(v) => serde_json::Value::Object(
            v.iter()
                .map(|(k, v)| Ok((k.to_owned(), json_value(v)?)))
                .collect::<std::result::Result<_, String>>()?,
        ),
    })
}

#[no_mangle]
pub unsafe extern "C" fn dc_get_json(handle: *mut DcHandle, out: *mut *mut c_char) -> DcStatus {
    boundary(|| {
        let out = output(out)?;
        *out = ptr::null_mut();
        let config = selected(handle)?;
        let value = json_value(&core::Value::Object(config.root().clone()))
            .map_err(|e| fail(DcStatus::AccessError, e))?;
        let json = serde_json::to_string(&value).map_err(|e| fail(DcStatus::AccessError, e))?;
        *out = CString::new(json)
            .map_err(|e| fail(DcStatus::AccessError, e))?
            .into_raw();
        Ok(())
    })
}

unsafe fn selected(handle: *mut DcHandle) -> Result<core::Config> {
    let handle = output(handle)?;
    let mut selector = handle.config.selector();
    for (key, value) in &handle.values {
        selector.set(key, value);
    }
    selector
        .get_config()
        .map_err(|e| fail(DcStatus::AccessError, e))
}

#[no_mangle]
pub unsafe extern "C" fn dc_get_i64(
    handle: *mut DcHandle,
    path: *const c_char,
    out: *mut i64,
) -> DcStatus {
    boundary(|| {
        let out = output(out)?;
        let path = text(path)?;
        *out = selected(handle)?
            .get_i64(&path.split('.').collect::<Vec<_>>())
            .map_err(|e| fail(DcStatus::AccessError, e))?;
        Ok(())
    })
}

#[no_mangle]
pub unsafe extern "C" fn dc_get_f64(
    handle: *mut DcHandle,
    path: *const c_char,
    out: *mut f64,
) -> DcStatus {
    boundary(|| {
        let out = output(out)?;
        let path = text(path)?;
        *out = selected(handle)?
            .get_f64(&path.split('.').collect::<Vec<_>>())
            .map_err(|e| fail(DcStatus::AccessError, e))?;
        Ok(())
    })
}

#[no_mangle]
pub unsafe extern "C" fn dc_get_bool(
    handle: *mut DcHandle,
    path: *const c_char,
    out: *mut bool,
) -> DcStatus {
    boundary(|| {
        let out = output(out)?;
        let path = text(path)?;
        *out = selected(handle)?
            .get_bool(&path.split('.').collect::<Vec<_>>())
            .map_err(|e| fail(DcStatus::AccessError, e))?;
        Ok(())
    })
}

#[no_mangle]
pub unsafe extern "C" fn dc_get_string(
    handle: *mut DcHandle,
    path: *const c_char,
    out: *mut *mut c_char,
) -> DcStatus {
    boundary(|| {
        let out = output(out)?;
        *out = ptr::null_mut();
        let path = text(path)?;
        let config = selected(handle)?;
        let value = config
            .get_string(&path.split('.').collect::<Vec<_>>())
            .map_err(|e| fail(DcStatus::AccessError, e))?;
        *out = CString::new(value)
            .map_err(|_| fail(DcStatus::AccessError, "string contains NUL"))?
            .into_raw();
        Ok(())
    })
}

#[no_mangle]
pub extern "C" fn dc_error_message() -> *const c_char {
    // The thread-local value cannot be mutably borrowed by another API call here.
    catch_unwind(|| LAST_ERROR.with(|e| e.borrow().as_ptr())).unwrap_or(ptr::null())
}

#[no_mangle]
pub unsafe extern "C" fn dc_handle_free(handle: *mut DcHandle) {
    let _ = catch_unwind(AssertUnwindSafe(|| {
        if !handle.is_null() {
            drop(Box::from_raw(handle));
        }
    }));
}

#[no_mangle]
pub unsafe extern "C" fn dc_string_free(value: *mut c_char) {
    let _ = catch_unwind(AssertUnwindSafe(|| {
        if !value.is_null() {
            drop(CString::from_raw(value));
        }
    }));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn catches_panics_and_exposes_thread_local_diagnostics() {
        assert!(matches!(
            boundary(|| panic!("intentional test panic")),
            DcStatus::Panic
        ));
        unsafe {
            assert_eq!(
                CStr::from_ptr(dc_error_message()).to_str().unwrap(),
                "Rust panic caught at FFI boundary"
            );
        }
        std::thread::spawn(|| unsafe {
            assert_eq!(CStr::from_ptr(dc_error_message()).to_bytes(), b"");
        })
        .join()
        .unwrap();
        assert!(matches!(boundary(|| Ok(())), DcStatus::Ok));
        unsafe {
            assert_eq!(CStr::from_ptr(dc_error_message()).to_bytes(), b"");
        }
    }
}
