"""The reverts of console.c, the write to stdout, in the form of
reverts.py: name -> (test, binary, [(file, fixed, before)])."""

CONSOLE = "src/nonos/console.c"

CONSOLE_REVERTS = {
    "console-wait": ("console_full_waits", "tests", [
        (CONSOLE, "\t\tif (r == -EAGAIN && !nonblock) {\n", "\t\tif (0) {\n"),
    ]),
    "console-sleeps": ("console_full_waits", "tests", [
        (CONSOLE, "\t\t\t__nonos_sleep_ms(ms);\n\t\t\tif (ms < 10) ms++;\n",
         "\t\t\t__nonos_trap(MK_YIELD, 0, 0, 0, 0, 0, 0);\n"),
    ]),
    "console-backoff": ("console_full_waits", "tests", [
        (CONSOLE, "\t\t\tif (ms < 10) ms++;\n", ""),
    ]),
    "console-read-sleeps": ("console_empty_waits", "tests", [
        ("src/nonos/fd.c", "\t\t__nonos_sleep_ms(ms);\n\t\tif (ms < 10) ms++;\n",
         "\t\t__nonos_trap(MK_YIELD, 0, 0, 0, 0, 0, 0);\n"),
    ]),
    "console-read-backoff": ("console_empty_waits", "tests", [
        ("src/nonos/fd.c", "\t\t__nonos_sleep_ms(ms);\n\t\tif (ms < 10) ms++;\n", "\t\t__nonos_sleep_ms(ms);\n"),
    ]),
    "console-nonblock": ("console_nonblock", "tests", [
        (CONSOLE, "\t\tif (r == -EAGAIN && !nonblock) {\n", "\t\tif (r == -EAGAIN) {\n"),
    ]),
    "console-broken": ("console_broken", "tests", [
        (CONSOLE, "r == -EAGAIN || r == -EPIPE ? r : -EIO;", "r == -EAGAIN ? r : -EIO;"),
    ]),
    "console-nonblock-flag": ("console_nonblock", "tests", [
        ("src/nonos/fd.c", "__nonos_console_write(buf, len, ofd_flags(o) & O_NONBLOCK);",
         "__nonos_console_write(buf, len, 0);"),
    ]),
}
