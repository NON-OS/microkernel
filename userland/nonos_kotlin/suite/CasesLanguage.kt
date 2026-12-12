/* NONOS Operating System
 * Copyright (C) 2026 NONOS Contributors
 * SPDX-License-Identifier: AGPL-3.0-or-later
 *
 * kotlin-test cases of the language: data, sealed and enum classes,
 * objects, extensions, operators, null safety, scope functions and
 * exceptions.
 */
data class Point(val x: Int, val y: Int) {
    operator fun plus(o: Point) = Point(x + o.x, y + o.y)
    operator fun times(k: Int) = Point(x * k, y * k)
}

sealed interface Shape
data class Circle(val r: Double) : Shape
data class Rect(val w: Double, val h: Double) : Shape
object Empty : Shape

fun area(s: Shape): Double = when (s) {
    is Circle -> 3.0 * s.r * s.r
    is Rect -> s.w * s.h
    Empty -> 0.0
}

enum class Planet(val order: Int) { MERCURY(1), VENUS(2), EARTH(3); fun next() = entries.getOrNull(ordinal + 1) }

fun String.shout() = uppercase() + "!"
infix fun Int.pow2(n: Int): Int = this shl n

val languageCases = listOf(
    Case("language/data-classes") {
        val p = Point(1, 2)
        eq(p, Point(1, 2))
        eq(p.hashCode(), Point(1, 2).hashCode())
        eq(p.copy(y = 5), Point(1, 5))
        eq(p.toString(), "Point(x=1, y=2)")
        val (x, y) = p
        eq(x + y, 3)
    },
    Case("language/operators") {
        eq(Point(1, 2) + Point(3, 4), Point(4, 6))
        eq(Point(1, 2) * 3, Point(3, 6))
        var p = Point(0, 0)
        p += Point(1, 1)
        eq(p, Point(1, 1))
        eq(3 pow2 4, 48)
        eq("hey".shout(), "HEY!")
    },
    Case("language/sealed-when") {
        val shapes = listOf(Circle(1.0), Rect(2.0, 3.0), Empty)
        eq(shapes.map(::area), listOf(3.0, 6.0, 0.0))
        eq(shapes.count { it is Rect }, 1)
        eq(Empty === Empty, true)
    },
    Case("language/enums") {
        eq(Planet.valueOf("VENUS").order, 2)
        eq(Planet.entries.map { it.name }, listOf("MERCURY", "VENUS", "EARTH"))
        eq(Planet.EARTH.next(), null)
        eq(Planet.MERCURY.next(), Planet.VENUS)
        eq(thrown { Planet.valueOf("PLUTO") }, "IllegalArgumentException")
        eq(enumValues<Planet>().size, 3)
    },
    Case("language/null-safety") {
        val s: String? = listOf<String?>(null, "x").first()
        eq(s?.length, null)
        eq(s?.length ?: -1, -1)
        eq(thrown { s!!.length }, "NullPointerException")
        val t: Any = "text"
        holds(t is String && t.length == 4, "a smart cast to String")
        eq(listOf("1", "x", "3").mapNotNull { it.toIntOrNull() }, listOf(1, 3))
        eq((t as? Int), null)
    },
    Case("language/scope-functions") {
        val sb = StringBuilder().apply { append("a"); append("b") }
        eq(sb.toString(), "ab")
        eq("abc".let { it.length * 2 }, 6)
        eq(with(sb) { append("c"); length }, 3)
        val seen = mutableListOf<Int>()
        eq(5.also { seen += it }.run { this + 1 }, 6)
        eq(seen, listOf(5))
        eq(4.takeIf { it > 3 }, 4)
        eq(4.takeUnless { it > 3 }, null)
    },
    Case("language/exceptions-and-finally") {
        val order = mutableListOf<String>()
        val v = try {
            order += "try"
            throw IllegalStateException("boom")
        } catch (e: IllegalStateException) {
            order += "catch:${e.message}"
            7
        } finally {
            order += "finally"
        }
        eq(v, 7)
        eq(order, listOf("try", "catch:boom", "finally"))
        eq(runCatching { error("bad") }.exceptionOrNull()?.message, "bad")
        eq(runCatching { 2 }.map { it * 3 }.getOrThrow(), 6)
        eq(thrown { require(false) { "no" } }, "IllegalArgumentException")
        eq(thrown { check(false) }, "IllegalStateException")
    },
    Case("language/stack-trace") {
        val e = RuntimeException("here")
        holds(e.stackTrace.isNotEmpty(), "a stack trace with frames")
        holds(e.stackTraceToString().startsWith("java.lang.RuntimeException: here"), "the trace starts with the throwable")
        val cause = IllegalStateException("outer", ArithmeticException("inner"))
        eq(cause.cause?.message, "inner")
        val s = RuntimeException("a").apply { addSuppressed(Exception("b")) }
        eq(s.suppressed.single().message, "b")
    },
)
