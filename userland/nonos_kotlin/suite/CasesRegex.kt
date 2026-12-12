/* NONOS Operating System
 * Copyright (C) 2026 NONOS Contributors
 * SPDX-License-Identifier: AGPL-3.0-or-later
 *
 * kotlin-test cases of kotlin.text.Regex over java.util.regex: finding,
 * groups, replacing, splitting and the options.
 */
val regexCases = listOf(
    Case("regex/find-and-find-all") {
        val r = Regex("[0-9]+")
        eq(r.find("ab12cd345")?.value, "12")
        eq(r.findAll("ab12cd345e6").map { it.value }.toList(), listOf("12", "345", "6"))
        eq(r.find("abc"), null)
        eq(r.find("ab12cd345", 4)?.range, 6..8)
    },
    Case("regex/groups-named-and-numbered") {
        val m = Regex("(?<key>\\w+)=(?<value>\\d+)").find("x: width=640;")
        holds(m != null, "a match")
        eq(m!!.groups["key"]?.value, "width")
        eq(m.groupValues, listOf("width=640", "width", "640"))
        val (k, v) = m.destructured
        eq("$k/$v", "width/640")
    },
    Case("regex/replace-with-lambda") {
        val r = Regex("\\d+")
        eq(r.replace("a1b22c333") { (it.value.toInt() * 2).toString() }, "a2b44c666")
        eq("2026-12-12".replace(Regex("(\\d+)-(\\d+)-(\\d+)"), "$3.$2.$1"), "12.12.2026")
        eq(Regex("a").replaceFirst("banana", "A"), "bAnana")
        eq("x.y".replace(Regex(Regex.escape(".")), "!"), "x!y")
    },
    Case("regex/split-and-matches") {
        eq(Regex("\\s*,\\s*").split("a , b,c ,d"), listOf("a", "b", "c", "d"))
        eq(Regex("[a-z]+").matches("kotlin"), true)
        eq(Regex("[a-z]+").matches("kotlin2"), false)
        eq(Regex("lin").containsMatchIn("kotlin"), true)
        eq(Regex("o").matchesAt("kotlin", 1), true)
    },
    Case("regex/options") {
        eq(Regex("KOTLIN", RegexOption.IGNORE_CASE).matches("Kotlin"), true)
        val text = "first\nsecond\nthird"
        eq(Regex("^\\w+$", RegexOption.MULTILINE).findAll(text).count(), 3)
        eq(Regex("first.second", RegexOption.DOT_MATCHES_ALL).containsMatchIn(text), true)
        eq(Regex("first.second").containsMatchIn(text), false)
    },
    Case("regex/unicode-classes") {
        eq(Regex("\\p{L}+").findAll("naïve café 東京").map { it.value }.toList(),
            listOf("naïve", "café", "東京"))
        eq(Regex("\\p{Lu}").findAll("Hello World").count(), 2)
        eq(Regex("(?U)\\w+").find("ünïcode!")?.value, "ünïcode")
    },
    Case("regex/backtracking-bounded") {
        val r = Regex("(a|b)*c")
        eq(r.matches("ab".repeat(200) + "c"), true)
        eq(r.matches("ab".repeat(200)), false)
        eq(Regex("(\\w+)\\s\\1").find("the the cat")?.value, "the the")
    },
)
