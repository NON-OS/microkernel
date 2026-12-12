/* NONOS Operating System
 * Copyright (C) 2026 NONOS Contributors
 * SPDX-License-Identifier: AGPL-3.0-or-later
 *
 * kotlin-test cases of kotlin.text: splitting, trimming, padding,
 * conversions, builders, characters and the encodings of the platform.
 */
import java.util.Locale

val stringCases = listOf(
    Case("strings/split-and-join") {
        eq("a,b,,c".split(","), listOf("a", "b", "", "c"))
        eq("a, b;c".split(", ", ";"), listOf("a", "b", "c"))
        eq("k=v=w".split("=", limit = 2), listOf("k", "v=w"))
        eq(listOf(1, 2, 3).joinToString(prefix = "[", postfix = "]", separator = "|"), "[1|2|3]")
        eq("one\ntwo\r\nthree".lines(), listOf("one", "two", "three"))
    },
    Case("strings/trim-and-pad") {
        eq("  x y  ".trim(), "x y")
        eq("xxhixx".trim('x'), "hi")
        eq("7".padStart(3, '0'), "007")
        eq("ab".padEnd(4, '.'), "ab..")
        eq("--a--".removeSurrounding("--"), "a")
        eq("prefix.rest".removePrefix("prefix."), "rest")
    },
    Case("strings/substrings") {
        val path = "/usr/lib/kotlin/stdlib.jar"
        eq(path.substringAfterLast('/'), "stdlib.jar")
        eq(path.substringBeforeLast('/'), "/usr/lib/kotlin")
        eq(path.substringAfter("lib/"), "kotlin/stdlib.jar")
        eq(path.substringBefore("?", "none"), "none")
        eq(path.commonPrefixWith("/usr/local"), "/usr/l")
    },
    Case("strings/templates-and-raw") {
        val n = 3
        eq("n=$n, twice=${n * 2}", "n=3, twice=6")
        val raw = """
            |line one
            |  line two
        """.trimMargin()
        eq(raw, "line one\n  line two")
        eq("""
            a
              b
        """.trimIndent(), "a\n  b")
    },
    Case("strings/case-locale-free") {
        eq("Title Case".uppercase(), "TITLE CASE")
        eq("I".lowercase(), "i")
        eq("straße".uppercase(), "STRASSE")
        eq("hello world".replaceFirstChar { it.titlecase() }, "Hello world")
        eq("Kotlin".equals("KOTLIN", ignoreCase = true), true)
        eq("b".compareTo("A", ignoreCase = true), 1)
    },
    Case("strings/number-parsing") {
        eq("42".toInt(), 42)
        eq("ff".toInt(16), 255)
        eq("-101".toInt(2), -5)
        eq("12x".toIntOrNull(), null)
        eq("1e3".toDouble(), 1000.0)
        eq("9223372036854775807".toLong(), Long.MAX_VALUE)
        eq("9223372036854775808".toLongOrNull(), null)
        eq(thrown { "".toInt() }, "NumberFormatException")
    },
    Case("strings/builder") {
        val sb = StringBuilder()
        for (i in 0 until 5) sb.append(i).append(',')
        sb.setLength(sb.length - 1)
        sb.insert(0, '[').append(']')
        eq(sb.toString(), "[0,1,2,3,4]")
        eq(sb.reverse().toString(), "]4,3,2,1,0[")
        eq(buildString { repeat(3) { append("ab") } }, "ababab")
        eq("ab".repeat(0), "")
    },
    Case("strings/characters") {
        eq('a'.code, 97)
        eq(Char(0x41), 'A')
        eq('7'.digitToInt(), 7)
        eq('z'.isLetter() && '5'.isDigit() && ' '.isWhitespace(), true)
        eq('é'.isLetter() && 'é'.isLowerCase(), true)
        eq(('a'..'e').joinToString(""), "abcde")
        eq('Z' - 'A', 25)
    },
    Case("strings/surrogates-and-code-points") {
        val s = "a😀b"
        eq(s.length, 4)
        eq(s.codePointCount(0, s.length), 3)
        eq(s.codePointAt(1), 0x1F600)
        eq(String(Character.toChars(0x1F600)), "😀")
        eq(s.reversed().length, 4)
    },
    Case("strings/utf8-bytes") {
        val s = "Grüße, 世界"
        val bytes = s.encodeToByteArray()
        eq(bytes.size, 15)
        eq(bytes.decodeToString(), s)
        eq(s.toByteArray(Charsets.UTF_16BE).size, 18)
        eq(String(s.toByteArray(Charsets.ISO_8859_1), Charsets.ISO_8859_1), "Grüße, ??")
        eq(bytes.joinToString("") { "%02x".format(it) }.take(8), "4772c3bc")
    },
    Case("strings/format-root-locale") {
        eq(String.format(Locale.ROOT, "%5.2f|%-4d|%x|%s", 3.14159, 7, 255, "s"), " 3.14|7   |ff|s")
        eq("%08.3f".format(Locale.ROOT, -1.5), "-001.500")
        eq("%,d".format(Locale.ROOT, 1234567), "1,234,567")
        eq("%e".format(Locale.ROOT, 12345.678), "1.234568e+04")
    },
    Case("strings/search-and-replace") {
        val s = "the cat sat on the mat"
        eq(s.indexOf("the", 1), 15)
        eq(s.lastIndexOf('a'), 20)
        eq(s.replace("at", "og"), "the cog sog on the mog")
        eq(s.count { it == 't' }, 5)
        eq(s.contains("sat on"), true)
        eq(s.split(' ').map { it.length }, listOf(3, 3, 3, 2, 3, 3))
    },
)
