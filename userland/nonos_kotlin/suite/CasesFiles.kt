/* NONOS Operating System
 * Copyright (C) 2026 NONOS Contributors
 * SPDX-License-Identifier: AGPL-3.0-or-later
 *
 * kotlin-test cases of kotlin.io and java.nio.file in a directory of
 * their own under the root of the run: text and bytes written and read
 * back, appends, line reads, directory walks, renames, attributes and the
 * refusals for missing files.
 */
import java.io.File
import java.nio.file.Files
import java.nio.file.NoSuchFileException
import java.nio.file.StandardCopyOption

fun fileCases(root: String) = listOf(
    Case("files/text-round-trip") {
        inFiles(root) { dir ->
            val f = File(dir, "a.txt")
            f.writeText("first line\n")
            f.appendText("second line\n")
            eq(f.readText(), "first line\nsecond line\n")
            eq(f.readLines(), listOf("first line", "second line"))
            eq(f.useLines { lines -> lines.count() }, 2)
            eq(f.length(), 23L)
        }
    },
    Case("files/bytes-and-streams") {
        inFiles(root) { dir ->
            val f = File(dir, "b.bin")
            val data = ByteArray(70_000) { (it * 31).toByte() }
            f.writeBytes(data)
            eq(f.readBytes().contentEquals(data), true)
            f.outputStream().buffered().use { o -> repeat(1000) { o.write(it and 0xff) } }
            eq(f.inputStream().use { it.skip(999); it.read() }, 999 and 0xff)
            f.bufferedWriter().use { it.write("x".repeat(10_000)) }
            eq(f.bufferedReader().use { it.readText().length }, 10_000)
        }
    },
    Case("files/directories-and-walk") {
        inFiles(root) { dir ->
            File(dir, "x/y/z").mkdirs()
            File(dir, "x/one.txt").writeText("1")
            File(dir, "x/y/two.txt").writeText("22")
            File(dir, "x/y/z/three.txt").writeText("333")
            val names = dir.walkTopDown().filter { it.isFile }.map { it.relativeTo(dir).path }.sorted().toList()
            eq(names, listOf("x/one.txt", "x/y/two.txt", "x/y/z/three.txt"))
            eq(dir.walk().filter { it.isFile }.sumOf { it.length() }, 6L)
            eq(File(dir, "x").list()?.sorted(), listOf("one.txt", "y"))
            eq(File(dir, "x").deleteRecursively(), true)
            eq(File(dir, "x").exists(), false)
        }
    },
    Case("files/nio-copy-move-delete") {
        inFiles(root) { dir ->
            val a = dir.toPath().resolve("a")
            Files.writeString(a, "payload")
            val b = Files.copy(a, dir.toPath().resolve("b"))
            eq(Files.readString(b), "payload")
            val c = Files.move(b, dir.toPath().resolve("c"), StandardCopyOption.REPLACE_EXISTING)
            eq(Files.exists(b) to Files.exists(c), false to true)
            eq(Files.size(c), 7L)
            Files.delete(c)
            eq(thrown { Files.delete(c) }, NoSuchFileException::class.java.simpleName)
        }
    },
    Case("files/rename-and-attributes") {
        inFiles(root) { dir ->
            val f = File(dir, "old.txt").apply { writeText("r") }
            val g = File(dir, "new.txt")
            eq(f.renameTo(g), true)
            eq(f.exists() to g.readText(), false to "r")
            eq(g.isFile && !g.isDirectory && dir.isDirectory, true)
            holds(g.lastModified() > 0L, "a modification time")
            eq(g.extension + "|" + g.nameWithoutExtension, "txt|new")
        }
    },
    Case("files/missing-is-refused") {
        inFiles(root) { dir ->
            val missing = File(dir, "missing.txt")
            eq(thrown { missing.readText() }, "FileNotFoundException")
            eq(missing.delete(), false)
            eq(missing.exists(), false)
            eq(thrown { Files.readAllBytes(missing.toPath()) }, "NoSuchFileException")
            eq(File(dir, "no/such/dir").listFiles(), null)
        }
    },
    Case("files/temp-files") {
        inFiles(root) { dir ->
            val t = File.createTempFile("kt-", ".tmp", dir)
            t.writeText("temp")
            eq(t.parentFile.canonicalPath, dir.canonicalPath)
            eq(t.name.startsWith("kt-") && t.name.endsWith(".tmp"), true)
            eq(t.delete(), true)
        }
    },
)
