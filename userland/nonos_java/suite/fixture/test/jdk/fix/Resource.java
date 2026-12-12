/* @test
 * @run main Resource
 */
// A test that reads a file of its directory from the class path, as jtreg
// puts the directory of the test there, and test.src names that directory.
import java.io.InputStream;
import java.nio.file.Files;
import java.nio.file.Path;

public class Resource {
    public static void main(String[] args) throws Exception {
        try (InputStream in = Resource.class.getResourceAsStream("/Resource.txt")) {
            if (in == null) throw new RuntimeException("Resource.txt is not on the class path");
        }
        if (!Files.isRegularFile(Path.of(System.getProperty("test.src"), "Resource.txt"))) {
            throw new RuntimeException("test.src does not hold Resource.txt");
        }
    }
}
