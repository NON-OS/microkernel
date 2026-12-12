/* NONOS Operating System
 * Copyright (C) 2026 NONOS Contributors
 * SPDX-License-Identifier: AGPL-3.0-or-later
 *
 * kotlin-test cases of the platform under the standard library: clocks
 * and kotlin.time, seeded random numbers, digests, Base64, CRC32 and the
 * zlib of java.util.zip, java.time without a zone database, and UUIDs.
 */
import java.io.ByteArrayInputStream
import java.io.ByteArrayOutputStream
import java.security.MessageDigest
import java.time.Duration as JDuration
import java.time.Instant
import java.time.LocalDate
import java.util.Base64
import java.util.UUID
import java.util.zip.CRC32
import java.util.zip.GZIPInputStream
import java.util.zip.GZIPOutputStream
import kotlin.random.Random
import kotlin.time.Duration.Companion.milliseconds
import kotlin.time.Duration.Companion.seconds
import kotlin.time.TimeSource

fun hex(bytes: ByteArray) = bytes.joinToString("") { "%02x".format(it) }

val platformCases = listOf(
    Case("platform/clocks-and-sleep") {
        val mark = TimeSource.Monotonic.markNow()
        val before = System.nanoTime()
        Thread.sleep(20)
        holds(System.nanoTime() - before >= 20_000_000L, "nanoTime moves by the sleep")
        holds(mark.elapsedNow() >= 20.milliseconds, "the monotonic mark sees the sleep")
        holds(System.currentTimeMillis() > 1_600_000_000_000L, "the wall clock is past 2020")
    },
    Case("platform/kotlin-durations") {
        val d = 90.seconds + 1500.milliseconds
        eq(d.toString(), "1m 31.5s")
        eq(d.inWholeMilliseconds, 91_500L)
        eq(kotlin.time.Duration.parse("PT2H3M").inWholeMinutes, 123L)
        eq((3.seconds * 2).toIsoString(), "PT6S")
    },
    Case("platform/seeded-random") {
        val a = Random(42)
        val b = Random(42)
        eq(List(5) { a.nextInt(100) }, List(5) { b.nextInt(100) })
        eq(java.util.Random(42).nextInt(), -1170105035)
        eq((1..10).shuffled(Random(7)).sorted(), (1..10).toList())
        holds(List(1000) { Random.nextDouble() }.all { it >= 0.0 && it < 1.0 }, "doubles in [0, 1)")
    },
    Case("platform/digests") {
        val abc = "abc".toByteArray()
        eq(hex(MessageDigest.getInstance("SHA-256").digest(abc)),
            "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad")
        eq(hex(MessageDigest.getInstance("MD5").digest(abc)), "900150983cd24fb0d6963f7d28e17f72")
        eq(hex(MessageDigest.getInstance("SHA-1").digest(ByteArray(0))), "da39a3ee5e6b4b0d3255bfef95601890afd80709")
    },
    Case("platform/base64-and-crc32") {
        eq(Base64.getEncoder().encodeToString("NONOS kotlin".toByteArray()), "Tk9OT1Mga290bGlu")
        eq(String(Base64.getDecoder().decode("aGVsbG8=")), "hello")
        eq(kotlin.io.encoding.Base64.UrlSafe.encode(byteArrayOf(-5, -1)), "-_8=")
        val crc = CRC32().apply { update("123456789".toByteArray()) }
        eq(crc.value, 0xCBF43926L)
    },
    Case("platform/gzip-round-trip") {
        val text = "the quick brown fox jumps over the lazy dog\n".repeat(200).toByteArray()
        val packed = ByteArrayOutputStream().also { o -> GZIPOutputStream(o).use { it.write(text) } }.toByteArray()
        holds(packed.size < text.size / 10, "200 repeated lines pack to under a tenth")
        eq(packed[0] to packed[1], 0x1f.toByte() to 0x8b.toByte())
        eq(GZIPInputStream(ByteArrayInputStream(packed)).use { it.readBytes() }.contentEquals(text), true)
    },
    Case("platform/time-without-zones") {
        val d = LocalDate.of(2024, 2, 28).plusDays(1)
        eq(d.toString(), "2024-02-29")
        eq(d.plusYears(1).toString(), "2025-02-28")
        eq(d.dayOfWeek.toString(), "THURSDAY")
        eq(Instant.ofEpochSecond(1_000_000_000).toString(), "2001-09-09T01:46:40Z")
        eq(JDuration.ofMinutes(150).toString(), "PT2H30M")
        eq(java.time.temporal.ChronoUnit.DAYS.between(LocalDate.of(2000, 1, 1), d), 8825L)
    },
    Case("platform/uuid") {
        eq(UUID.nameUUIDFromBytes("nonos".toByteArray()).version(), 3)
        val u = UUID.randomUUID()
        eq(UUID.fromString(u.toString()), u)
        eq(u.version(), 4)
        eq(UUID(0x0123456789abcdefL, 0x0fedcba987654321L).toString(), "01234567-89ab-cdef-0fed-cba987654321")
    },
    Case("platform/runtime-facts") {
        holds(Runtime.getRuntime().availableProcessors() >= 1, "at least one processor")
        holds(Runtime.getRuntime().maxMemory() > 16L * 1024 * 1024, "a heap over 16 MiB")
        eq(KotlinVersion.CURRENT.isAtLeast(2, 0), true)
        holds(System.getProperty("java.specification.version").toInt() >= 17, "a Java runtime of 17 or later")
        eq(System.getProperty("file.separator"), "/")
        eq(System.getProperty("line.separator"), "\n")
    },
)
