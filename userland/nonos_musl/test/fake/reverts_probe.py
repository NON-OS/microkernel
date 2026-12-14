"""The development probe (dev/probe.c) in the form of reverts.py, as the
exact text each argument is: each one changed is a probe that asks for
more than the probe page allows, or another call."""

PROBE = "dev/probe.c"

# name: (test, binary, [(file, fixed text, text before the fix)])
PROBE_ARGS = {
    "probe-tool-form-bit": ("probe_tool_form", "probe_tests", [(PROBE, "req.reserved = PROBE_TOOL_FORM;", "req.reserved = 0;")]),
    "probe-image-elf": ("probe_tool_form", "probe_tests", [(PROBE, "image = 0x45504f4eu;", "image = 0x464c457fu;")]),
    "probe-root": ("probe_tool_form", "probe_tests", [(PROBE, "root = '/';", "root = '.';")]),
    "probe-no-trailer": ("probe_tool_form", "probe_tests", [(PROBE, "req.trailer_len = 0;", "req.trailer_len = 4;")]),
    "probe-sign-out": ("probe_local_sign", "probe_tests", [
        (PROBE, "sizeof image, 0, 0, 0, 0);", "sizeof image, 0, (long)image, sizeof image, 0);"),
    ]),
    "probe-sign-caps": ("probe_local_sign", "probe_tests", [(PROBE, "sizeof image, 0, 0, 0, 0);", "sizeof image, 1, 0, 0, 0);")]),
    "probe-sign-zero": ("probe_local_sign", "probe_tests", [(PROBE, "image[i] = 0;", "image[i] = i;")]),
}
