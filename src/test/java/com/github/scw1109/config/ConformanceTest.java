package com.github.scw1109.config;

import org.junit.Test;
import java.nio.charset.StandardCharsets;
import java.nio.file.Files;
import java.nio.file.Path;
import java.nio.file.Paths;
import static org.junit.Assert.*;

public class ConformanceTest {
    private static final Path FIXTURES = Paths.get("rust/tests/fixtures");

    @Test public void sixDimensionsAndWeightedComposition() {
        String[][] cases = {
            {"environment", "prod", "staging", "dev"},
            {"cluster", "us-west-1", "us-east-1", "eu-west-2"},
            {"locale", "en-US", "en-GB", "zh-TW"},
            {"tenant", "client-1", "client-2"},
            {"canary", "normal", "canary-1", "canary-10", "canary-25", "canary-50", "canary-75"},
            {"bucket", "normal", "bucket-1", "bucket-2"}
        };
        try (DimensionalConfig config = DimensionalConfig.fromFile(FIXTURES.resolve("scenarios/all.conf"))) {
            for (String[] scenario : cases) {
                try (DimensionalConfigSelector selector = config.selector()) {
                    try (SelectedConfig base = selector.getConfig()) {
                        assertEquals("default", base.getString("app." + scenario[0]));
                    }
                    for (int i = 1; i < scenario.length; i++) {
                        selector.set(scenario[0], scenario[i]);
                        try (SelectedConfig result = selector.getConfig()) {
                            assertEquals(scenario[i], result.getString("app." + scenario[0]));
                            assertEquals("base", result.getString("app.retained"));
                        }
                    }
                }
            }
            try (DimensionalConfigSelector selector = config.selector()) {
                selector.set("environment", "prod").set("cluster", "us-west-1");
                try (SelectedConfig selected = selector.getConfig()) {
                    assertEquals("environment", selected.getString("app.winner"));
                }
                selector.set("locale", "en-GB").set("tenant", "client-1")
                        .set("canary", "canary-25").set("bucket", "bucket-2");
                try (SelectedConfig selected = selector.getConfig()) {
                    assertEquals("combined", selected.getString("app.winner"));
                    assertEquals("bucket-2", selected.getString("app.bucket"));
                }
            }
        }
    }

    @Test public void crossFormatFixtureConformance() {
        Format[] formats = Format.values();
        String[] extensions = {"conf", "json", "toml", "yaml"};
        String[][] cases = {{"dev", "us", "base", "8000"}, {"prod", "us", "production", "8000"},
                {"dev", "eu", "base", "9000"}, {"prod", "eu", "combined", "9000"}};
        for (int i = 0; i < formats.length; i++) {
            try (DimensionalConfig config = DimensionalConfig.fromFile(
                    FIXTURES.resolve("formats/conformance." + extensions[i]), formats[i])) {
                for (String[] scenario : cases) {
                    try (DimensionalConfigSelector selector = config.selector()) {
                        selector.set("env", scenario[0]).set("region", scenario[1]);
                        try (SelectedConfig result = selector.getConfig()) {
                            assertEquals(scenario[2], result.getString("app.name"));
                            assertEquals(Long.parseLong(scenario[3]), result.getLong("app.port"));
                            assertTrue(result.getBoolean("app.enabled"));
                            assertEquals("retained", result.getString("app.nested.keep"));
                        }
                    }
                }
            }
        }
    }

    @Test public void selectionBeforeSubstitutionAndIndependentSnapshots() {
        String input = "dimensions { dimension-keys=[env], available-dimensions { env=[prod] } }\n"
                + "host=base\nurl=${host}\n\"dimension:env=prod\" { host=production }\n";
        DimensionalConfig config = DimensionalConfig.fromString(input);
        DimensionalConfigSelector a = config.selector();
        DimensionalConfigSelector b = config.selector();
        config.close();
        a.set("env", "prod");
        try (SelectedConfig selected = a.getConfig(); SelectedConfig base = b.getConfig()) {
            assertEquals("production", selected.getString("url"));
            assertEquals("base", base.getString("url"));
            a.set("env", "unknown");
            assertEquals("production", selected.getString("url"));
            try (SelectedConfig unknown = a.getConfig()) {
                assertEquals("base", unknown.getString("url"));
            }
        } finally {
            a.close();
            b.close();
        }
    }

    @Test public void includesUnicodeAndScalars() throws Exception {
        Path directory = Files.createTempDirectory("dimensional-jni");
        Path root = directory.resolve("root.conf");
        Path fragment = directory.resolve("part.conf");
        try {
            Files.write(fragment, "name=\"中文😀\"\nnumber=42\nratio=1.25\nenabled=true".getBytes(StandardCharsets.UTF_8));
            Files.write(root, "include \"part.conf\"\n".getBytes(StandardCharsets.UTF_8));
            try (DimensionalConfig config = DimensionalConfig.fromFile(root);
                 DimensionalConfigSelector selector = config.selector();
                 SelectedConfig result = selector.getConfig()) {
                assertEquals("中文😀", result.getString("name"));
                assertEquals(42L, result.getLong("number"));
                assertEquals(1.25, result.getDouble("ratio"), 0.0);
                assertTrue(result.getBoolean("enabled"));
            }
        } finally {
            Files.deleteIfExists(root);
            Files.deleteIfExists(fragment);
            Files.deleteIfExists(directory);
        }
    }

    @Test public void errorsAndLifetime() {
        try {
            DimensionalConfig.fromString("{broken", Format.JSON);
            fail("invalid JSON");
        } catch (ConfigException expected) {
            assertTrue(expected.getMessage().contains("JSON"));
        }
        DimensionalConfig config = DimensionalConfig.fromString("x=hello");
        DimensionalConfigSelector selector = config.selector();
        SelectedConfig result = selector.getConfig();
        try {
            result.getLong("x");
            fail("wrong type");
        } catch (ConfigException expected) {
            assertNotNull(expected.getMessage());
        }
        try {
            result.getString("absent");
            fail("missing path");
        } catch (ConfigException expected) {
            assertNotNull(expected.getMessage());
        }
        result.close(); result.close();
        selector.close(); selector.close();
        config.close(); config.close();
        try {
            result.getString("x");
            fail("closed");
        } catch (IllegalStateException expected) {
            assertNotNull(expected.getMessage());
        }
    }

    @Test public void unresolvedAndNoDimensionCases() {
        try (DimensionalConfig config = DimensionalConfig.fromString("x=${not_defined}");
             DimensionalConfigSelector selector = config.selector()) {
            try {
                selector.getConfig();
                fail("unresolved substitution");
            } catch (ConfigException expected) {
                assertNotNull(expected.getMessage());
            }
        }
        try (DimensionalConfig config = DimensionalConfig.fromString("x=\"a😀b\"");
             DimensionalConfigSelector selector = config.selector()) {
            selector.set("not-a-dimension", "😀");
            try (SelectedConfig result = selector.getConfig()) {
                assertEquals("a😀b", result.getString("x"));
            }
        }
    }
}
