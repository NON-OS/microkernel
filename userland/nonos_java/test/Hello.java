// What test/java-test.steps runs from hello.jar on a booted image: classes
// loaded from the image and from the jar, a collection, a second thread, a file
// under /tmp written, read back and removed, and two clock readings.
import java.nio.charset.StandardCharsets;
import java.nio.file.Files;
import java.nio.file.Path;
import java.util.ArrayList;
import java.util.List;

public class Hello {
    public static void main(String[] args) throws Exception {
        System.out.println("hello from Java " + Runtime.version().feature());

        List<Integer> squares = new ArrayList<>();
        for (int i = 1; i <= 100; i++) {
            squares.add(i * i);
        }
        System.out.println("sum " + squares.stream().mapToInt(Integer::intValue).sum());

        int[] cell = new int[1];
        Thread t = new Thread(() -> cell[0] = 42, "second");
        t.start();
        t.join();
        System.out.println("thread " + cell[0]);

        Path p = Files.createTempFile("nonos-java", ".txt");
        Files.write(p, "written and read back".getBytes(StandardCharsets.UTF_8));
        System.out.println("file " + new String(Files.readAllBytes(p), StandardCharsets.UTF_8));
        Files.delete(p);

        long before = System.nanoTime();
        Thread.sleep(5);
        System.out.println("clock " + (System.nanoTime() > before && System.currentTimeMillis() > 0));
    }
}
