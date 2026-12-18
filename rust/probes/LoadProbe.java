package com.github.scw1109.config;

import com.typesafe.config.*;
import java.io.File;
import java.util.*;

/** Run with Typesafe Config 1.3.1; see LOAD-NOTES.md. */
public class LoadProbe {
    static final String DEF = "dimensions { dimension-keys=[env], available-dimensions { env=[dev] } }\n";
    static void probe(String name, String input) {
        try {
            Config c = ConfigFactory.parseString(DEF + input).resolve();
            DimensionalConfig d = DimensionalConfig.buildFrom(c);
            System.out.println(name + " leaves=" + new TreeSet<String>(c.entrySet().stream()
                .map(Map.Entry::getKey).filter(k -> k.contains("dimension:"))
                .collect(java.util.stream.Collectors.toSet())) +
                " base=" + d.getConfigWithoutDimension().root().render(ConfigRenderOptions.concise().setJson(true)));
        } catch (Exception e) { System.out.println(name + " ERROR " + e.getClass().getSimpleName() + " " + e.getMessage()); }
    }
    public static void main(String[] args) {
        probe("quoted-dot", "\"literal.parent\" { keep=42, \"dimension:env=dev\" { \"leaf.with.dot\"=yes } }");
        probe("null-only", "\"dimension:env=dev\" { hidden=null }");
        probe("embedded-quote", "\"dimension:env=dev\\\"suffix\" { x=1 }");
        probe("incidental", "\"prefix-dimension:env=dev\" { x=1 }");
        probe("nested-dim", "\"dimension:env=dev\" { \"dimension:env=dev\" { x=1 } }");
        Config included = ConfigFactory.parseFile(new File(args[0])).resolve();
        DimensionalConfig d = DimensionalConfig.buildFrom(included);
        System.out.println("project1 production=" + included.getBoolean("\"dimension:environment=production\".app1.enable") + "," + included.getBoolean("\"dimension:environment=production\".app2.enable") + " base=" + d.getConfigWithoutDimension().root().render(ConfigRenderOptions.concise()));
        for (String input : new String[] {
                "a=${missing}", "a=${other}\nother=1",
                "\"dimension:env=dev\" { x=${other} }\nother=1"}) {
            Config c = ConfigFactory.parseString(DEF + input);
            try {
                DimensionalConfig dc = DimensionalConfig.buildFrom(c);
                System.out.println("unresolved " + input.replace('\n', ' ') + " build=ok baseResolved=" + dc.getConfigWithoutDimension().isResolved());
            } catch (Exception e) {
                System.out.println("unresolved " + input.replace('\n', ' ') + " ERROR " + e.getClass().getSimpleName() + " " + e.getMessage());
            }
            try {
                Config removed = c.withoutPath("\"dimension:env=dev\"");
                System.out.println("unresolved remove=ok resolved=" + removed.isResolved());
            } catch (Exception e) { System.out.println("unresolved remove ERROR " + e.getClass().getSimpleName()); }
            try {
                ConfigValue value = c.getValue("\"dimension:env=dev\".x");
                Config relocated = ConfigFactory.empty().withValue("x", value).withFallback(c).resolve();
                System.out.println("unresolved relocation=ok x=" + relocated.getInt("x"));
            } catch (Exception e) { System.out.println("unresolved relocation ERROR " + e.getClass().getSimpleName()); }
        }
        String complex = DEF + "source=world\ngreeting=\"hello\" ${source}\nn=1\nn=${n}2\n"
            + "\"dimension:env=dev\" { msg=\"selected\" ${source}, nested { x=${source} } }";
        Config complexConfig = ConfigFactory.parseString(complex);
        try {
            DimensionalConfig dc = DimensionalConfig.buildFrom(complexConfig);
            Config base = dc.getConfigWithoutDimension();
            System.out.println("complex baseResolved=" + base.isResolved() + " base resolved greeting="
                + base.resolve().getString("greeting") + " n=" + base.resolve().getString("n"));
        } catch (Exception e) { System.out.println("complex ERROR " + e.getClass().getSimpleName()); }
    }
}
