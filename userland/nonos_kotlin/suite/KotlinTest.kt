/* NONOS Operating System
 * Copyright (C) 2026 NONOS Contributors
 * SPDX-License-Identifier: AGPL-3.0-or-later
 *
 * kotlin-test: behaviour tests of the Kotlin standard library and of the
 * Kotlin language on the Java runtime, each one case (Cases*.kt), run in
 * one VM. On NONOS `java-test kotlin` (userland/capsule_java_test) starts
 * it, and the class KotlinTest takes the same arguments on Linux: none
 * starts from the first case, N from case N (the counts are then of the
 * cases from N on, the total still of the whole list), resume from the
 * place the last run left (Place.kt). Records, in the format of ocaml-test
 * (userland/nonos_ocaml/suite/runner.c): RUN N NAME, then PASS NAME or
 * FAIL NAME (WHY); CRASH NAME on a resume, for a case that ended the
 * process or was stopped; BATCH where a batch stops; and a final SUMMARY.
 * The place and the files live under /tmp, or the directory
 * KOTLIN_TEST_ROOT names; KOTLIN_TEST_BATCH is the seconds a batch runs.
 */
@file:JvmName("KotlinTest")

import java.io.File
import kotlin.system.exitProcess

const val BATCH_SECONDS = 240L

fun allCases(root: String): List<Case> =
    collectionCases + stringCases + regexCases + numberCases + languageCases +
        moreLanguageCases + sequenceCases + libraryCases + threadCases + platformCases + fileCases(root)

fun main(args: Array<String>) {
    exitProcess(run(args))
}

/* The case to start from, or -1 once the refusal is recorded. */
fun start(args: Array<String>, size: Int, done: File): Int {
    val n = when (args.size) {
        0 -> 0
        1 -> if (args[0].all { it in '0'..'9' }) args[0].toIntOrNull() ?: -1 else -1
        else -> -1
    }
    /* N one past the last case runs none and gives the summary: a new boot
     * starts there once the last case was begun and not ended. */
    if (n < 0 || n > size) {
        record("kotlin-test: usage: java-test kotlin [resume | N], N from 0 to $size")
        return -1
    }
    /* A new run: the done mark of an earlier one no longer holds. */
    if (done.exists() && !done.delete()) {
        record("kotlin-test: could not clear $done")
        return -1
    }
    return n
}

fun run(args: Array<String>): Int {
    val root = System.getenv("KOTLIN_TEST_ROOT")?.takeIf { it.isNotEmpty() } ?: "/tmp"
    val batchEnv = System.getenv("KOTLIN_TEST_BATCH")
    val batchSeconds = batchEnv?.toLongOrNull()?.takeIf { it >= 0 } ?: BATCH_SECONDS
    val cases = allCases(root)
    val names = cases.map { it.name }
    if (names.toSet().size != names.size) {
        record("kotlin-test: two cases share a name")
        return 2
    }
    val place = Place(File(root, "kotlin-test.at"))
    val done = File(root, "kotlin-test.done")
    val resuming = args.size == 1 && args[0] == "resume"
    if (resuming && done.exists()) {
        /* The summary the mark keeps, said again: the run that said it may
         * have ended past its share of the serial console. */
        record(kept(done))
        return 0
    }
    val from = if (resuming) place.resume(names).first else start(args, cases.size, done)
    if (from < 0) return 2
    val began = System.nanoTime()
    for (i in from until cases.size) {
        /* The place already reads `i n`: the last case marked it on its end. */
        if (i > from && (System.nanoTime() - began) / 1_000_000_000L >= batchSeconds) {
            record("BATCH stops before $i ${names[i]}: run java-test kotlin resume")
            return 0
        }
        record("RUN $i ${names[i]}")
        place.mark(i, 'r')
        val why = verdict(cases[i])
        place.counts[if (why == null) Place.PASS else Place.FAIL]++
        /* The verdict is kept before it is printed: a stop between the two
         * leaves the case without a record on serial, never charged twice
         * (once as PASS, once as a CRASH on the resume). */
        place.mark(i + 1, 'n')
        record(if (why == null) "PASS ${names[i]}" else "FAIL ${names[i]} ($why)")
    }
    val c = place.counts
    val summary = "SUMMARY total ${cases.size} pass ${c[Place.PASS]} fail ${c[Place.FAIL]} " +
        "crash ${c[Place.CRASH]} timeout 0 skip 0"
    record(summary)
    place.mark(cases.size, 'd')
    if (!runCatching { done.writeText(summary + "\n"); true }.getOrDefault(false)) {
        record("DONE mark not written: $done")
    }
    return if (c[Place.FAIL] + c[Place.CRASH] != 0) 1 else 0
}

/* Null when the case passes, else the reason it does not, on one line. */
fun verdict(case: Case): String? = try {
    case.body()
    null
} catch (f: Failed) {
    f.message?.replace('\n', ' ') ?: "failed"
} catch (t: Throwable) {
    "${t::class.java.name}: ${t.message}".replace('\n', ' ')
}

/* The SUMMARY line the done mark keeps, or, for a mark that keeps none, that
 * the run is complete. */
fun kept(done: File): String {
    val line = runCatching { done.readText().lineSequence().first() }.getOrDefault("")
    return if (line.startsWith("SUMMARY total ")) line else "SUMMARY already complete in this boot"
}
