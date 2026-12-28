"""The test suite of CPython on NONOS, one test module at a time, in this process.

    cpython /usr/lib/nonos_regrtest.py [resume] [-u RESOURCES]

The suite comes as python314-tests.zip on the packages drive, at
/pkg/python: some 8 MB the store has no room for beside the rest of a
development image. The store holds at most 512 entries and Lib/test is some
1700 files, and the tests read data beside their modules, which a zip on
sys.path does not give them. So the first run in a boot unpacks it to /tmp/p
and runs the tests from there.

the runner of regrtest spawns a worker process per test or, with
--single-process, runs every test in one process and loses the whole run to
the first test that ends the interpreter. NONOS has no fork and no exec, so
this drives regrtest one module per call instead, recording in
/tmp/regrtest.at which module is running:

    <index> <state> <pass> <fail> <skip> <crash> <other>

with state r (that module is running) or n (the batch ended cleanly and
<index> is next). While a module runs, a thread stamps BEAT with the time
every BEAT_SECONDS. `resume` after a run that ended reports an r and goes on
after it: as HUNG when the stamp is fresh, so the interpreter was alive
until the driving script Ctrl+C ended it, and as CRASH when the stamp is
older, so the interpreter ended by itself, about when the stamp says. Both
count as crash. A batch stops starting modules after BATCH_SECONDS and
exits, so the Terminal running it comes back. Each module prints

    RESULT <name> PASS | FAIL | SKIP | ENV_CHANGED | NO_TESTS | INTERRUPTED | ERROR | HUNG | CRASH

ERROR is regrtest itself raising around the module, its last traceback
line printed above it.

and the last line is

    SUMMARY modules <n> pass <p> fail <f> skip <s> crash <c> other <o>

A module that hangs stops the run: regrtest --timeout ends it from a
watchdog thread, and a thread on NONOS cannot yet end the process it is in
(the kernel has no group exit yet). Such a module
goes in NONOS_SKIP below, with its reason, once a boot has shown it hangs."""

import os
import sys
import time

# The Linux baseline runs this same file on the same CPython with
# NONOS_REGRTEST_ZIP (the zip of the suite, as the drive carries it) and
# NONOS_REGRTEST_DIR (a directory of its own for /tmp files); on NONOS
# neither is set. Its RESULT and SUMMARY lines, from a CPython built for
# Linux and run under env -i with PATH, HOME and LANG alone, so no proxy or
# terminal of the build machine reaches a test, are test/regrtest.expected.
TESTS_ZIP = os.environ.get("NONOS_REGRTEST_ZIP", "/pkg/python/python%d%d-tests.zip" % sys.version_info[:2])
WORK = os.environ.get("NONOS_REGRTEST_DIR", "/tmp")
UNPACKED = WORK + "/p"   # /tmp/p on NONOS, also named by build.sh nonos-regrtest.pth
AT = WORK + "/regrtest.at"
DONE = WORK + "/regrtest.done"
BATCH_SECONDS = 240
BEAT = WORK + "/regrtest.beat"
BEAT_SECONDS = 10
# A module still running this long has the stack of every thread written to the
# Terminal under "Timeout (0:03:00)!" (the watchdog of the faulthandler, which only
# writes: it cannot end the process on NONOS), so a module the round ends
# as HUNG shows where it waits.
HANG_DUMP_SECONDS = 180

# Modules not run, each with why. Filled from boots, never to hide a failure:
# only a module that cannot finish at all on NONOS goes here.
NONOS_SKIP = {}

# the exit codes of regrtest (Lib/test/libregrtest/utils.py).
CODES = {0: "PASS", 2: "FAIL", 3: "ENV_CHANGED", 4: "NO_TESTS", 130: "INTERRUPTED"}
COUNTED = ("pass", "fail", "skip", "crash", "other")


def unpack():
    """The suite under UNPACKED, unpacked once a boot, and on sys.path."""
    marker = os.path.join(UNPACKED, ".unpacked")
    if not os.path.exists(marker):
        if not os.path.isfile(TESTS_ZIP):
            sys.exit(f"nonos_regrtest: no suite at {TESTS_ZIP}: boot with the packages drive "
                     "of tools/nonos-dev-image --rust-drive")
        import zipfile
        with zipfile.ZipFile(TESTS_ZIP) as z:
            z.extractall(UNPACKED)
        open(marker, "w").close()
    if UNPACKED not in sys.path:
        sys.path.insert(0, UNPACKED)


def all_tests():
    from test.libregrtest.findtests import findtests
    return sorted(findtests())


def read_state(n):
    try:
        with open(AT) as f:
            at, state, *counts = f.read().split()
        counts = dict(zip(COUNTED, map(int, counts)))
        at = int(at)
    except (OSError, ValueError):
        return 0, {k: 0 for k in COUNTED}, True
    return at, counts, state


