"""The reverts of sock.c the loopback and route tests catch
(sock_loop_tests.c), in the form of reverts.py:
name -> (test, binary, [(file, fixed, before)])."""

SOCK = "src/nonos/sock.c"

SOCK_REVERTS = {
    "loop-rx-empty": ("loop_rx_empty", "tests", [
        (SOCK, " && !is_status(r, S_RX_EMPTY))\n\t\t\t\treturn sk_result(OP_RECV, r);",
              ")\n\t\t\t\treturn sk_result(OP_RECV, r);"),
    ]),
    "accept-sleeps": ("accept_empty_waits", "tests", [
        (SOCK, "\t\t__nonos_sleep_ms(ms);\n\t\tif (ms < 10) ms++;\n\t}\n\tstruct nonos_ofd *c",
              "\t\t__nonos_trap(MK_YIELD, 0, 0, 0, 0, 0, 0);\n\t}\n\tstruct nonos_ofd *c"),
    ]),
    "accept-backoff": ("accept_empty_waits", "tests", [
        (SOCK, "\t\t__nonos_sleep_ms(ms);\n\t\tif (ms < 10) ms++;\n\t}\n\tstruct nonos_ofd *c",
              "\t\t__nonos_sleep_ms(ms);\n\t}\n\tstruct nonos_ofd *c"),
    ]),
    "recv-sleeps": ("recv_empty_waits", "tests", [
        (SOCK, "\t\t__nonos_sleep_ms(nap);\n\t\tif (nap < 10) nap++;\n", "\t\t__nonos_trap(MK_YIELD, 0, 0, 0, 0, 0, 0);\n"),
    ]),
    "recv-backoff": ("recv_empty_waits", "tests", [
        (SOCK, "\t\t__nonos_sleep_ms(nap);\n\t\tif (nap < 10) nap++;\n", "\t\t__nonos_sleep_ms(nap);\n"),
    ]),
    "recv-nonblock": ("recv_empty_waits", "tests", [
        (SOCK, "\t\tif (nonblock || timed_out(o, start)) return -EAGAIN;\n\t\t/* Wait, more patiently",
              "\t\tif (timed_out(o, start)) return -EAGAIN;\n\t\t/* Wait, more patiently"),
    ]),
    "poll-no-inbox-sleeps": ("poll_no_inbox_sleeps", "tests", [
        ("src/nonos/poll.c", "\t\t\t__nonos_sleep_ms(nap < 0 || nap > POLL_SLICE_MS ? POLL_SLICE_MS : nap);\n",
         "\t\t\t__nonos_trap(MK_YIELD, 0, 0, 0, 0, 0, 0);\n"),
    ]),
    "poll-no-inbox-slice": ("poll_no_inbox_sleeps", "tests", [
        ("src/nonos/poll.c", "__nonos_sleep_ms(nap < 0 || nap > POLL_SLICE_MS ? POLL_SLICE_MS : nap);",
         "__nonos_sleep_ms(nap < 0 ? POLL_SLICE_MS : nap);"),
    ]),
    "accept-nonblock": ("accept_empty_waits", "tests", [
        (SOCK, "\t\tif ((ofd_flags(o) & O_NONBLOCK) || timed_out(o, start)) { err = -EAGAIN; goto out; }",
              "\t\tif (timed_out(o, start)) { err = -EAGAIN; goto out; }"),
    ]),
    "loop-refused": ("loop_refused", "tests", [
        (SOCK, "\tcase S_CONN_REFUSED: return -ECONNREFUSED;", ""),
    ]),
    # A bind the chosen network refuses read as a protocol fault (EPROTO).
    "bind-route-eacces": ("bind_route_refused", "tests", [
        (SOCK, "\tcase S_NAME_REFUSED: return -EACCES;   /* also a datagram bind off Direct */\n", ""),
    ]),
    # A bind that drops its address: the service would bind 127.0.0.1 as any.
    "bind-carries-ip": ("bind_names_its_address", "tests", [
        (SOCK, "\tmemcpy(b + 4, ip, 4);\n\tmemcpy(b + 8, &port, 2);\n\tlong r = sk_call(OP_BIND",
              "\tmemcpy(b + 8, &port, 2);\n\tlong r = sk_call(OP_BIND"),
    ]),
    # getsockname naming any address whatever was bound.
    "names-bound-ip": ("bind_names_its_address", "tests", [
        (SOCK, "put_in(sa, len, o->local_ip, o->local_port);", "put_in(sa, len, any_ip, o->local_port);"),
    ]),
    # An implicit bind before a send taking a loopback address of its own.
    "implicit-bind-any": ("bind_names_its_address", "tests", [
        (SOCK, "\tif (!(st(o) & ST_BOUND) && (err = sk_bind_ephemeral(o, any_ip))) goto out;\n\tint connected",
              "\tif (!(st(o) & ST_BOUND) && (err = sk_bind_ephemeral(o, ip))) goto out;\n\tint connected"),
    ]),
    # sendmsg passing control data, IP_PKTINFO among it, on to a send.
    "sendmsg-control": ("sendmsg_control_refused", "tests", [
        (SOCK, "\tif (m->msg_controllen) return -EOPNOTSUPP;\n", ""),
    ]),
    # A bind to port 0 trying another port after a refusal no port escapes.
    "bind-route-stops": ("bind_route_refused", "tests", [
        (SOCK, "\t\tif (r != -EADDRINUSE) return r;", "\t\tif (!r) return r;"),
    ]),
}
