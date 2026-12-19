// Package dimensionalconfig provides Go access to the Rust dimensional config C ABI.
package dimensionalconfig

/*
#cgo CFLAGS: -I${SRCDIR}/../rust/ffi/include
#cgo linux LDFLAGS: -L${SRCDIR}/../rust/ffi/target/release -ldimensional_config_ffi -Wl,-rpath,${SRCDIR}/../rust/ffi/target/release
#cgo darwin LDFLAGS: -L${SRCDIR}/../rust/ffi/target/release -ldimensional_config_ffi -Wl,-rpath,${SRCDIR}/../rust/ffi/target/release
#include "dimensional_config.h"
*/
import "C"

import (
	"bytes"
	"encoding/json"
	"errors"
	"fmt"
	"runtime"
	"strings"
	"sync"
	"unicode/utf8"
	"unsafe"
)

// Format identifies the input syntax.
type Format int32

const (
	HOCON Format = iota
	JSON
	TOML
	YAML
)

// Error contains a C ABI status and its diagnostic.
type Error struct {
	Status  int
	Message string
}

func (e *Error) Error() string {
	return fmt.Sprintf("dimensional config (%d): %s", e.Status, e.Message)
}

// call pins the goroutine: the ABI diagnostic belongs to the calling OS thread.
func call(f func() C.DcStatus) error {
	runtime.LockOSThread()
	defer runtime.UnlockOSThread()
	status := f()
	if status == C.DcStatus_Ok {
		return nil
	}
	return &Error{int(status), C.GoString(C.dc_error_message())}
}
func ctext(s string) (*C.char, error) {
	if !utf8.ValidString(s) || strings.IndexByte(s, 0) >= 0 {
		return nil, errors.New("input must be UTF-8 without NUL")
	}
	return C.CString(s), nil
}

// Config owns a native handle. Close it when finished.
type Config struct {
	mu     sync.Mutex
	handle *C.DcHandle
}

// Load reads a file using the specified format; HOCON includes are relative to the file.
func Load(path string, format Format) (*Config, error) { return load(path, format, true) }

// LoadString parses configuration text.
func LoadString(input string, format Format) (*Config, error) { return load(input, format, false) }
func load(input string, format Format, file bool) (*Config, error) {
	s, err := ctext(input)
	if err != nil {
		return nil, err
	}
	defer C.free(unsafe.Pointer(s))
	var h *C.DcHandle
	err = call(func() C.DcStatus {
		if file {
			return C.dc_load_file(s, C.int32_t(format), &h)
		}
		return C.dc_load_string(s, C.int32_t(format), &h)
	})
	if err != nil {
		return nil, err
	}
	return &Config{handle: h}, nil
}

// Close releases the native handle. It is safe to call repeatedly.
func (c *Config) Close() {
	if c == nil {
		return
	}
	c.mu.Lock()
	defer c.mu.Unlock()
	if c.handle != nil {
		C.dc_handle_free(c.handle)
		c.handle = nil
	}
}
func (c *Config) withHandle(f func(*C.DcHandle) error) error {
	if c == nil {
		return errors.New("nil config")
	}
	c.mu.Lock()
	defer c.mu.Unlock()
	if c.handle == nil {
		return errors.New("config is closed")
	}
	return f(c.handle)
}

// Selector returns an independent selector, which must also be closed.
func (c *Config) Selector() (*Config, error) {
	var h *C.DcHandle
	err := c.withHandle(func(p *C.DcHandle) error { return call(func() C.DcStatus { return C.dc_selector_new(p, &h) }) })
	if err != nil {
		return nil, err
	}
	return &Config{handle: h}, nil
}

// Set replaces a dimension value. Unknown dimensions and values are ignored by the core.
func (c *Config) Set(key, value string) error {
	k, err := ctext(key)
	if err != nil {
		return err
	}
	defer C.free(unsafe.Pointer(k))
	v, err := ctext(value)
	if err != nil {
		return err
	}
	defer C.free(unsafe.Pointer(v))
	return c.withHandle(func(h *C.DcHandle) error { return call(func() C.DcStatus { return C.dc_selector_set(h, k, v) }) })
}
func (c *Config) pathCall(path string, f func(*C.DcHandle, *C.char) error) error {
	p, err := ctext(path)
	if err != nil {
		return err
	}
	defer C.free(unsafe.Pointer(p))
	return c.withHandle(func(h *C.DcHandle) error { return f(h, p) })
}

// GetInt returns a signed 64-bit integer at a dot-separated path.
func (c *Config) GetInt(path string) (int64, error) {
	var v C.int64_t
	err := c.pathCall(path, func(h *C.DcHandle, p *C.char) error { return call(func() C.DcStatus { return C.dc_get_i64(h, p, &v) }) })
	return int64(v), err
}

// GetFloat returns a floating-point value.
func (c *Config) GetFloat(path string) (float64, error) {
	var v C.double
	err := c.pathCall(path, func(h *C.DcHandle, p *C.char) error { return call(func() C.DcStatus { return C.dc_get_f64(h, p, &v) }) })
	return float64(v), err
}

// GetBool returns a boolean.
func (c *Config) GetBool(path string) (bool, error) {
	var v C.bool
	err := c.pathCall(path, func(h *C.DcHandle, p *C.char) error {
		return call(func() C.DcStatus { return C.dc_get_bool(h, p, &v) })
	})
	return bool(v), err
}

// GetString returns a string, following the core's scalar coercion rules.
func (c *Config) GetString(path string) (string, error) {
	var v *C.char
	err := c.pathCall(path, func(h *C.DcHandle, p *C.char) error {
		return call(func() C.DcStatus { return C.dc_get_string(h, p, &v) })
	})
	if err != nil {
		return "", err
	}
	defer C.dc_string_free(v)
	return C.GoString(v), nil
}

// ToMap returns a deep copy of the selected tree. Numbers are json.Number to preserve precision.
func (c *Config) ToMap() (map[string]any, error) {
	var v *C.char
	err := c.withHandle(func(h *C.DcHandle) error { return call(func() C.DcStatus { return C.dc_get_json(h, &v) }) })
	if err != nil {
		return nil, err
	}
	defer C.dc_string_free(v)
	decoder := json.NewDecoder(bytes.NewBufferString(C.GoString(v)))
	decoder.UseNumber()
	var result map[string]any
	if err := decoder.Decode(&result); err != nil {
		return nil, err
	}
	return result, nil
}
