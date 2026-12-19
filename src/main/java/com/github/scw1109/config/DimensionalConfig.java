package com.github.scw1109.config;

import java.nio.file.Path;
import java.util.Objects;

/** An immutable parsed configuration. Close it when no longer needed. */
public final class DimensionalConfig implements AutoCloseable {
    private long handle;

    private DimensionalConfig(long handle) {
        this.handle = handle;
    }

    public static DimensionalConfig fromString(String input) {
        return fromString(input, Format.HOCON);
    }

    public static DimensionalConfig fromString(String input, Format format) {
        return new DimensionalConfig(Native.load(Objects.requireNonNull(input, "input"),
                Objects.requireNonNull(format, "format").ordinal(), false));
    }

    public static DimensionalConfig fromFile(Path path) {
        return fromFile(path, Format.HOCON);
    }

    public static DimensionalConfig fromFile(Path path, Format format) {
        return new DimensionalConfig(Native.load(Objects.requireNonNull(path, "path").toString(),
                Objects.requireNonNull(format, "format").ordinal(), true));
    }

    /** The selector owns an independent snapshot and survives closing this object. */
    public synchronized DimensionalConfigSelector selector() {
        ensureOpen();
        return new DimensionalConfigSelector(Native.copy(handle));
    }

    private void ensureOpen() {
        if (handle == 0) throw new IllegalStateException("configuration is closed");
    }

    @Override public synchronized void close() {
        if (handle != 0) {
            Native.free(handle);
            handle = 0;
        }
    }
}
