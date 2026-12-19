package com.github.scw1109.config;

/** A parsing, selection or access error reported by the Rust core. */
public class ConfigException extends RuntimeException {
    public ConfigException(String message) {
        super(message);
    }
}
