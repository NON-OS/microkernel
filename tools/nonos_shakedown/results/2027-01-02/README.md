# Shakedown, 2027-01-02

5 passed, 0 failed, 0 skipped.

| Item | Value |
|---|---|
| Commit of the checkout | `05351bd1fdef7444c3900bfd204768d4b8196a7f` |
| Image, sha256 | `6e0d80af31496a13a3a90d50f339b0b891751bfc26acce7f51051d2881bf2182` |
| Processor of the host | AMD Ryzen 9 7900 12-Core Processor, `kvm` |

| Test | Result | Time | What it shows |
|---|---|---:|---|
| [terminal](terminal/serial.txt) | pass | 44 s | The Terminal reads the kernel's own log: the handoff line is found and said. |
| [editor-python](editor-python/serial.txt) | pass | 77 s | A program is typed in the Editor, saved, and run by the native Python: it counts the primes below 1000. |
| [linux-python](linux-python/serial.txt) | pass | 65 s | Python from the packages drive adds the numbers to 100 in its box. |
| [linux-rust](linux-rust/serial.txt) | pass | 130 s | A Rust package is made and built by cargo inside the system, and its program runs: a Linux toolchain with no Linux kernel under it. |
| [power-off](power-off/serial.txt) | pass | 44 s | The Power key asks, Power Off is chosen, and the kernel leaves. |

## terminal

![terminal, review](terminal/review.png)
![terminal, desktop](terminal/desktop.png)
![terminal, handoff](terminal/handoff.png)

## editor-python

![editor-python, review](editor-python/review.png)
![editor-python, desktop](editor-python/desktop.png)
![editor-python, written](editor-python/written.png)
![editor-python, ran](editor-python/ran.png)

## linux-python

![linux-python, review](linux-python/review.png)
![linux-python, desktop](linux-python/desktop.png)
![linux-python, ran](linux-python/ran.png)

## linux-rust

![linux-rust, review](linux-rust/review.png)
![linux-rust, desktop](linux-rust/desktop.png)
![linux-rust, built](linux-rust/built.png)

## power-off

![power-off, review](power-off/review.png)
![power-off, desktop](power-off/desktop.png)
![power-off, asked](power-off/asked.png)
