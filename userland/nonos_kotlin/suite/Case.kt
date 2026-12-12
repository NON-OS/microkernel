/* NONOS Operating System
 * Copyright (C) 2026 NONOS Contributors
 * SPDX-License-Identifier: AGPL-3.0-or-later
 *
 * One case of kotlin-test and the checks a case makes. A check that does
 * not hold throws Failed with what was seen and what was wanted, which the
 * runner records as the reason of a FAIL.
 */
class Case(val name: String, val body: () -> Unit)

class Failed(why: String) : Exception(why)

fun eq(actual: Any?, wanted: Any?) {
    if (actual != wanted) throw Failed("got <$actual>, wanted <$wanted>")
}

fun holds(condition: Boolean, what: String) {
    if (!condition) throw Failed("does not hold: $what")
}

/* The class of what `block` throws, or Failed when it throws nothing. */
fun thrown(block: () -> Any?): String {
    val gave = try {
        block()
    } catch (t: Throwable) {
        return t::class.java.simpleName
    }
    throw Failed("threw nothing, gave <$gave>")
}

/* The directory the cases that write files work in: a fresh one under the
 * root of the run, removed with its files once the case is done. */
fun <T> inFiles(root: String, block: (java.io.File) -> T): T {
    val dir = java.io.File(root, "kotlin-test-files")
    dir.deleteRecursively()
    if (!dir.mkdirs()) throw Failed("could not make $dir")
    try {
        return block(dir)
    } finally {
        dir.deleteRecursively()
    }
}
