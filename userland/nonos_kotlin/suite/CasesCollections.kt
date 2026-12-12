/* NONOS Operating System
 * Copyright (C) 2026 NONOS Contributors
 * SPDX-License-Identifier: AGPL-3.0-or-later
 *
 * kotlin-test cases of kotlin.collections: lists, sets, maps, grouping,
 * windows, sorting and the builders.
 */
val collectionCases = listOf(
    Case("collections/list-transforms") {
        val xs = (1..10).toList()
        eq(xs.map { it * it }.filter { it % 2 == 1 }, listOf(1, 9, 25, 49, 81))
        eq(xs.fold(0) { a, b -> a + b }, 55)
        eq(xs.reduce { a, b -> a * b }, 3628800)
        eq(xs.sumOf { it.toLong() }, 55L)
    },
    Case("collections/group-and-associate") {
        val words = listOf("apple", "avocado", "banana", "blueberry", "cherry")
        eq(words.groupBy { it.first() }, mapOf('a' to listOf("apple", "avocado"),
            'b' to listOf("banana", "blueberry"), 'c' to listOf("cherry")))
        eq(words.associateWith { it.length }["blueberry"], 9)
        eq(words.groupingBy { it.length }.eachCount(), mapOf(5 to 1, 7 to 1, 6 to 2, 9 to 1))
    },
    Case("collections/partition-chunk-window") {
        val (even, odd) = (1..7).partition { it % 2 == 0 }
        eq(even to odd, listOf(2, 4, 6) to listOf(1, 3, 5, 7))
        eq((1..7).chunked(3), listOf(listOf(1, 2, 3), listOf(4, 5, 6), listOf(7)))
        eq((1..5).windowed(3) { it.sum() }, listOf(6, 9, 12))
        eq((1..5).windowed(2, 2, partialWindows = true), listOf(listOf(1, 2), listOf(3, 4), listOf(5)))
    },
    Case("collections/zip-unzip-flatten") {
        val pairs = listOf(1, 2, 3).zip(listOf("a", "b", "c"))
        eq(pairs.unzip(), listOf(1, 2, 3) to listOf("a", "b", "c"))
        eq(listOf(listOf(1), listOf(2, 3), emptyList()).flatten(), listOf(1, 2, 3))
        eq(listOf("ab", "cd").flatMap { it.toList() }, listOf('a', 'b', 'c', 'd'))
        eq(listOf(1, 2, 3).zipWithNext { a, b -> b - a }, listOf(1, 1))
    },
    Case("collections/sort-stable-by-keys") {
        data class P(val name: String, val age: Int)
        val ps = listOf(P("d", 30), P("a", 25), P("c", 30), P("b", 25))
        eq(ps.sortedWith(compareBy<P> { it.age }.thenByDescending { it.name }).map { it.name },
            listOf("b", "a", "d", "c"))
        eq(ps.sortedBy { it.age }.map { it.name }, listOf("a", "b", "d", "c"))
        eq(listOf(3, 1, 2).sortedDescending(), listOf(3, 2, 1))
        eq(ps.maxByOrNull { it.age }?.name, "d")
    },
    Case("collections/binary-search-and-distinct") {
        val xs = listOf(1, 3, 5, 7, 9, 11)
        eq(xs.binarySearch(7), 3)
        eq(xs.binarySearch(4), -3)
        eq(listOf(3, 1, 3, 2, 1).distinct(), listOf(3, 1, 2))
        eq(listOf("a", "B", "b", "A").distinctBy { it.lowercase() }, listOf("a", "B"))
    },
    Case("collections/set-algebra") {
        val a = setOf(1, 2, 3, 4)
        val b = setOf(3, 4, 5)
        eq(a union b, setOf(1, 2, 3, 4, 5))
        eq(a intersect b, setOf(3, 4))
        eq(a subtract b, setOf(1, 2))
        eq(linkedSetOf(5, 1, 3).toList(), listOf(5, 1, 3))
        eq(sortedSetOf(5, 1, 3).toList(), listOf(1, 3, 5))
    },
    Case("collections/mutable-maps") {
        val m = mutableMapOf<String, MutableList<Int>>()
        for (i in 1..6) m.getOrPut(if (i % 2 == 0) "even" else "odd") { mutableListOf() }.add(i)
        eq(m, mapOf("odd" to listOf(1, 3, 5), "even" to listOf(2, 4, 6)))
        val counts = HashMap<Char, Int>()
        "mississippi".forEach { counts.merge(it, 1, Int::plus) }
        eq(counts.toSortedMap().toString(), "{i=4, m=1, p=2, s=4}")
        eq(m.mapValues { it.value.sum() }.filterValues { it > 9 }, mapOf("even" to 12))
    },
    Case("collections/array-deque") {
        val d = ArrayDeque<Int>()
        for (i in 1..5) d.addLast(i)
        d.addFirst(0)
        eq(d.removeLast(), 5)
        eq(d.removeFirst(), 0)
        eq(d.toList(), listOf(1, 2, 3, 4))
        repeat(100) { d.addFirst(it) }
        eq(d.size, 104)
        eq(d.first(), 99)
    },
    Case("collections/builders") {
        val xs = buildList { add(1); addAll(listOf(2, 3)); add(0, 0) }
        eq(xs, listOf(0, 1, 2, 3))
        eq(buildMap { put("a", 1); put("b", 2) }.entries.joinToString { "${it.key}${it.value}" }, "a1, b2")
        eq(buildSet { add(2); add(2); add(1) }, setOf(1, 2))
        eq(List(4) { it * 3 }, listOf(0, 3, 6, 9))
    },
    Case("collections/arrays") {
        val a = intArrayOf(5, 3, 9, 1)
        a.sort()
        eq(a.toList(), listOf(1, 3, 5, 9))
        eq(arrayOf("x", "y").contentEquals(arrayOf("x", "y")), true)
        eq(Array(3) { IntArray(2) { j -> j } }.sumOf { it.sum() }, 3)
        eq(a.copyOfRange(1, 3).toList(), listOf(3, 5))
        eq(thrown { a[4] }, "ArrayIndexOutOfBoundsException")
    },
    Case("collections/immutable-views-refuse") {
        val xs: List<Int> = listOf(1, 2)
        eq(thrown { (xs as MutableList<Int>).add(3) }, "UnsupportedOperationException")
        eq(thrown { emptyList<Int>().first() }, "NoSuchElementException")
        eq(thrown { listOf(1).iterator().let { i -> i.next() + i.next() } }, "NoSuchElementException")
        eq(listOf(1, 2, 3).asReversed(), listOf(3, 2, 1))
    },
    Case("collections/index-and-slices") {
        val xs = listOf('a', 'b', 'c', 'd', 'e')
        eq(xs.slice(1..3), listOf('b', 'c', 'd'))
        eq(xs.withIndex().filter { it.index % 2 == 0 }.map { it.value }, listOf('a', 'c', 'e'))
        eq(xs.indexOfFirst { it > 'b' }, 2)
        eq(xs.takeLastWhile { it > 'c' }, listOf('d', 'e'))
        eq(xs.dropWhile { it < 'c' }.joinToString(""), "cde")
    },
)