def write_state(i, state, counts):
    with open(AT, "w") as f:
        f.write(f"{i} {state} " + " ".join(str(counts[k]) for k in COUNTED) + "\n")


def heartbeat():
    """Stamp BEAT with the wall clock every BEAT_SECONDS, for good."""
    while True:
        try:
            with open(BEAT, "w") as f:
                f.write(f"{time.time():.0f}\n")
        except OSError:
            pass
        time.sleep(BEAT_SECONDS)


def ended(name):
    """How the interpreter running `name` ended: HUNG or CRASH, and when."""
    try:
        with open(BEAT) as f:
            last = float(f.read().split()[0])
    except (OSError, ValueError, IndexError):
        return f"RESULT {name} CRASH (no heartbeat)"
    age = time.time() - last
    if age <= 3 * BEAT_SECONDS:
        return f"RESULT {name} HUNG (alive until the round ended)"
    return f"RESULT {name} CRASH (the interpreter ended about {age:.0f} s before this resume)"


def run_one(name, use):
    """regrtest on one module, in this process: its exit code."""
    import threading
    from test.libregrtest.main import main
    # -q keeps a passing module to its result line; -W prints a failing
    # the whole output of the module, the tracebacks the failure counts rest on.
    argv = ["nonos_regrtest", "--single-process", "--no-randomize", "-q", "-W"]
    if use:
        argv += ["-u", use]
    sys.argv = argv + [name]
    # the setup of regrtest saves the process hooks as the originals and puts
    # its own in their place, once per process as it expects to run. Called
    # again, it would save its own hook as the original and call itself
    # until the recursion limit: put the real ones back after each module.
    hooks = sys.excepthook, sys.unraisablehook, threading.excepthook
    import faulthandler
    faulthandler.dump_traceback_later(HANG_DUMP_SECONDS, file=sys.__stderr__)
    try:
        main()
    except SystemExit as e:
        return e.code if isinstance(e.code, int) else 1
    except Exception:
        # regrtest itself failed around the module (its setup, say): that
        # the result of the module, not the end of the run.
        import traceback
        last = traceback.format_exc().strip().splitlines()[-1]
        print(f"  regrtest raised: {last}", flush=True)
        return None
    finally:
        faulthandler.cancel_dump_traceback_later()
        sys.excepthook, sys.unraisablehook, threading.excepthook = hooks
    return 0


def kept_summary():
    """The SUMMARY line the done mark keeps, or, for a mark that keeps none,
    that the run is complete."""
    try:
        with open(DONE) as f:
            line = f.readline().rstrip("\n")
    except OSError:
        line = ""
    return line if line.startswith("SUMMARY modules ") else "SUMMARY already complete in this boot"


def main():
    args = sys.argv[1:]
    unpack()
    use = ""
    if "-u" in args:
        use = args[args.index("-u") + 1]
    tests = all_tests()
    n = len(tests)
    counts = {k: 0 for k in COUNTED}
    start = 0
    if args and args[0] == "resume":
        if os.path.exists(DONE):
            # The summary the mark keeps, said again: the run that said it
            # may have ended past its share of the serial console.
            print(kept_summary(), flush=True)
            return 0
        at, counts, state = read_state(n)
        if state is not True:
            if state == "n":
                start = at
            else:
                if at < n:
                    counts["crash"] += 1
                    print(ended(tests[at]), flush=True)
                start = at + 1
    for name, why in NONOS_SKIP.items():
        if start == 0:
            print(f"RESULT {name} SKIP (NONOS: {why})", flush=True)
    import threading
    threading.Thread(target=heartbeat, daemon=True).start()
    batch = time.monotonic()
    for i in range(start, n):
        name = tests[i]
        if i > start and time.monotonic() - batch > BATCH_SECONDS:
            write_state(i, "n", counts)
            print(f"BATCH stops before {i} {name}: run cpython /usr/lib/nonos_regrtest.py resume", flush=True)
            return 0
        if name in NONOS_SKIP:
            counts["skip"] += 1
            continue
        print(f"RUN {i} {name}", flush=True)
        write_state(i, "r", counts)
        code = run_one(name, use)
        word = "ERROR" if code is None else CODES.get(code, "OTHER")
        key = {"PASS": "pass", "FAIL": "fail", "NO_TESTS": "skip"}.get(word, "other")
        counts[key] += 1
        print(f"RESULT {name} {word} (code {code})", flush=True)
    os.remove(AT)
    summary = f"SUMMARY modules {n} " + " ".join(f"{k} {counts[k]}" for k in COUNTED)
    with open(DONE, "w") as f:
        f.write(summary + "\n")
    print(summary, flush=True)
    return 0 if counts["fail"] == counts["crash"] == 0 else 1


if __name__ == "__main__":
    sys.exit(main())
