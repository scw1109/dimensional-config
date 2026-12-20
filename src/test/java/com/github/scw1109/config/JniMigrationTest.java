package com.github.scw1109.config;

import org.junit.Test;
import static org.junit.Assert.*;

public class JniMigrationTest {
    @Test public void nativeArrayValidationAndUnicodeErrors() {
        try {
            Native.select(0, new String[] {"a"}, new String[0]);
            fail("mismatched arrays must throw");
        } catch (ConfigException expected) {
            assertTrue(expected.getMessage().contains("mismatched selector arrays"));
        }
        try {
            Native.select(0, new String[] {"😀"}, new String[] {"中文"});
            fail("null handle must throw");
        } catch (ConfigException expected) {
            assertTrue(expected.getMessage().contains("null native handle"));
        }
        try (DimensionalConfig config = DimensionalConfig.fromString("x=\"中文😀\"");
             DimensionalConfigSelector selector = config.selector()) {
            for (int i = 0; i < 200; i++) {
                selector.set("unknown" + i, "中文😀");
            }
            try (SelectedConfig result = selector.getConfig()) {
                assertEquals("中文😀", result.getString("x"));
                try {
                    result.getString("missing😀");
                    fail("missing path must throw");
                } catch (ConfigException expected) {
                    assertTrue(expected.getMessage().contains("missing😀"));
                }
            }
        }
    }
}
