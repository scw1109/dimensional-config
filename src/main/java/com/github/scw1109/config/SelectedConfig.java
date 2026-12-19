package com.github.scw1109.config;

import java.util.Objects;

/** Immutable resolved snapshot with scalar accessors. Paths are dot-separated literal segments. */
public final class SelectedConfig implements AutoCloseable {
    private long handle;

    SelectedConfig(long handle) { this.handle = handle; }

    private synchronized String get(String path, int type) {
        if (handle == 0) throw new IllegalStateException("selected configuration is closed");
        return Native.get(handle, Objects.requireNonNull(path, "path"), type);
    }

    public String getString(String path) { return get(path, 0); }
    public long getLong(String path) { return Long.parseLong(get(path, 1)); }
    public double getDouble(String path) { return Double.parseDouble(get(path, 2)); }
    public boolean getBoolean(String path) { return Boolean.parseBoolean(get(path, 3)); }

    @Override public synchronized void close() {
        if (handle != 0) {
            Native.free(handle);
            handle = 0;
        }
    }
}
