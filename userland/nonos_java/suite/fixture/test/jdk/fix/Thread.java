/* @test
 * @run main Thread
 */
// A test that fails although main returns: a thread it started ended by an
// exception. Its name is that of a class of java.lang, which only its own
// loader gives it.
public class Thread {
    public static void main(String[] args) throws Exception {
        java.lang.Thread t = new java.lang.Thread(() -> {
            throw new ArithmeticException("a thread of the test threw");
        });
        t.start();
        t.join();
    }
}
