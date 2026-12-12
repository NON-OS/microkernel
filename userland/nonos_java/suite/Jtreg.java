/* NONOS Operating System
 * Copyright (C) 2026 NONOS Contributors
 * SPDX-License-Identifier: AGPL-3.0-or-later
 *
 * One `@run main` of a jtreg test, in this VM, as the main mode of jtreg
 * runs it in an agent VM: the class loaded by a loader of its own over
 * jtreg/classes/PATH (the test compiled by classes.sh) and the directory of
 * the test, jtreg/test/jdk/DIR, which jtreg also puts on the class path and
 * names test.src (made when missing, so a test that reads the tree by a path
 * relative to it finds what classes.sh carried); the parent of that loader
 * is the platform loader, so the classes of this runner never stand in for
 * a class of the test. main is called on a thread of a thread group of its
 * own, and the case passes when main returns and no thread of that group
 * ended by an exception. The runner is in a package, as a test such as
 * WalkFunction reads the class names of every frame below it. What the test
 * prints goes to jtreg.out, which the next case writes over.
 */
package nonos.javatest;

import java.io.FileOutputStream;
import java.io.PrintStream;
import java.lang.reflect.InvocationTargetException;
import java.lang.reflect.Method;
import java.net.URL;
import java.net.URLClassLoader;
import java.nio.charset.StandardCharsets;
import java.nio.file.Files;
import java.nio.file.Path;

final class Jtreg implements Case {
    private final String name;
    private final Path dir;
    private final String path;
    private final String main;
    private final String[] args;

    Jtreg(String name, Path dir, String path, String main, String[] args) {
        this.name = name;
        this.dir = dir;
        this.path = path;
        this.main = main;
        this.args = args;
    }

    public String name() {
        return name;
    }

    public String run() throws Throwable {
        Path classes = dir.resolve("jtreg/classes").resolve(path.replaceAll("\\.java$", ""));
        if (!Files.isDirectory(classes)) throw new Failed("no classes at " + classes);
        Path src = dir.resolve("jtreg/test/jdk").resolve(path).getParent();
        Files.createDirectories(src);
        System.setProperty("test.src", src.toString());
        System.setProperty("test.src.path", src.toString());
        System.setProperty("test.classes", classes.toString());
        System.setProperty("test.class.path", classes.toString());
        System.setProperty("test.jdk", System.getProperty("java.home"));
        System.setProperty("compile.jdk", System.getProperty("java.home"));
        System.setProperty("test.vm.opts", "");
        System.setProperty("test.java.opts", "");
        System.setProperty("test.timeout.factor", "1.0");
        Group group = new Group(name);
        PrintStream out = System.out;
        PrintStream err = System.err;
        try (URLClassLoader loader = new URLClassLoader(new URL[] {classes.toUri().toURL(), src.toUri().toURL()},
                ClassLoader.getPlatformClassLoader());
             PrintStream log = new PrintStream(new FileOutputStream(dir.resolve("jtreg.out").toFile()),
                true, StandardCharsets.UTF_8)) {
            Method entry = Class.forName(main, false, loader).getMethod("main", String[].class);
            Thread thread = new Thread(group, () -> {
                try {
                    entry.invoke(null, (Object) args.clone());
                } catch (InvocationTargetException e) {
                    group.fail(e.getCause());
                } catch (ReflectiveOperationException | RuntimeException e) {
                    group.fail(e);
                }
            }, "MainThread");
            thread.setContextClassLoader(loader);
            System.setOut(log);
            System.setErr(log);
            try {
                thread.start();
                thread.join();
            } finally {
                System.setOut(out);
                System.setErr(err);
            }
        }
        Throwable failure = group.failure();
        if (failure != null) throw new Failed(Case.describe(failure));
        return null;
    }

    /* The thread group of one test: the first exception a thread of it
     * ended by. */
    static final class Group extends ThreadGroup {
        private Throwable first;

        Group(String name) {
            super(name);
        }

        synchronized void fail(Throwable t) {
            if (first == null) first = t;
        }

        synchronized Throwable failure() {
            return first;
        }

        @Override
        public void uncaughtException(Thread t, Throwable e) {
            fail(e);
        }
    }
}
