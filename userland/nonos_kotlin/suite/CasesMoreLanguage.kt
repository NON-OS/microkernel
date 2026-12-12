/* NONOS Operating System
 * Copyright (C) 2026 NONOS Contributors
 * SPDX-License-Identifier: AGPL-3.0-or-later
 *
 * kotlin-test cases of the language: delegation, lazy and observable
 * properties, generics with reified types, closures, recursion, value
 * classes, interfaces and the class names the runtime gives.
 */
import kotlin.properties.Delegates

interface Greeter { fun greet(who: String): String = "hello $who" }
class Loud(private val inner: Greeter) : Greeter by inner { override fun greet(who: String) = inner.greet(who).uppercase() }
fun interface Combine { fun of(a: Int, b: Int): Int }

@JvmInline value class Meters(val v: Double) { operator fun plus(o: Meters) = Meters(v + o.v) }

class Counter { companion object { var made = 0; fun make() = Counter().also { made++ } } }

inline fun <reified T> named(xs: List<Any>): List<T> = xs.filterIsInstance<T>()

tailrec fun sumTo(n: Long, acc: Long = 0): Long = if (n == 0L) acc else sumTo(n - 1, acc + n)

fun depth(n: Int): Int = if (n == 0) 0 else 1 + depth(n - 1)

val moreLanguageCases = listOf(
    Case("language/delegation") {
        eq(Loud(object : Greeter {}).greet("nonos"), "HELLO NONOS")
        val add = Combine { a, b -> a + b }
        eq(add.of(2, 3), 5)
        val m = mapOf("width" to 3)
        val width: Int by m
        eq(width, 3)
    },
    Case("language/lazy-and-observable") {
        var made = 0
        val v by lazy { made++; "value" }
        eq(made, 0)
        eq(v + v, "valuevalue")
        eq(made, 1)
        val changes = mutableListOf<String>()
        var w by Delegates.observable(1) { _, old, new -> changes += "$old->$new" }
        w = 2
        w = 5
        eq(changes, listOf("1->2", "2->5"))
        var nn: Int by Delegates.notNull()
        eq(thrown { nn + 1 }, "IllegalStateException")
        nn = 3
        eq(nn, 3)
    },
    Case("language/generics-reified") {
        val mixed: List<Any> = listOf(1, "a", 2.0, "b", 3)
        eq(named<String>(mixed), listOf("a", "b"))
        eq(named<Int>(mixed).sum(), 4)
        fun <T : Comparable<T>> top(xs: List<T>): T? = xs.maxOrNull()
        eq(top(listOf("pear", "apple", "zucchini")), "zucchini")
        val readOnly: List<Number> = listOf(1, 2.5)
        eq(readOnly.sumOf { it.toDouble() }, 3.5)
    },
    Case("language/closures-and-labels") {
        fun counter(): () -> Int { var n = 0; return { ++n } }
        val c = counter()
        eq(listOf(c(), c(), c()), listOf(1, 2, 3))
        val firstOver = run found@{ listOf(1, 5, 9).forEach { if (it > 4) return@found it }; -1 }
        eq(firstOver, 5)
        val outer = mutableListOf<Int>()
        loop@ for (i in 1..3) for (j in 1..3) { if (j == 2) continue@loop; outer += i * 10 + j }
        eq(outer, listOf(11, 21, 31))
    },
    Case("language/recursion") {
        eq(sumTo(100_000), 5_000_050_000L)
        eq(depth(2_000), 2_000)
        fun fib(n: Int): Int = if (n < 2) n else fib(n - 1) + fib(n - 2)
        eq(fib(20), 6765)
    },
    Case("language/value-classes-and-objects") {
        eq((Meters(1.5) + Meters(2.0)).v, 3.5)
        eq(Meters(2.0), Meters(2.0))
        val before = Counter.made
        Counter.make(); Counter.make()
        eq(Counter.made - before, 2)
        val anon = object { val a = 1; val b = 2 }
        eq(anon.a + anon.b, 3)
    },
    Case("language/class-names") {
        eq(Point::class.simpleName, "Point")
        eq(Point::class.java.name, "Point")
        eq(listOf(1)::class.java.name.startsWith("java.util."), true)
        eq(1::class.javaObjectType.name, "java.lang.Integer")
        eq(IntArray(1)::class.java.name, "[I")
        eq(Planet.EARTH.javaClass.name, "Planet")
    },
    Case("language/vararg-and-defaults") {
        fun total(vararg xs: Int, scale: Int = 1) = xs.sum() * scale
        eq(total(1, 2, 3), 6)
        eq(total(*intArrayOf(4, 5), scale = 2), 18)
        fun label(name: String, sep: String = ": ", value: Int = 0) = "$name$sep$value"
        eq(label("x", value = 3), "x: 3")
        eq(total(), 0)
    },
    Case("language/string-switch-and-ranges") {
        fun kind(c: Char) = when (c) { in 'a'..'z' -> "lower"; in 'A'..'Z' -> "upper"; in '0'..'9' -> "digit"; else -> "other" }
        eq("aZ5!".map(::kind), listOf("lower", "upper", "digit", "other"))
        eq((10 downTo 1 step 3).toList(), listOf(10, 7, 4, 1))
        eq((1 until 10 step 4).toList(), listOf(1, 5, 9))
        eq(5 in 1..5 && 5 !in 1..<5, true)
        eq((1..10).reversed().first(), 10)
    },
)
