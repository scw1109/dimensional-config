package com.github.scw1109.config;

import java.util.LinkedHashMap;
import java.util.Map;
import java.util.Objects;

/** Mutable selection over an independent configuration snapshot. */
public final class DimensionalConfigSelector implements AutoCloseable {
    private long handle;
    private final Map<String, String> values = new LinkedHashMap<>();

    DimensionalConfigSelector(long handle) { this.handle = handle; }

    public synchronized DimensionalConfigSelector set(String dimension, String value) {
        ensureOpen();
        values.put(Objects.requireNonNull(dimension, "dimension"), Objects.requireNonNull(value, "value"));
        return this;
    }

    /** Resolve the current selection into an independent immutable snapshot. */
    public synchronized SelectedConfig getConfig() {
        ensureOpen();
        return new SelectedConfig(Native.select(handle, values.keySet().toArray(new String[0]),
                values.values().toArray(new String[0])));
    }

    private void ensureOpen() {
        if (handle == 0) throw new IllegalStateException("selector is closed");
    }

    @Override public synchronized void close() {
        if (handle != 0) {
            Native.free(handle);
            handle = 0;
        }
    }
}
