package com.github.scw1109.config;

import com.google.gson.JsonArray;
import com.google.gson.JsonElement;
import com.google.gson.JsonObject;
import com.google.gson.JsonParser;
import org.junit.Test;

import java.io.Reader;
import java.nio.charset.StandardCharsets;
import java.nio.file.Files;
import java.nio.file.Path;
import java.nio.file.Paths;
import java.util.Map;
import java.util.HashSet;
import java.util.Set;

import static org.junit.Assert.*;

public class SharedCorpusTest {
    private static final Path ROOT = Paths.get("tests/conformance");

    @Test public void sharedCases() throws Exception {
        JsonArray cases;
        try (Reader reader = Files.newBufferedReader(ROOT.resolve("cases.json"), StandardCharsets.UTF_8)) {
            cases = JsonParser.parseReader(reader).getAsJsonArray();
        }
        assertEquals("unexpected case count", 10, cases.size());
        int skippedArrays = 0;
        Set<String> seen = new HashSet<>();
        for (JsonElement element : cases) {
            JsonObject c = element.getAsJsonObject();
            String id = c.get("id").getAsString();
            assertTrue("duplicate case ID: " + id, seen.add(id));
            Format format = Format.valueOf(c.get("format").getAsString().toUpperCase());
            try (DimensionalConfig config = DimensionalConfig.fromFile(
                    ROOT.resolve(c.get("fixture").getAsString()), format);
                 DimensionalConfigSelector selector = config.selector()) {
                for (Map.Entry<String, JsonElement> pair : c.getAsJsonObject("selector").entrySet()) {
                    selector.set(pair.getKey(), pair.getValue().getAsString());
                }
                try (SelectedConfig selected = selector.getConfig()) {
                    if (c.has("error_contains")) fail(id + ": expected error");
                    JsonElement expected = c.has("expected") ? c.get("expected") : c.getAsJsonArray("expected_any").get(0);
                    if (c.has("expected_any")) {
                        boolean matched = false;
                        for (JsonElement option : c.getAsJsonArray("expected_any")) {
                            try {
                                compareScalars(selected, id, "", option, false);
                                expected = option;
                                matched = true;
                                break;
                            } catch (AssertionError mismatch) {
                                // Equal ranks have no guaranteed winner.
                            }
                        }
                        assertTrue(id + ": no expected tie outcome matched", matched);
                    }
                    skippedArrays += compareScalars(selected, id, "", expected, true);
                    if (c.has("getter_error")) {
                        JsonObject check = c.getAsJsonObject("getter_error");
                        try {
                            selected.getLong(check.get("path").getAsString());
                            fail(id + ": expected getter error");
                        } catch (ConfigException error) {
                            assertTrue(error.getMessage(), error.getMessage().contains(check.get("contains").getAsString()));
                        }
                    }
                }
            } catch (ConfigException error) {
                assertTrue(id + ": unexpected error " + error, c.has("error_contains"));
                boolean matched = false;
                for (JsonElement text : c.getAsJsonArray("error_contains")) {
                    matched |= error.getMessage().toLowerCase().contains(text.getAsString().toLowerCase());
                }
                assertTrue(id + ": unexpected error " + error, matched);
            }
        }
        assertEquals("unexpected Java array coverage gap", 5, skippedArrays);
        System.out.println("Shared corpus: 0 cases skipped; " + skippedArrays
                + " array comparisons skipped (Java exposes scalar getters only)");
    }

    private int compareScalars(SelectedConfig selected, String id, String path, JsonElement expected, boolean report) {
        if (expected.isJsonObject()) {
            int skipped = 0;
            for (Map.Entry<String, JsonElement> entry : expected.getAsJsonObject().entrySet()) {
                String child = path.isEmpty() ? entry.getKey() : path + "." + entry.getKey();
                skipped += compareScalars(selected, id, child, entry.getValue(), report);
            }
            return skipped;
        }
        if (expected.isJsonArray()) {
            assertEquals("unexpected array gap", "app.tags", path);
            assertTrue("unexpected array case " + id,
                    java.util.Arrays.asList("hocon-combined", "json-combined", "toml-combined",
                            "yaml-combined", "unknown-value").contains(id));
            if (report) System.out.println("SKIP " + id + " " + path + ": Java exposes scalar getters only");
            return 1;
        }
        assertFalse("null is not representable by scalar getters", expected.isJsonNull());
        if (expected.getAsJsonPrimitive().isBoolean()) {
            assertEquals(path, expected.getAsBoolean(), selected.getBoolean(path));
        } else if (expected.getAsJsonPrimitive().isNumber()) {
            String number = expected.getAsString();
            if (number.contains(".") || number.contains("e") || number.contains("E")) {
                assertEquals(path, expected.getAsDouble(), selected.getDouble(path), 0.0);
            } else {
                assertEquals(path, expected.getAsLong(), selected.getLong(path));
            }
        } else {
            assertEquals(path, expected.getAsString(), selected.getString(path));
        }
        return 0;
    }
}
