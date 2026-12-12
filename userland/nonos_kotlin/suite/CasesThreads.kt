/* NONOS Operating System
 * Copyright (C) 2026 NONOS Contributors
 * SPDX-License-Identifier: AGPL-3.0-or-later
 *
 * kotlin-test cases of threads on the Java runtime: kotlin.concurrent,
 * monitors, locks and conditions, atomics, latches, executors and thread locals.
 */
import java.util.concurrent.ConcurrentHashMap
import java.util.concurrent.CountDownLatch
import java.util.concurrent.Executors
import java.util.concurrent.TimeUnit
import java.util.concurrent.atomic.AtomicInteger
import java.util.concurrent.atomic.AtomicLong
import java.util.concurrent.locks.ReentrantLock
import kotlin.concurrent.thread
import kotlin.concurrent.withLock

val threadCases = listOf(
    Case("threads/start-and-join") {
        val cell = IntArray(1)
        val t = thread(name = "second") { cell[0] = 42 }
        t.join(60_000)
        eq(cell[0], 42)
        eq(t.isAlive, false)
        eq(t.name, "second")
    },
    Case("threads/synchronized-counter") {
        val lock = Any()
        var n = 0
        val ts = List(4) { thread { repeat(2_000) { synchronized(lock) { n++ } } } }
        ts.forEach { it.join(120_000) }
        eq(n, 8_000)
    },
    Case("threads/reentrant-lock-and-atomics") {
        val lock = ReentrantLock()
        val sum = AtomicLong()
        var guarded = 0
        val ts = List(3) { k -> thread { repeat(1_000) { sum.addAndGet(k + 1L); lock.withLock { guarded++ } } } }
        ts.forEach { it.join(120_000) }
        eq(sum.get(), 6_000L)
        eq(guarded, 3_000)
        eq(lock.isLocked, false)
    },
    Case("threads/latch-and-condition") {
        val ready = CountDownLatch(3)
        repeat(3) { thread { ready.countDown() } }
        eq(ready.await(60, TimeUnit.SECONDS), true)
        val lock = ReentrantLock()
        val changed = lock.newCondition()
        var value = 0
        val waiter = thread { lock.withLock { while (value == 0) changed.await(); value++ } }
        lock.withLock { value = 1; changed.signalAll() }
        waiter.join(60_000)
        eq(value, 2)
    },
    Case("threads/executor-futures") {
        val pool = Executors.newFixedThreadPool(2)
        try {
            val fs = (1..8).map { n -> pool.submit<Int> { n * n } }
            eq(fs.sumOf { it.get(60, TimeUnit.SECONDS) }, 204)
        } finally {
            pool.shutdown()
        }
        eq(pool.awaitTermination(60, TimeUnit.SECONDS), true)
    },
    Case("threads/concurrent-map") {
        val m = ConcurrentHashMap<Int, AtomicInteger>()
        val ts = List(4) { thread { for (i in 0 until 500) m.computeIfAbsent(i % 10) { AtomicInteger() }.incrementAndGet() } }
        ts.forEach { it.join(120_000) }
        eq(m.size, 10)
        eq(m.values.sumOf { it.get() }, 2_000)
    },
    Case("threads/thread-local-and-interrupt") {
        val local = ThreadLocal.withInitial { "main" }
        var other = ""
        thread { other = local.get(); local.set("changed") }.join(60_000)
        eq(other, "main")
        eq(local.get(), "main")
        var caught = false
        val sleeper = thread { try { Thread.sleep(600_000) } catch (e: InterruptedException) { caught = true } }
        sleeper.interrupt()
        sleeper.join(60_000)
        eq(caught, true)
    },
    Case("threads/uncaught-in-thread") {
        var seen: String? = null
        val t = thread(start = false) { throw IllegalStateException("in thread") }
        t.setUncaughtExceptionHandler { _, e -> seen = e.message }
        t.start()
        t.join(60_000)
        eq(seen, "in thread")
    },
)
