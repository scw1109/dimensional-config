import com.github.scw1109.config.DimensionalConfig;
import com.typesafe.config.ConfigFactory;
import java.nio.charset.StandardCharsets;
import java.nio.file.Files;
import java.nio.file.Paths;

/** Run from the repository root with the legacy classes and Typesafe Config on the classpath. */
public class LegacyBaseline {
    private static volatile Object sink;
    public static void main(String[] args) throws Exception {
        String input = new String(Files.readAllBytes(Paths.get(
            "legacy/src/test/resources/simple-dimensional-config.conf")), StandardCharsets.UTF_8);
        for (int i = 0; i < 1000; i++) {
            sink = DimensionalConfig.buildFrom(ConfigFactory.parseString(input).resolve());
        }
        long start = System.nanoTime();
        for (int i = 0; i < 1000; i++) {
            sink = DimensionalConfig.buildFrom(ConfigFactory.parseString(input).resolve());
        }
        System.out.println("load: " + (System.nanoTime() - start) / 1000 + " ns/op");
        DimensionalConfig config = DimensionalConfig.buildFrom(ConfigFactory.parseString(input).resolve());
        for (int i = 0; i < 1000; i++) {
            sink = config.selector().set("environment", "production").set("cluster", "west").getConfig();
        }
        start = System.nanoTime();
        for (int i = 0; i < 1000; i++) {
            sink = config.selector().set("environment", "production").set("cluster", "west").getConfig();
        }
        System.out.println("select: " + (System.nanoTime() - start) / 1000 + " ns/op");
    }
}
