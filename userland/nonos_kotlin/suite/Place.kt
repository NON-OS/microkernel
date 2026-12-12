/* NONOS Operating System
 * Copyright (C) 2026 NONOS Contributors
 * SPDX-License-Identifier: AGPL-3.0-or-later
 *
 * The place of the run, kept in a file so a later `java-test kotlin resume`
 * goes on from it: the index of a case, its state (r running, n next, d
 * done) and the counts of pass, fail and crash so far, in the format of the
 * place file of lua-test (userland/nonos_lua/suite/place.h).
 */
import java.io.File
import java.io.RandomAccessFile

class Place(private val at: File) {
    val counts = IntArray(3)
    private var file: RandomAccessFile? = null

    /* Every mark has the same width, so each one replaces the last in place. */
    fun mark(i: Int, state: Char) {
        val line = String.format(java.util.Locale.ROOT, "%6d %c %6d %6d %6d\n",
            i, state, counts[PASS], counts[FAIL], counts[CRASH])
        try {
            val f = file ?: RandomAccessFile(at, "rw").also { file = it }
            f.seek(0)
            f.write(line.toByteArray(Charsets.US_ASCII))
            f.fd.sync()
        } catch (e: java.io.IOException) {
            record("MARK $i $state not written: ${e.message}")
        }
    }

    /* Where the last run left off: the case to start from. A case found
     * running there ended the process or was stopped and is charged as a
     * crash. No readable mark starts from the first case. */
    fun resume(names: List<String>): Pair<Int, Boolean> {
        val words = try {
            at.readText(Charsets.US_ASCII).trim().split(Regex("\\s+"))
        } catch (e: java.io.IOException) {
            return Pair(0, true)
        }
        val n = names.size
        val i = words.getOrNull(0)?.toIntOrNull()
        val state = words.getOrNull(1)
        val c = words.drop(2).mapNotNull { it.toIntOrNull() }
        if (words.size != 5 || i == null || i !in 0..n || c.size != 3 || state !in setOf("r", "n", "d")) {
            return Pair(0, true)
        }
        c.forEachIndexed { k, v -> counts[k] = v }
        return when (state) {
            "n" -> Pair(i, false)
            "d" -> Pair(n, false)
            else -> {
                if (i < n) {
                    counts[CRASH]++
                    record("CRASH ${names[i]} (it ended the process or was stopped)")
                }
                Pair(minOf(i + 1, n), false)
            }
        }
    }

    companion object {
        const val PASS = 0
        const val FAIL = 1
        const val CRASH = 2
    }
}

/* One record line on standard output, flushed at once, so the output of
 * a case never holds one back. */
fun record(line: String) {
    System.out.println(line)
    System.out.flush()
}
