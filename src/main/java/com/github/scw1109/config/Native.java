package com.github.scw1109.config;

final class Native {
    static {
        String explicit = System.getProperty("dimensional.config.native");
        if (explicit == null) {
            System.loadLibrary("dimensional_config_jni");
        } else {
            System.load(explicit);
        }
    }

    private Native() {}
    static native long load(String input, int format, boolean file);
    static native long copy(long handle);
    static native long select(long handle, String[] keys, String[] values);
    static native String get(long handle, String path, int type);
    static native void free(long handle);
}
