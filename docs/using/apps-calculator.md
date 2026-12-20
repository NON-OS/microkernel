# Everyday apps: the Calculator

The keys of the Calculator, its errors and its limits.

## Calculator

Calculator does arithmetic in five modes, picked from the rail at the side of its window: Basic, Scientific, Programmer, Convert and History.

- Numbers are fixed point: an `i128` with 8 digits after the point. You can type 16 digits before the point; more are ignored. A result too large stops with an error and never wraps.
- Typing digits after the point has a fault in this release. The first digit after the point lands in the hundredths place, so `1`, `.`, `5` enters 1.05, and only seven digits after the point are taken. A pasted number is typed the same way and has the same fault. Results are not affected: `1`, `/`, `4`, `=` shows 0.25, so enter a fraction as a division. This is read from the code and was not observed on a running image.
- Scientific adds sin, cos and tan and their inverses, ln, log to base 10, exp, `n!`, `x²`, `xʸ`, `π` and `e`. Angles are in radians: there is no degree switch. The factorial `n!` takes a whole number from 0, and `28!` is the largest it can show.
- Programmer works on a 32-bit word in HEX, DEC, OCT or BIN, signed in DEC only, with AND, OR, XOR, NOT, `<<` and `>>`.
- Convert has four groups. Length: millimetre, centimetre, metre, kilometre, inch, foot, mile. Weight: milligram, gram, kilogram, tonne, ounce, pound. Temperature: Celsius, Fahrenheit, Kelvin. Data: bit, byte, kibibyte, mebibyte, gibibyte, tebibyte. There is no currency, on purpose: Calculator has no source of live exchange rates, and fixed ones would give wrong answers that look right.
- History holds the last 32 results, newest first. Scroll it with the wheel or `Up` and `Down`. A click on a row puts its result back on the Basic keypad.

### Calculator keys

Letters work in either case, except `m` and `M`.

| Key | Action |
|---|---|
| `0` to `9`, `.` | Type a number |
| `+`, `-`, `*` or `x`, `/` | Add, subtract, multiply, divide |
| `=` or `Enter` | Equals |
| `%`, `n`, `r`, `q`, `i` | Percent, change sign, square root, square, reciprocal |
| `M`, `m` | Store in memory, recall memory |
| `a`, `s`, `l` | Add to memory, subtract from memory, clear memory |
| `c` or `Backspace` | `AC`: clear the entry, the pending sum and any error |
| `Ctrl+V` or `Shift+Insert` | Paste a number or a sum |
| `Esc` | Close the window |

In Programmer mode `a` to `f` are hex digits, as on its keypad, never memory or clear keys, so `Backspace` is the way to clear there. No key deletes a single digit: `Backspace` clears everything, as `AC` does.

### Calculator errors and limits

- Three errors take the place of a number. `Cannot divide by zero`. `Result too large`, for any overflow, a conversion included. `Not defined`, for the square root of a negative, the logarithm of zero or less, an inverse sine or cosine outside -1 to 1, a tangent that has no finite value, a negative number to a fractional power, or the factorial of a negative or fractional number. After an error, digits and operators are ignored until you clear with `AC`.
- A paste is entered as the keys that would type it: a number such as `1,234.56`, or a sum such as `100/8-2`. Anything else, a word, a date or `3,5`, is refused whole and the display keeps its number.
- Calculator cannot copy its result to the clipboard.
- History, memory and the mode last as long as the window. Calculator holds no FileSystem capability, so it reads and writes no file.
