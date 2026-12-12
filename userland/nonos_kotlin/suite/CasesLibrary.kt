/* NONOS Operating System
 * Copyright (C) 2026 NONOS Contributors
 * SPDX-License-Identifier: AGPL-3.0-or-later
 *
 * kotlin-test cases of more of the standard library: comparators, pairs,
 * grouping folds, hex formats, the standard output as a stream, decoding
 * of malformed bytes, lazy values shared by threads, and timers.
 */
import java.io.ByteArrayOutputStream
import java.io.PrintStream
import java.util.concurrent.CountDownLatch
import java.util.concurrent.TimeUnit
import kotlin.concurrent.thread
import kotlin.concurrent.timer

val libraryCases = listOf(
    Case("library/comparators") {
        val xs = listOf("b", null, "a", "c", null)
        eq(xs.sortedWith(nullsFirst(naturalOrder())), listOf(null, null, "a", "b", "c"))
        eq(xs.sortedWith(nullsLast(reverseOrder())), listOf("c", "b", "a", null, null))
        eq(compareValues(1, 2), -1)
        eq(maxOf(3, 7, 5), 7)
        eq(listOf("aa", "b", "ccc").sortedWith(compareBy(String::length).reversed()), listOf("ccc", "aa", "b"))
    },
    Case("library/pairs-and-triples") {
        val (a, b, c) = Triple(1, "two", 3.0)
        eq("$a $b $c", "1 two 3.0")
        eq((1 to 2).toList(), listOf(1, 2))
        eq(Pair("k", 1).toString(), "(k, 1)")
        eq(mapOf("x" to 1, "y" to 2).toList(), listOf("x" to 1, "y" to 2))
    },
    Case("library/grouping-fold") {
        val words = listOf("one", "two", "three", "four", "five", "six")
        eq(words.groupingBy { it.length }.fold(0) { acc, w -> acc + w.length }, mapOf(3 to 9, 5 to 5, 4 to 8))
        eq(words.groupingBy { it.first() }.reduce { _, a, b -> if (b.length > a.length) b else a },
            mapOf('o' to "one", 't' to "three", 'f' to "four", 's' to "six"))
        eq(words.groupingBy { it.last() }.aggregate { _, acc: Int?, _, _ -> (acc ?: 0) + 1 }['e'], 3)
    },
    Case("library/hex-format") {
        eq(255.toHexString(), "000000ff")
        eq(byteArrayOf(1, -2, 127).toHexString(), "01fe7f")
        eq("cafe".hexToByteArray().toList(), listOf(0xca.toByte(), 0xfe.toByte()))
        eq("7fffffff".hexToInt(), Int.MAX_VALUE)
        eq(byteArrayOf(10, 11).toHexString(HexFormat { upperCase = true; bytes.byteSeparator = ":" }), "0A:0B")
    },
    Case("library/standard-output-stream") {
        val saved = System.out
        val buf = ByteArrayOutputStream()
        try {
            System.setOut(PrintStream(buf, true, "UTF-8"))
            println("captured")
            print(42)
            print('!')
        } finally {
            System.setOut(saved)
        }
        eq(buf.toString("UTF-8"), "captured\n42!")
    },
    Case("library/malformed-bytes-replaced") {
        val bad = byteArrayOf(0x61, 0xC3.toByte(), 0x28, 0x62)
        eq(bad.decodeToString(), "a�(b")
        eq(thrown { bad.decodeToString(throwOnInvalidSequence = true) }, "MalformedInputException")
        eq(String(byteArrayOf(0xE2.toByte(), 0x82.toByte(), 0xAC.toByte()), Charsets.UTF_8), "€")
    },
    Case("library/lazy-across-threads") {
        var made = 0
        val shared = lazy { Thread.sleep(10); made++; "once" }
        val got = java.util.Collections.synchronizedList(mutableListOf<String>())
        val ts = List(4) { thread { got += shared.value } }
        ts.forEach { it.join(60_000) }
        eq(made, 1)
        eq(got.toList(), List(4) { "once" })
    },
    Case("library/timer") {
        val ticks = CountDownLatch(3)
        val t = timer(name = "ticks", daemon = true, period = 5L) { ticks.countDown() }
        try {
            eq(ticks.await(60, TimeUnit.SECONDS), true)
        } finally {
            t.cancel()
        }
    },
    Case("library/preconditions") {
        val v: String? = "x"
        eq(requireNotNull(v) { "needed" }, "x")
        eq(thrown { requireNotNull(null as String?) { "needed" } }, "IllegalArgumentException")
        eq(thrown { checkNotNull(null as String?) }, "IllegalStateException")
        eq(runCatching { error("stop") }.fold({ "ok" }, { it.message }), "stop")
    },
)
