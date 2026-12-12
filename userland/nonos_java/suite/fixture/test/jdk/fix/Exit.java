/* @test
 * @run main Exit
 */
// A test that ends the VM, and so the run: the resume after it charges it
// as a CRASH and goes on.
public class Exit {
    public static void main(String[] args) {
        Runtime.getRuntime().halt(3);
    }
}
