/* NONOS Operating System
 * Copyright (C) 2026 NONOS Contributors
 * SPDX-License-Identifier: AGPL-3.0-or-later
 *
 * kotlin-test cases of numbers: overflow, unsigned types, floating point
 * printing and rounding, kotlin.math, bits and the big numbers of
 * java.math.
 */
import java.math.BigDecimal
import java.math.BigInteger
import java.math.RoundingMode
import kotlin.math.*

val numberCases = listOf(
    Case("numbers/int-overflow-wraps") {
        eq(Int.MAX_VALUE + 1, Int.MIN_VALUE)
        eq(Int.MIN_VALUE / -1, Int.MIN_VALUE)
        eq(Long.MAX_VALUE * 2, -2L)
        eq((-7) / 2, -3)
        eq((-7) % 2, -1)
        eq((-7).mod(2), 1)
        eq(Math.floorDiv(-7, 2), -4)
    },
    Case("numbers/division-by-zero") {
        val zero = "0".toInt()
        eq(thrown { 1 / zero }, "ArithmeticException")
        eq(1.0 / zero, Double.POSITIVE_INFINITY)
        eq((0.0 / zero).isNaN(), true)
        eq(Double.NaN == Double.NaN, false)
        eq(Math.addExact(1, 2), 3)
        eq(thrown { Math.addExact(Int.MAX_VALUE, 1) }, "ArithmeticException")
    },
    Case("numbers/unsigned") {
        val u: UInt = 4_000_000_000u
        eq(u.toString(), "4000000000")
        eq((u + 500_000_000u).toString(), "205032704")
        eq((0u - 1u), UInt.MAX_VALUE)
        eq(ULong.MAX_VALUE.toString(), "18446744073709551615")
        eq((255).toUByte().toInt(), 255)
        eq((-1).toUInt().toString(16), "ffffffff")
        eq(200u.toUByte().toByte(), (-56).toByte())
    },
    Case("numbers/double-printing") {
        eq((0.1 + 0.2).toString(), "0.30000000000000004")
        eq(1e21.toString(), "1.0E21")
        eq(100.0.toString(), "100.0")
        eq((1.0 / 3).toFloat().toString(), "0.33333334")
        eq(Double.MIN_VALUE.toString(), "4.9E-324")
        eq((-0.0).toString(), "-0.0")
    },
    Case("numbers/rounding") {
        eq(2.5.roundToInt(), 3)
        eq((-2.5).roundToInt(), -2)
        eq(2.5.roundToLong(), 3L)
        eq(round(2.5), 2.0)
        eq(floor(-1.5), -2.0)
        eq(ceil(-1.5), -1.0)
        eq(truncate(-1.7), -1.0)
        eq(1e20.toInt(), Int.MAX_VALUE)
        eq(Double.NaN.toInt(), 0)
    },
    Case("numbers/math-functions") {
        eq(sqrt(144.0), 12.0)
        eq(2.0.pow(10), 1024.0)
        eq(hypot(3.0, 4.0), 5.0)
        eq(abs(-7), 7)
        eq(max(3, 9) + min(3, 9), 12)
        holds(abs(ln(E) - 1.0) < 1e-15, "ln(e) is 1")
        holds(abs(log10(1000.0) - 3.0) < 1e-15, "log10(1000) is 3")
        eq(sign(-4.2), -1.0)
        holds(abs(sin(PI / 6) - 0.5) < 1e-15, "sin of pi/6 is one half")
        holds(abs(atan2(1.0, 1.0) - PI / 4) < 1e-15, "atan2(1, 1) is pi/4")
    },
    Case("numbers/bits") {
        eq(0b1011.countOneBits(), 3)
        eq(1.shl(10), 1024)
        eq((-16).shr(2), -4)
        eq((-16).ushr(28), 15)
        eq(0x0F0F.inv() and 0xFFFF, 0xF0F0)
        eq(0x80.takeHighestOneBit(), 0x80)
        eq(40.countTrailingZeroBits(), 3)
        eq(1.rotateLeft(33), 2)
        eq(java.lang.Long.toBinaryString(5L), "101")
    },
    Case("numbers/radix-and-conversion") {
        eq(255.toString(2), "11111111")
        eq((-255).toString(16), "-ff")
        eq(Long.MAX_VALUE.toString(36), "1y2p0ij32e8e7")
        eq(300.toByte(), 44.toByte())
        eq(70000.toShort(), 4464.toShort())
        eq('A'.code.toChar(), 'A')
        eq(3.99.toInt(), 3)
    },
    Case("numbers/big-integer") {
        eq((1..30).fold(BigInteger.ONE) { a, i -> a * i.toBigInteger() }.toString(),
            "265252859812191058636308480000000")
        eq(BigInteger.TWO.pow(100).toString(16), "1" + "0".repeat(25))
        eq(BigInteger("123456789012345678901234567890").mod(97.toBigInteger()).toInt(), 52)
        eq(BigInteger.valueOf(97).isProbablePrime(20), true)
        eq(BigInteger("1000000007").modPow(BigInteger.TEN, BigInteger("998244353")).toLong() >= 0, true)
    },
    Case("numbers/big-decimal") {
        eq(BigDecimal("0.1") + BigDecimal("0.2"), BigDecimal("0.3"))
        eq(BigDecimal("10").divide(BigDecimal("3"), 5, RoundingMode.HALF_UP).toString(), "3.33333")
        eq(BigDecimal("2.50").setScale(0, RoundingMode.HALF_EVEN).toString(), "2")
        eq(BigDecimal("1.10").stripTrailingZeros().toPlainString(), "1.1")
        eq(BigDecimal("1E+3").toPlainString(), "1000")
    },
)
