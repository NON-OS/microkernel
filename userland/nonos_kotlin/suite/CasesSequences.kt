/* NONOS Operating System
 * Copyright (C) 2026 NONOS Contributors
 * SPDX-License-Identifier: AGPL-3.0-or-later
 *
 * kotlin-test cases of kotlin.sequences: laziness, the sequence and
 * iterator builders (suspending functions of the standard library, with
 * no kotlinx library), and generated sequences.
 */
val fibonacci = sequence {
    var a = 0L
    var b = 1L
    while (true) {
        yield(a)
        val t = a + b
        a = b
        b = t
    }
}

fun primes(): Sequence<Int> = sequence {
    val found = mutableListOf<Int>()
    var n = 2
    while (true) {
        if (found.none { n % it == 0 }) {
            found += n
            yield(n)
        }
        n++
    }
}

val sequenceCases = listOf(
    Case("sequences/lazy-order") {
        val seen = mutableListOf<String>()
        val r = sequenceOf(1, 2, 3, 4).map { seen += "m$it"; it * 2 }.filter { seen += "f$it"; it > 2 }.first()
        eq(r, 4)
        eq(seen, listOf("m1", "f2", "m2", "f4"))
    },
    Case("sequences/builder-yield") {
        eq(fibonacci.take(10).toList(), listOf(0L, 1L, 1L, 2L, 3L, 5L, 8L, 13L, 21L, 34L))
        eq(fibonacci.drop(90).first(), 2880067194370816120L)
        eq(primes().take(10).last(), 29)
        eq(primes().takeWhile { it < 100 }.count(), 25)
    },
    Case("sequences/yield-all-and-iterator") {
        val s = sequence { yield(0); yieldAll(listOf(1, 2)); yieldAll(generateSequence(3) { if (it < 5) it + 1 else null }) }
        eq(s.toList(), listOf(0, 1, 2, 3, 4, 5))
        val it = iterator { for (c in "abc") yield(c.uppercaseChar()) }
        eq(it.asSequence().joinToString(""), "ABC")
    },
    Case("sequences/generate") {
        eq(generateSequence(1) { it * 3 }.takeWhile { it < 1000 }.toList(), listOf(1, 3, 9, 27, 81, 243, 729))
        eq(generateSequence { null as Int? }.count(), 0)
        val collatz = generateSequence(27) { if (it == 1) null else if (it % 2 == 0) it / 2 else 3 * it + 1 }
        eq(collatz.count(), 112)
        eq(collatz.max(), 9232)
    },
    Case("sequences/operations") {
        val s = (1..20).asSequence()
        eq(s.chunked(6).map { it.sum() }.toList(), listOf(21, 57, 93, 39))
        eq(s.windowed(5, 5).count(), 4)
        eq(s.zipWithNext().all { (a, b) -> b == a + 1 }, true)
        eq(s.groupBy { it % 3 }.mapValues { it.value.size }, mapOf(1 to 7, 2 to 7, 0 to 6))
        eq(s.sortedByDescending { it % 7 }.take(3).toList(), listOf(6, 13, 20))
    },
    Case("sequences/constrained-once") {
        val once = sequenceOf(1, 2, 3).constrainOnce()
        eq(once.sum(), 6)
        eq(thrown { once.sum() }, "IllegalStateException")
    },
)
