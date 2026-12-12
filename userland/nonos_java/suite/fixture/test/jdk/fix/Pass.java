/* @test
 * @run main Pass
 * @run main Pass two
 */
// A test that holds: main returns. With an argument it checks it was given.
public class Pass {
    public static void main(String[] args) {
        System.out.println("pass prints to jtreg.out, never to the records");
        if (args.length == 1 && !args[0].equals("two")) throw new RuntimeException("got " + args[0]);
    }
}
