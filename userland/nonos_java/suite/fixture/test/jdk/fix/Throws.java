/* @test
 * @run main Throws
 */
// A test that fails: main throws.
public class Throws {
    public static void main(String[] args) {
        throw new IllegalStateException("main threw");
    }
}
