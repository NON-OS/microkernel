# Everyday apps: the Calculator

The keys of the Calculator, its errors and its limits.

## Calculator

Calculator does arithmetic in five modes, picked from the rail at the side of its window: Basic, Scientific, Programmer, Convert and History ([mode.rs:19](../../userland/capsule_calculator/src/calc/mode.rs#L19 "Basic")).

- Numbers are fixed point: an `i128` with 8 digits after the point ([fixed.rs:17](../../userland/capsule_calculator/src/calc/fixed.rs#L17-L20 "Fixed")). You can type 16 digits before the point; more are ignored ([digit.rs:22](../../userland/capsule_calculator/src/calc/actions/digit.rs#L22 "INTEGER_DIGIT_LIMIT")). A result too large stops with an error and never wraps ([error_text.rs:26](../../userland/capsule_calculator/src/calc/format/error_text.rs#L26 "Overflow")).
- The first digit typed after the point is the tenths, so `1`, `.`, `5` enters 1.5, and at most 8 digits after the point are taken ([digit.rs:48](../../userland/capsule_calculator/src/calc/actions/digit.rs#L48-L55 "tenths")). A pasted number is typed the same way. This is read from the code and was not observed on a running image.
- Scientific ([kind.rs:18](../../userland/capsule_calculator/src/calc/sci/kind.rs#L18 "SciFn")) adds sin, cos and tan and their inverses, ln, log to base 10, exp, `n!`, `x²`, `xʸ`, `π` and `e`. Angles are in radians: there is no degree switch. The factorial `n!` takes a whole number from 0, and `28!` is the largest it can show ([factorial.rs:21](../../userland/capsule_calculator/src/calc/sci/factorial.rs#L21 "28!")).
- Programmer works on a 32-bit word ([mask.rs:17](../../userland/capsule_calculator/src/calc/prog/mask.rs#L17 "BITS")) in HEX, DEC, OCT or BIN ([base.rs:55](../../userland/capsule_calculator/src/calc/prog/base.rs#L55 "HEX")), signed in DEC only, with AND, OR, XOR, NOT, `<<` and `>>`.
- Convert has four groups ([units.rs:29](../../userland/capsule_calculator/src/calc/convert/units.rs#L29 "CATEGORIES")). Length: millimetre, centimetre, metre, kilometre, inch, foot, mile. Weight: milligram, gram, kilogram, tonne, ounce, pound. Temperature: Celsius, Fahrenheit, Kelvin. Data: bit, byte, kibibyte, mebibyte, gibibyte, tebibyte. There is no currency, on purpose: Calculator has no source of live exchange rates, and fixed ones would give wrong answers that look right ([units.rs:27](../../userland/capsule_calculator/src/calc/convert/units.rs#L27 "currency")).
- History holds the last 32 results, newest first ([ring.rs:20](../../userland/capsule_calculator/src/calc/history/ring.rs#L20 "CAP")). Scroll it with the wheel or `Up` and `Down`. A click on a row puts its result back on the Basic keypad ([on_history.rs:30](../../userland/capsule_calculator/src/calc/event/on_history.rs#L30 "Basic")).

### Calculator keys

Letters work in either case, except `m` and `M` ([key_classifier.rs:58](../../userland/capsule_calculator/src/calc/event/key_classifier.rs#L58-L59 "MemoryRecall")). The table follows `classify` ([key_classifier.rs:32](../../userland/capsule_calculator/src/calc/event/key_classifier.rs#L32 "classify")).

| Key | Action |
|---|---|
| `0` to `9`, `.` | Type a number |
| `+`, `-`, `*` or `x`, `/` | Add, subtract, multiply, divide |
| `=` or `Enter` | Equals |
| `%`, `n`, `r`, `q`, `i` | Percent, change sign, square root, square, reciprocal |
| `M`, `m` | Store in memory, recall memory |
| `a`, `s`, `l` | Add to memory, subtract from memory, clear memory |
| `c` or `Backspace` | `AC`: clear the entry, the pending sum and any error |
| `Ctrl+V` or `Shift+Insert` | Paste a number or a sum ([on_paste.rs:17](../../userland/capsule_calculator/src/calc/event/on_paste.rs#L17 "Shift+Insert")) |
| `Esc` | Close the window ([key_classifier.rs:33](../../userland/capsule_calculator/src/calc/event/key_classifier.rs#L33 "0x1B")) |

In Programmer mode `a` to `f` are hex digits, as on its keypad, never memory or clear keys ([key_classifier.rs:26](../../userland/capsule_calculator/src/calc/event/key_classifier.rs#L26-L30 "Programmer")), so `Backspace` is the way to clear there. No key deletes a single digit: `Backspace` clears everything, as `AC` does.

### Calculator errors and limits

- Three errors take the place of a number ([error_text.rs:25](../../userland/capsule_calculator/src/calc/format/error_text.rs#L25-L27 "Cannot divide by zero")). `Cannot divide by zero`. `Result too large`, for any overflow, a conversion included. `Not defined`, for the square root of a negative, the logarithm of zero or less, an inverse sine or cosine outside -1 to 1, a tangent that has no finite value, a negative number to a fractional power, or the factorial of a negative or fractional number. After an error, digits and operators are ignored until you clear with `AC` ([digit.rs:25](../../userland/capsule_calculator/src/calc/actions/digit.rs#L25 "is_error")).
- A paste is entered as the keys that would type it: a number such as `1,234.56`, or a sum such as `100/8-2`. Anything else, a word, a date or `3,5`, is refused whole and the display keeps its number ([paste.rs:24](../../userland/capsule_calculator/src/calc/paste.rs#L24 "refused whole")).
- Calculator cannot copy its result to the clipboard.
- History, memory and the mode last as long as the window. Calculator holds no FileSystem capability, so it reads and writes no file ([Capsule.mk:12](../../userland/capsule_calculator/Capsule.mk#L12 "CAPSULE_REQUIRED_CAPS")).
