// PyO3 0.22 macros generate conversions flagged by newer Clippy versions.
#![allow(clippy::useless_conversion)]

use ::dimensional_config::{
    core::Value, Config as RustConfig, DimensionalConfig as RustDimensional,
};
use pyo3::exceptions::PyValueError;
use pyo3::prelude::*;
use pyo3::types::{PyDict, PyList};
use std::collections::HashMap;

fn error(e: impl std::fmt::Display) -> PyErr {
    PyValueError::new_err(e.to_string())
}

fn to_python(py: Python<'_>, value: &Value) -> PyResult<PyObject> {
    Ok(match value {
        Value::Null => py.None(),
        Value::Bool(v) => v.into_py(py),
        Value::String(v) => v.into_py(py),
        Value::Number(v) => {
            let builtins = py.import_bound("builtins")?;
            if v.contains(['.', 'e', 'E']) {
                builtins.getattr("float")?.call1((v,))?.unbind()
            } else {
                builtins.getattr("int")?.call1((v,))?.unbind()
            }
        }
        Value::Array(values) => {
            let list = PyList::empty_bound(py);
            for value in values {
                list.append(to_python(py, value)?)?;
            }
            list.into_any().unbind()
        }
        Value::Object(values) => {
            let dict = PyDict::new_bound(py);
            for (key, value) in values.iter() {
                dict.set_item(key, to_python(py, value)?)?;
            }
            dict.into_any().unbind()
        }
    })
}

#[pyclass(name = "DimensionalConfig")]
struct Dimensional {
    inner: RustDimensional,
}

#[pymethods]
impl Dimensional {
    fn selector(&self) -> Selector {
        Selector {
            inner: self.inner.clone(),
            values: HashMap::new(),
        }
    }
}

#[pyclass]
struct Selector {
    inner: RustDimensional,
    values: HashMap<String, String>,
}

#[pymethods]
impl Selector {
    fn set(mut slf: PyRefMut<'_, Self>, key: String, value: String) -> PyRefMut<'_, Self> {
        slf.values.insert(key, value);
        slf
    }

    fn get_config(&self) -> PyResult<Configuration> {
        let mut selector = self.inner.selector();
        for (key, value) in &self.values {
            selector.set(key, value);
        }
        Ok(Configuration {
            inner: selector.get_config().map_err(error)?,
        })
    }
}

#[pyclass(name = "Config")]
struct Configuration {
    inner: RustConfig,
}

#[pymethods]
impl Configuration {
    fn has(&self, path: &str) -> bool {
        self.inner.has(path)
    }
    fn get_string(&self, path: &str) -> PyResult<String> {
        self.inner.get_string(path).map_err(error)
    }
    fn get_int(&self, path: &str) -> PyResult<i64> {
        self.inner.get_i64(path).map_err(error)
    }
    fn get_float(&self, path: &str) -> PyResult<f64> {
        self.inner.get_f64(path).map_err(error)
    }
    fn get_bool(&self, path: &str) -> PyResult<bool> {
        self.inner.get_bool(path).map_err(error)
    }
    fn get_config(&self, path: &str) -> PyResult<Self> {
        Ok(Self {
            inner: self.inner.get_config(path).map_err(error)?,
        })
    }
    fn get_list(&self, py: Python<'_>, path: &str) -> PyResult<PyObject> {
        to_python(py, &Value::Array(self.inner.get_list(path).map_err(error)?))
    }
    fn to_dict(&self, py: Python<'_>) -> PyResult<PyObject> {
        // Resolve first: an unresolved value must not silently disappear.
        let config = self.inner.resolve().map_err(error)?;
        let dict = PyDict::new_bound(py);
        for key in config.keys() {
            let path = format!("\"{}\"", key.replace('\\', "\\\\").replace('"', "\\\""));
            let value = config.get(&path).ok_or_else(|| error("unresolved value"))?;
            dict.set_item(key, to_python(py, &value)?)?;
        }
        Ok(dict.into_any().unbind())
    }
}

#[pyfunction]
#[pyo3(signature = (path, *, unresolved=false))]
fn load(path: std::path::PathBuf, unresolved: bool) -> PyResult<Dimensional> {
    let inner = if unresolved {
        RustDimensional::from_file_unresolved(path)
    } else {
        RustDimensional::from_file(path)
    };
    Ok(Dimensional {
        inner: inner.map_err(error)?,
    })
}

#[pyfunction]
#[pyo3(signature = (text, *, unresolved=false))]
fn loads(text: &str, unresolved: bool) -> PyResult<Dimensional> {
    let inner = if unresolved {
        RustDimensional::from_string_unresolved(text)
    } else {
        RustDimensional::from_string(text)
    };
    Ok(Dimensional {
        inner: inner.map_err(error)?,
    })
}

#[pymodule]
fn dimensional_config(module: &Bound<'_, PyModule>) -> PyResult<()> {
    module.add_class::<Dimensional>()?;
    module.add_class::<Selector>()?;
    module.add_class::<Configuration>()?;
    module.add_function(wrap_pyfunction!(load, module)?)?;
    module.add_function(wrap_pyfunction!(loads, module)?)?;
    Ok(())
}
