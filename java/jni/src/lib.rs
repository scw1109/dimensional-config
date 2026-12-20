use dimensional_config::core::{self, deferred::DeferredConfig, FormatAdapter};
use jni::objects::{JClass, JObjectArray, JString};
use jni::sys::{jboolean, jint, jlong, jstring};
use jni::{jni_str, strings::JNIString, Env, EnvUnowned};
use std::collections::HashMap;
use std::panic::{catch_unwind, AssertUnwindSafe};
use std::path::Path;

#[derive(Clone)]
enum Handle {
    Deferred(DeferredConfig),
    Dimensional(core::DimensionalConfig),
    Selected(core::Config),
}

fn text(env: &mut Env<'_>, value: &JString<'_>) -> Result<String, String> {
    value
        .mutf8_chars(env)
        .map(Into::into)
        .map_err(|e| e.to_string())
}

fn boundary<T: Default>(
    env: &mut EnvUnowned<'_>,
    f: impl FnOnce(&mut Env<'_>) -> Result<T, String>,
) -> T {
    env.with_env(|env| -> jni::errors::Result<T> {
        Ok(match catch_unwind(AssertUnwindSafe(|| f(env))) {
            Ok(Ok(value)) => value,
            result => {
                let message = match result {
                    Ok(Err(message)) => message,
                    Err(_) => "Rust panic caught at JNI boundary".into(),
                    _ => unreachable!(),
                };
                // Do not replace a pending JNI exception (for example, allocation failure).
                if !env.exception_check() {
                    let _ = env.throw_new(
                        jni_str!("com/github/scw1109/config/ConfigException"),
                        JNIString::from(message),
                    );
                }
                T::default()
            }
        })
    })
    .resolve::<jni::errors::ThrowRuntimeExAndDefault>()
}

// These pointers are created only by this module. Java serializes every access
// and never passes a closed handle; each handle has exactly one Java owner.
unsafe fn handle<'a>(value: jlong) -> Result<&'a Handle, String> {
    (value as *const Handle)
        .as_ref()
        .ok_or_else(|| "null native handle".into())
}

fn boxed(value: Handle) -> jlong {
    Box::into_raw(Box::new(value)) as jlong
}

#[no_mangle]
pub extern "system" fn Java_com_github_scw1109_config_Native_load(
    mut env: EnvUnowned<'_>,
    _class: JClass<'_>,
    input: JString<'_>,
    format: jint,
    file: jboolean,
) -> jlong {
    boundary(&mut env, |env| {
        let input = text(env, &input)?;
        if format == 0 {
            let parsed = if file {
                DeferredConfig::parse_file(Path::new(&input))
            } else {
                DeferredConfig::parse(&input)
            }
            .map_err(|e| e.to_string())?;
            // Validate dimension definitions now without resolving substitutions.
            parsed.select(&HashMap::new()).map_err(|e| e.to_string())?;
            return Ok(boxed(Handle::Deferred(parsed)));
        }
        let adapter: Box<dyn FormatAdapter> = match format {
            1 => Box::new(core::JsonAdapter),
            2 => Box::new(core::TomlAdapter),
            3 => Box::new(core::YamlAdapter),
            _ => return Err("unknown format".into()),
        };
        let config = if file {
            adapter.parse_file(Path::new(&input))
        } else {
            adapter.parse(&input)
        }
        .map_err(|e| e.to_string())?;
        Ok(boxed(Handle::Dimensional(
            core::DimensionalConfig::from_config(config).map_err(|e| e.to_string())?,
        )))
    })
}

#[no_mangle]
pub extern "system" fn Java_com_github_scw1109_config_Native_copy(
    mut env: EnvUnowned<'_>,
    _class: JClass<'_>,
    value: jlong,
) -> jlong {
    boundary(&mut env, |_| Ok(boxed(unsafe { handle(value)? }.clone())))
}

#[no_mangle]
pub extern "system" fn Java_com_github_scw1109_config_Native_select(
    mut env: EnvUnowned<'_>,
    _class: JClass<'_>,
    value: jlong,
    keys: JObjectArray<'_, JString<'_>>,
    values: JObjectArray<'_, JString<'_>>,
) -> jlong {
    boundary(&mut env, |env| {
        let count = keys.len(env).map_err(|e| e.to_string())?;
        if count != values.len(env).map_err(|e| e.to_string())? {
            return Err("mismatched selector arrays".into());
        }
        let mut selected = HashMap::new();
        for i in 0..count {
            let key: JString = keys.get_element(env, i).map_err(|e| e.to_string())?;
            let value: JString = values.get_element(env, i).map_err(|e| e.to_string())?;
            selected.insert(text(env, &key)?, text(env, &value)?);
            env.delete_local_ref(key);
            env.delete_local_ref(value);
        }
        let config = match unsafe { handle(value)? } {
            Handle::Deferred(config) => config
                .select(&selected)
                .and_then(|config| config.resolve())
                .map_err(|e| e.to_string())?,
            Handle::Dimensional(config) => {
                let mut selector = config.selector();
                for (key, value) in &selected {
                    selector.set(key, value);
                }
                selector.get_config().map_err(|e| e.to_string())?
            }
            Handle::Selected(_) => return Err("not a dimensional configuration".into()),
        };
        Ok(boxed(Handle::Selected(config)))
    })
}

#[no_mangle]
pub extern "system" fn Java_com_github_scw1109_config_Native_get(
    mut env: EnvUnowned<'_>,
    _class: JClass<'_>,
    value: jlong,
    path: JString<'_>,
    kind: jint,
) -> jstring {
    boundary(&mut env, |env| {
        let path = text(env, &path)?;
        let parts: Vec<_> = path.split('.').collect();
        let Handle::Selected(config) = (unsafe { handle(value)? }) else {
            return Err("not a selected configuration".into());
        };
        let result = match kind {
            0 => config.get_string(&parts),
            1 => config.get_i64(&parts).map(|v| v.to_string()),
            2 => config.get_f64(&parts).map(|v| {
                if v.is_nan() {
                    "NaN".into()
                } else if v == f64::INFINITY {
                    "Infinity".into()
                } else if v == f64::NEG_INFINITY {
                    "-Infinity".into()
                } else {
                    v.to_string()
                }
            }),
            3 => config.get_bool(&parts).map(|v| v.to_string()),
            _ => return Err("unknown accessor".into()),
        }
        .map_err(|e| e.to_string())?;
        Ok(env
            .new_string(result)
            .map_err(|e| e.to_string())?
            .into_raw())
    })
}

#[no_mangle]
pub extern "system" fn Java_com_github_scw1109_config_Native_free(
    mut env: EnvUnowned<'_>,
    _class: JClass<'_>,
    value: jlong,
) {
    boundary::<()>(&mut env, |_| {
        if value != 0 {
            unsafe { drop(Box::from_raw(value as *mut Handle)) };
        }
        Ok(())
    });
}
