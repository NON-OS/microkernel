#!/usr/bin/env python3
"""Each fix a test covers, as the exact text it changed: taking it back out
gives the code before the fix, which that test must fail on (run.sh).

    reverts.py NAME SRC DST    copy SRC (the overlay) to DST without fix NAME
    reverts.py --list          the fixes, one "NAME TEST BINARY" per line
    reverts.py --pending       changes not yet merged elsewhere, the same way
    reverts.py --tsan          fixes ThreadSanitizer proves, the same way

A revert whose text is no longer in the source stops with an error, so a
change to the fixed code cannot quietly turn its proof into a no-op."""
import shutil
import sys
from pathlib import Path

FD = "src/nonos/fd.c"
FDH = "src/nonos/fd.h"
PIPE = "src/nonos/pipe.c"
TIMER = "src/nonos/timer.c"
SIG = "src/nonos/sig.c"
SIGC = "src/nonos/sig_calls.h"
SYS = "src/nonos/sys.c"
ASYNC = "src/nonos/cancel_async.c"
UNIX = "src/nonos/unix.c"
POLL = "src/nonos/poll.c"
LOCKS = "src/nonos/locks.c"
SPAWN = "src/nonos/spawn.c"
SOCK = "src/nonos/sock.c"
STATX = "src/nonos/statx.c"
EPOLL = "src/nonos/epoll.c"
EPCALLS = "src/nonos/epoll_calls.c"
EPWAIT = "src/nonos/epoll_wait.c"
HINTS = "src/nonos/hints.c"
MEMLOCK = "src/nonos/memlock.c"
SYSINFO = "src/nonos/sysinfo.c"
CRT = "crt/crt1.c"
CRT_ARGS = "crt/start_args.h"
CRT_HWCAP = "crt/start_hwcap.h"

# name: (test, binary, [(file, fixed text, text before the fix)])
REVERTS = {
    "l1": ("l1_status_positive", "tests", [
        (FD, "\tif (status > 0 || status < -4095 || status == -117 /* EUCLEAN */) {\n"
             "\t\trc = -EIO;\n"
             "\t} else if (status) {\n"
             "\t\trc = status;\n"
             "\t} else {",
             "\tif (status) {\n"
             "\t\trc = status == -117 /* EUCLEAN */ ? -EIO : status;\n"
             "\t} else {"),
    ]),
    "l2": ("l2_write_count", "tests", [
        (FD, "\t\tif (r < 4 || wrote > n) { free(body); return done ? (long)done : -EIO; }\n", ""),
    ]),
    "l3": ("l3_pwrite_race", "tests", [
        (FD, "UNLOCK(o->pos_lock)", "(void)0"),
        (FD, "LOCK(o->pos_lock)", "(void)0"),
    ]),
    "l4-names": ("l4_listing", "tests", [
        (FD, "\t\tif (!nl || (nl == 1 && name[0] == '.') || (nl == 2 && name[0] == '.' && name[1] == '.')\n"
             "\t\t    || memchr(name, '/', nl) || memchr(name, 0, nl)) {",
             "\t\tif (0) {"),
    ]),
    "list-children": ("l4_listing", "tests", [
        (FD, "\tsize_t m = children(dir, scratch, n);", "\tsize_t m = n;"),
    ]),
    "connect-enotconn": ("connect_status6", "tests", [
        (SOCK, "case OP_CONNECT_HOST: case OP_CONNECT_HOST_NB: return -ENOTCONN;",
               "case OP_CONNECT_HOST: case OP_CONNECT_HOST_NB: return -ECONNREFUSED;"),
    ]),
    "connect-by-name": ("connect_by_name", "tests", [
        (SOCK, "size_t nl = o->sock_type == SOCK_STREAM ? __nonos_name_of(ip, (char *)hb + 8) : 0;",
               "size_t nl = 0;"),
    ]),
    "sock-get-err": ("getsockname_bound", "tests", [
        (SOCK, "\t*err = 0;   /* the callers' success paths return it as it stands */\n", ""),
    ]),
    "rcvtimeo": ("rcvtimeo", "tests", [
        (SOCK, "\treturn o->rcv_timeout_ms && __nonos_now_mono_ms() - start >= o->rcv_timeout_ms;",
               "\t(void)o; (void)start;\n\treturn 0;"),
    ]),
    "recv-empty-not-eof": ("stream_empty_then_data", "tests", [
        (SOCK, "\t\t\tif (r < 0 && !is_status(r, S_NO_TRANSPORT) && !is_status(r, S_RX_EMPTY))",
               "\t\t\tif (r == 0 && o->sock_type == SOCK_STREAM) return 0;\n"
               "\t\t\tif (r < 0 && !is_status(r, S_NO_TRANSPORT) && !is_status(r, S_RX_EMPTY))"),
    ]),
    "recv-poll-fin": ("stream_fin", "tests", [
        (SOCK, "\t\t\t\tif (sk_call(OP_POLL, &o->handle, 4, &bits, 1) == 1 && (bits & POLL_FINISHED))\n"
               "\t\t\t\t\treturn 0;\n",
               "\t\t\t\t(void)bits;\n"),
    ]),
    "recv-no-poll-reset": ("stream_slow_then_data", "tests", [
        (SOCK, "\t\t\t\tif (sk_call(OP_POLL, &o->handle, 4, &bits, 1) == 1 && (bits & POLL_FINISHED))\n"
               "\t\t\t\t\treturn 0;\n",
               "\t\t\t\tif (sk_call(OP_POLL, &o->handle, 4, &bits, 1) < 0) return -ECONNRESET;\n"),
    ]),
    "stat-size-overflow": ("stat_size_edges", "tests", [
        (FD, "\tif (!isdir && v->size > INT64_MAX) return -EOVERFLOW;\n", ""),
        (FD, "\tk->st_blocks = k->st_size / 512 + (k->st_size % 512 != 0);",
             "\tk->st_blocks = (k->st_size + 511) / 512;"),
    ]),
    "seek-overflow": ("seek_position_edge", "tests", [
        (FD, "\tif (pos > LONG_MAX) return -EOVERFLOW;\n", ""),
    ]),
    "implicit-dir": ("implicit_directory", "tests", [
        (FD, "\tif (n == -ENOENT) return implicit_dir(path, st);\n", ""),
    ]),
    "termios-get": ("termios_terminal", "tests", [
        (FD, "\t\tr = is_tty(o, fd) ? tty_get((void *)arg) : -ENOTTY;",
             "\t\tr = is_tty(o, fd) ? -ENOSYS : -ENOTTY;"),
    ]),
    "termios-switch": ("termios_terminal", "tests", [
        (FD, "\tif (n && (!stream_is_tty(1) || console_write(seq, n) != (long)n)) {",
             "\tif (n && !stream_is_tty(1)) {"),
    ]),
    "termios-stdout-elsewhere": ("termios_elsewhere", "tests", [
        (FD, "\tif (n && (!stream_is_tty(1) || console_write(seq, n) != (long)n)) {",
             "\tif (n && console_write(seq, n) != (long)n) {"),
    ]),
    "termios-dup": ("termios_dup", "tests", [
        (FD, "\tif (o->kind == K_STDIN) return stream_is_tty(0);",
             "\tif (o->kind == K_STDIN) return fd == 0 && stream_is_tty(0);"),
    ]),
    "termios-input-map": ("termios_input", "tests", [
        (FD, "\t\t\tr = tty_map_input(buf, r);  /* may leave nothing: IGNCR */\n", ""),
    ]),
    "termios-lone-cr": ("termios_lone_cr", "tests", [
        (FD, "\t\t\tr = tty_map_input(buf, r);  /* may leave nothing: IGNCR */\n",
             "\t\t\treturn tty_map_input(buf, r);\n"),
    ]),
    "termios-flush": ("termios_input", "tests", [
        (FD, "\tif (req == TCSETSF) tty_discard_input();\n", ""),
    ]),
    # Before: a description kept the pid of the opener and sent it on every
    # request, which the service refuses from any other thread as one thread
    # posing as another, whoever owns the handle.
    "caller-pid": ("cross_thread", "tests", [
        (FDH, "\tint flags;               /* O_ACCMODE | O_APPEND | O_NONBLOCK */\n",
              "\tint flags;               /* O_ACCMODE | O_APPEND | O_NONBLOCK */\n\tuint32_t owner;\n"),
        (FD, "\to->kind = kind;\n\treturn o;",
             "\to->kind = kind;\n\to->owner = (uint32_t)__nonos_trap(MK_GETPID, 0, 0, 0, 0, 0, 0);\n\treturn o;"),
        (FD, "vfs_call(current_pid(), OP_CLOSE,", "vfs_call(o->owner, OP_CLOSE,"),
        (FD, "vfs_call(current_pid(), OP_OPEN,", "vfs_call(o->owner, OP_OPEN,"),
        (FD, "vfs_call(current_pid(), OP_READ,", "vfs_call(o->owner, OP_READ,"),
        (FD, "vfs_call(current_pid(), OP_WRITE,", "vfs_call(o->owner, OP_WRITE,"),
        (FD, "vfs_call(current_pid(), OP_SEEK,", "vfs_call(o->owner, OP_SEEK,"),
    ]),
    "pipe-eof": ("pipe_basic", "tests", [
        (PIPE, "\t\tif (!p->writers) return 0;\n", ""),
    ]),
    "pipe-epipe": ("pipe_basic", "tests", [
        (PIPE, "\t\tif (!p->readers) {", "\t\tif (0) {"),
    ]),
    "pipe-atomic": ("pipe_nonblock", "tests", [
        (PIPE, "\t\tsize_t need = n - done <= PIPE_BUF ? n - done : 1;", "\t\tsize_t need = 1;"),
    ]),
    "pipe-wake": ("pipe_threads", "tests", [
        (PIPE, "\t\tdone += k;\n\t\tpthread_cond_broadcast(&p->moved);\n", "\t\tdone += k;\n"),
    ]),
    "unix-shut-eof": ("socketpair_stream", "tests", [
        (UNIX, "\tif (!__atomic_exchange_n(&o->shut_wr, 1, __ATOMIC_ACQ_REL)) __nonos_pipe_drop(o->tx, 0);",
               "\t__atomic_store_n(&o->shut_wr, 1, __ATOMIC_RELEASE);"),
    ]),
    "unix-dgram-whole": ("socketpair_dgram", "tests", [
        (UNIX, "\treturn o->sock_type == SOCK_DGRAM ? __nonos_pipe_put_msg(p, nonblock, buf, len)",
               "\treturn 0 ? __nonos_pipe_put_msg(p, nonblock, buf, len)"),
        (UNIX, "\tif (o->sock_type == SOCK_DGRAM) return __nonos_pipe_get_msg(p, nonblock, buf, len, whole);\n", ""),
    ]),
    "poll-wake": ("poll_pipe", "tests", [
        (POLL, "\tready_seq++;\n\tpthread_cond_broadcast(&ready_c);\n", ""),
    ]),
    "poll-doorbell-wait": ("poll_doorbell", "tests", [
        (POLL, "\t\tif (remote & R_CALLED) {\n\t\t\tr = watched_wait(", "\t\tif (0) {\n\t\t\tr = watched_wait("),
    ]),
    "poll-doorbell-unwatch": ("poll_doorbell", "tests", [
        (POLL, "\t\t__nonos_sock_unwatch(w[i].o);\n", ""),
    ]),
    "poll-arm-before-sleep": ("poll_doorbell_lost", "tests", [
        (POLL, "\tint called = 1;              /* the WATCHes were calls */", "\tint called = 0;"),
    ]),
    "poll-wake-send": ("poll_doorbell_local", "tests", [
        (POLL, "\t\tlong r = __nonos_trap(MK_IPC_SEND_PID, to[i], (long)wake_msg, sizeof wake_msg, 0, 0, 0);",
               "\t\tlong r = -EBUSY;"),
    ]),
    "poll-wake-refused-slice": ("poll_doorbell_local", "tests", [
        (POLL, "__atomic_load_n(&wake_sends, __ATOMIC_RELAXED) != 1", "__atomic_load_n(&wake_sends, __ATOMIC_RELAXED) < 0"),
    ]),
    "poll-watch-claim": ("poll_doorbell_shared", "tests", [
        (POLL, "&& __atomic_compare_exchange_n(&o->watcher, &none, me, 0, __ATOMIC_ACQ_REL, __ATOMIC_RELAXED)) {",
               "&& (none = me, o->watcher = none, 1)) {"),
    ]),
    "watch-absent-once": ("poll_watch_absent", "tests", [
        (SOCK, "\tif (is_status(r, S_BAD_OP)) __atomic_store_n(&watch_absent, 1, __ATOMIC_RELAXED);\n", ""),
    ]),
    "unlink-open-hide": ("unlink_open", "tests", [
        (FD, "\tint held = open_here(path);", "\tint held = 0;"),
    ]),
    "unlink-last-close": ("unlink_open", "tests", [
        (FD, "\t\tif (last) vfs_path_op(OP_UNLINK, gone);\n", ""),
    ]),
    "unlink-list-hidden": ("unlink_open", "tests", [
        (FD, "\t\t\tsweep_hidden(o->path, name, nl);\n\t\t\to->list_pos += 1 + l;\n\t\t\tcontinue;\n",
             "\t\t\tsweep_hidden(o->path, name, nl);\n"),
    ]),
    "unlinked-sweep": ("unlinked_swept", "tests", [
        (FD, "\tif (join_path(full, dir, name, nl)) return;\n\tvfs_path_op(OP_UNLINK, full);",
             "\tif (join_path(full, dir, name, nl)) return;"),
    ]),
    "rename-replace": ("rename_replace", "tests", [
        (FD, "\t    && !(rc = bdir ? remove_dir(b) : take_name(b)))", "\t    && 0)"),
    ]),
    "rmdir-unlinked": ("rmdir_unlinked_open", "tests", [
        (FD, "\tif (rc != -ENOTEMPTY) return rc;\n\tconst char *slash", "\tif (rc != -ENOTEMPTY || 1) return rc;\n\tconst char *slash"),
    ]),
    "rmdir-moved-follow": ("rmdir_unlinked_open", "tests", [
        (FD, "\t\t\tif (x->kind == K_FILE && x->unlinked && !strcmp(x->path, from)) strcpy(x->path, to);", "\t\t\t;"),
    ]),
    "rmdir-dead-leftover": ("rmdir_unlinked_open", "tests", [
        (FD, "\t\tif ((unsigned long)hidden_pid(name, nl) != __nonos_pid) {\n\t\t\tvfs_path_op(OP_UNLINK, from);",
             "\t\tif ((unsigned long)hidden_pid(name, nl) != __nonos_pid) {"),
    ]),
    "dir-seek": ("dir_rewind", "tests", [
        (FD, "\t\t\trc = dir_seek(o, b, c);", "\t\t\trc = -EISDIR;"),
    ]),
    "dir-rewind-afresh": ("dir_rewind", "tests", [
        (FD, "\tif (off == 0) {\n\t\tchar path[NONOS_PATH_MAX + 1];", "\tif (0) {\n\t\tchar path[NONOS_PATH_MAX + 1];"),
    ]),
    "dir-seek-checked": ("dir_rewind", "tests", [
        (FD, "\t\tif (p >= o->list_len) return -EINVAL;", "\t\tif (p >= o->list_len) { o->list_pos = off; return off; }"),
    ]),
    "pipe-size": ("pipe_size", "tests", [
        (FD, "\tcase F_GETPIPE_SZ: case F_SETPIPE_SZ:\n", ""),
    ]),
    "pipe-size-room": ("pipe_size", "tests", [
        (PIPE, "\t\tsize_t room = p->cap > p->len ? p->cap - p->len : 0;", "\t\tsize_t room = PIPE_CAP - p->len;"),
    ]),
    "pipe-size-busy": ("pipe_size", "tests", [
        (PIPE, "\t\tif (size < p->len) {", "\t\tif (0) {"),
    ]),
    "timer-poll-due": ("timer_fd", "tests", [
        (POLL, "\t\tdue_min(&nap, due);\n\t\tpthread_mutex_lock(&ready_m);", "\t\tpthread_mutex_lock(&ready_m);"),
    ]),
    "timer-periods": ("timer_fd", "tests", [
        (TIMER, "\t\tuint64_t n = 1 + (uint64_t)(now - o->t_next) / (uint64_t)o->t_interval;",
                "\t\tuint64_t n = 1;"),
    ]),
    "timer-abstime": ("timer_fd", "tests", [
        (TIMER, "flags & TFD_TIMER_ABSTIME ? value : clock_ns(o->t_clock) + value;", "clock_ns(o->t_clock) + value;"),
    ]),
    "timer-read-waits": ("timer_fd", "tests", [
        (TIMER, "\t\t__nonos_cond_wait(&timer_c, &timer_m, &until);", "\t\t(void)until; break;"),
    ]),
    "spawn-routes": ("spawn_routes", "tests", [
        (SPAWN, ".args_len = blen, .reserved = routes,", ".args_len = blen,"),
    ]),
    "spawn-stdin-shared": ("spawn_routes", "tests", [
        (SPAWN, "\t\t\telse if (!(routes & IN_PARENT))\n", "\t\t\telse\n"),
    ]),
    "spawn-routes-no-copy": ("spawn_routes", "tests", [
        (SPAWN, "kid_add(pid, routes ? DRAIN_NONE : drain);", "kid_add(pid, drain);"),
    ]),
    "rename-one-step": ("rename_one_step", "tests", [
        (FD, "\t\t\tif (held && (rc = take_name(b))) goto out;", "\t\t\tif ((rc = take_name(b))) goto out;"),
    ]),
    "rename-keeps-open": ("rename_one_step", "tests", [
        (FD, "\t\t\tif (held && (rc = take_name(b))) goto out;", "\t\t\t(void)held;"),
    ]),
    "rename-follows": ("rename_replace", "tests", [
        (FD, "\t\tif (!strcmp(x->path, a)) {\n\t\t\tstrcpy(x->path, b);", "\t\tif (!strcmp(x->path, a)) {"),
    ]),
    "rename-check-source": ("rename_replace", "tests", [
        (FD, "\tif ((rc = vfs_stat(a, &va))) goto out;", "\tmemset(&va, 0, sizeof va);\n\tvfs_stat(a, &va);"),
    ]),
    "stat-write-bit": ("chmod_write_bit", "tests", [
        (FD, "(S_IFREG | v->mode)", "(S_IFREG | 0644)"),
    ]),
    "stat-exec-metadata": ("chmod_exec_metadata", "tests", [
        (FD, "(S_IFREG | v->mode)", "(S_IFREG | (v->mode & ~0111))"),
    ]),
    "chmod-exec-metadata": ("chmod_exec_metadata", "tests", [
        (FD, "mode_t access = m & ~0111;", "mode_t access = m;"),
    ]),
    "access-write-bit": ("chmod_write_bit", "tests", [
        (FD, "\tif ((mode & W_OK) && !S_ISDIR(k.st_mode) && !(k.st_mode & S_IWUSR)) return -EACCES;\n", ""),
    ]),
    "open-write-bit": ("chmod_write_bit", "tests", [
        (FD, "\t\tif (exists && !is_dir && acc != O_RDONLY && !(v.flags & VFS_WRITABLE)) return -EACCES;\n", ""),
    ]),
    "chmod-store": ("chmod_write_bit", "tests", [
        (FD, "\t\t\trc = vfs_call(current_pid(), OP_CHMOD, body, bl + 2, 0, 0);", "\t\t\trc = 0;"),
    ]),
    "lock-process-owner": ("lock_record", "tests", [
        (LOCKS, "\tconst void *owner = ofd ? (const void *)o : PROCESS_OWNER;", "\tconst void *owner = o;"),
    ]),
    "lock-close-drops": ("lock_record", "tests", [
        (FD, "\tif (!o) return -EBADF;\n\t__nonos_locks_fd_closed(o);\n", "\tif (!o) return -EBADF;\n"),
    ]),
    "lock-ofd-released": ("lock_flock", "tests", [
        (FD, "\t\t__nonos_locks_released(o);\n", ""),
    ]),
    "lock-wait": ("lock_wait", "tests", [
        (LOCKS, "\t\tif (!wait) { rc = -EAGAIN; goto out; }", "\t\trc = -EAGAIN; goto out;"),
    ]),
    "lock-rename": ("lock_flock", "tests", [
        (FD, "\t__nonos_locks_rename(a, b);\n", ""),
    ]),
    "dev-tty": ("dev_tty", "tests", [
        (FD, "\tif (!strcmp(path, TTY_DEVICE)) {", "\tif (0) {"),
    ]),
    "read-whole": ("read_whole", "tests", [
        (FD, "\t\tif ((size_t)r < want) break;\n\t}", "\t\tbreak;\n\t}"),
    ]),
    "udp-source-header": ("udp_datagrams", "tests", [
        (SOCK, "#define UDP_SOURCE 6", "#define UDP_SOURCE 0"),
    ]),
    "udp-peer-filter": ("udp_datagrams", "tests", [
        (SOCK, "\t\t\tif (!theirs) continue;\n", "\t\t\t(void)theirs;\n"),
    ]),
    "udp-trunc": ("udp_datagrams", "tests", [
        (SOCK, "\t\treturn r >= 0 && (flags & MSG_TRUNC) ? (long)*full : r;", "\t\treturn r;"),
    ]),
    "udp-sendto-restore": ("udp_datagrams", "tests", [
        (SOCK, "\tif (!same && connected) {", "\tif (0) {"),
    ]),
    "udp-sendmsg-whole": ("udp_datagrams", "tests", [
        (SOCK, "\tif (m->msg_controllen) return -EOPNOTSUPP;\n\tif (is_dgram(fd)) {", "\tif (m->msg_controllen) return -EOPNOTSUPP;\n\tif (0) {"),
    ]),
    "udp-recvmsg-whole": ("udp_datagrams", "tests", [
        (SOCK, "\tm->msg_flags = 0;\n\tif (is_dgram(fd)) {", "\tm->msg_flags = 0;\n\tif (0) {"),
    ]),
    "connect-loopback-nb": ("connect_loopback_nb", "tests", [
        (SOCK, "(ofd_flags(o) & O_NONBLOCK) && ip[0] != 127;", "(ofd_flags(o) & O_NONBLOCK);"),
    ]),
    "poll-nval": ("poll_kinds", "tests", [
        (POLL, "\tif (!o) return POLLNVAL;", "\tif (!o) return 0;"),
    ]),
    "console-peek-kept": ("poll_console", "tests", [
        (FD, "\t\tlong r = peek_take(buf, len);\n\t\tif (r == 0) return 0;           /* closed, as a readiness check found */\n\t\tif (r < 0) r = ",
             "\t\tlong r = "),
    ]),
    "accept-stash": ("poll_net", "tests", [
        (SOCK, "\t\tif (had) { child = o->stash_child; o->stash_has_child = 0; }", "\t\t(void)had;"),
        (SOCK, "\t\tif (had) break;\n", ""),
    ]),
    "recv-stash": ("poll_net", "tests", [
        (SOCK, "\tif (got >= 0) return got;\n", ""),
    ]),
    "sockopt-recorded": ("sockopt_recorded", "tests", [
        (SOCK, "\tint at = recorded(level, opt);\n\tif (at < 0) { err = -ENOPROTOOPT; goto out; }",
               "\tint at = -1;\n\tif (at < 0) { err = -ENOPROTOOPT; goto out; }"),
    ]),
    "spawn-cap-check": ("spawn_refused", "tests", [
        (SPAWN, "\tif (__nonos_trap(MK_CAP_CHECK, __nonos_pid, CAP_PROCESS_SPAWN, 0, 0, 0, 0) != 1) return EPERM;\n", ""),
    ]),
    "spawn-stdin-pipe": ("spawn_pipes", "tests", [
        (SPAWN, "\t\t\tif (in && in->kind == K_PIPE_R) __nonos_pipe_to_child(in->pipe, pid);\n\t\t\telse ",
                "\t\t\t"),
    ]),
    "spawn-stdout-pipe": ("spawn_pipes", "tests", [
        (SPAWN, "\t\t\tif (out && out->kind == K_PIPE_W) __nonos_pipe_from_child(out->pipe, pid);\n", ""),
    ]),
    "spawn-blob-end": ("spawn_pipes", "tests", [
        (SPAWN, "\t*len = at - 1;", "\t*len = at;"),
    ]),
    "spawn-file-stream": ("spawn_refused", "tests", [
        (SPAWN, "\tif (in && in->kind != K_STDIN && in->kind != K_TTY && !__nonos_is_dev_null(in) && in->kind != K_PIPE_R) rc = ENOTSUP;\n", ""),
    ]),
    "spawn-copy-out": ("spawn_inherit", "tests", [
        (SPAWN, "{ drain = DRAIN_COPY; routes |= OUT_PARENT; }", "{ drain = DRAIN_NONE; routes |= OUT_PARENT; }"),
    ]),
    "sendfile-offset": ("sendfile_copy", "tests", [
        (FD, "\t\tif (in_off) *in_off += w;\n\t\telse if (w < n) do_lseek_back(in, n - w);",
             "\t\tif (in_off) (void)0;\n\t\telse if (w < n) do_lseek_back(in, n - w);"),
    ]),
    "sendfile-source": ("sendfile_copy", "tests", [
        (FD, "\tint r = is_kind(in, K_FILE);\n\tif (r < 0) return r;\n\tif (!r) return -EINVAL;",
             "\tint r = 1;"),
    ]),
    "list-narrowing": ("big_listing", "tests", [
        (FD, "\tif (!full || pl >= NONOS_PATH_MAX) return 0;", "\treturn 0;"),
    ]),
    "enotdir": ("enotdir_prefix", "tests", [
        (FD, "\t\tif (file) return -ENOTDIR;\n", ""),
    ]),
    "sig-unblock-delivers": ("sig_pending", "tests", [
        (SIGC, "\t\tmask &= ~UNBLOCKABLE;\n\t\tdeliver_pending();", "\t\tmask &= ~UNBLOCKABLE;"),
    ]),
    "sig-handler-mask": ("sig_handler_mask", "tests", [
        (SIG, "\tif (!(a.flags & SA_NODEFER)) mask |= BIT(sig);\n", ""),
    ]),
    "sig-alt-stack": ("sig_alt_stack", "tests", [
        (SIG, "if ((a.flags & SA_ONSTACK) && !(alt.ss_flags & SS_DISABLE) && !on_alt())", "if (0)"),
    ]),
    "sig-default-ignore": ("sig_defaults", "tests", [
        (SIG, "\tcase SIGCHLD: case SIGCONT: case SIGURG: case SIGWINCH:\n", "\tcase SIGCONT: case SIGURG:\n"),
    ]),
    "statfs-free-past-budget": ("statfs_lies", "tests", [
        (FD, "\tif (free_bytes > budget) return -EIO;\n", ""),
    ]),
    "loop-rx-empty": ("loop_rx_empty", "tests", [
        (SOCK, " && !is_status(r, S_RX_EMPTY))\n\t\t\t\treturn sk_result(OP_RECV, r);",
              ")\n\t\t\t\treturn sk_result(OP_RECV, r);"),
    ]),
    "loop-refused": ("loop_refused", "tests", [
        (SOCK, "\tcase S_CONN_REFUSED: return -ECONNREFUSED;", ""),
    ]),
    "utime-zero-access": ("utime_times", "tests", [
        (FD, "\tk->st_atime_sec = v->atime_ms / 1000;\n\tk->st_atime_nsec = (v->atime_ms % 1000) * 1000000;",
             "\tuint64_t a = v->atime_ms ? v->atime_ms : v->mtime_ms;\n"
             "\tk->st_atime_sec = a / 1000;\n\tk->st_atime_nsec = (a % 1000) * 1000000;"),
    ]),
    "utime-old-store": ("utime_times", "tests", [
        (FD, "\tif (n >= 28) memcpy(&st->atime_ms, out + 20, 8); else st->atime_ms = st->mtime_ms;",
             "\tst->atime_ms = 0;\n\tif (n >= 28) memcpy(&st->atime_ms, out + 20, 8);"),
    ]),
    "statfs-missing-path": ("statfs_store", "tests", [
        (FD, "\t\tif ((rc = stat_path(path, &k))) return rc;\n", ""),
    ]),
    "cancel-masked": ("cancel_ends_wait", "sys_tests", [
        (SYS, "self()->canceldisable != PTHREAD_CANCEL_DISABLE;", "self()->canceldisable == 0;"),
    ]),
    "cancel-wake": ("cancel_ends_wait", "sys_tests", [
        (SYS, "\tif (sig == SIGCANCEL) cancel_wake((uint32_t)tid);\n", ""),
    ]),
    "cancel-disabled": ("cancel_disabled_sleeps", "sys_tests", [
        (SYS, "__pthread_self()->canceldisable != PTHREAD_CANCEL_DISABLE;", "1;"),
    ]),
    "cancel-timed-slice": ("cancel_timed_slice", "sys_tests", [
        (SYS, "\t\tif (cancellable && (!left || left > CANCEL_SLICE_MS)) left = CANCEL_SLICE_MS;\n", ""),
    ]),
    "async-from-tkill": ("cancel_marks_thread", "sys_tests", [
        (SYS, "\t\t(void)__nonos_cancel_async((uint32_t)tid);\n", "\t\t(void)0;\n"),
    ]),
    "async-mark": ("async_set_once_and_marks", "async_tests", [
        (ASYNC, "long r = __nonos_trap(MK_THREAD_REDIRECT, REDIRECT_MARK, tid, 0, 0, 0, 0);", "long r = 0;"),
    ]),
    "async-refused-deferred": ("async_refused_stays_deferred", "async_tests", [
        (ASYNC, "r == 0 ? 1 : -1", "1"),
    ]),
    "async-cancel": ("async_redirected_cancels", "async_tests", [
        (ASYNC, "\t\tpthread_exit(PTHREAD_CANCELED);\n", "\t\t(void)0;\n"),
    ]),
    "async-only-async": ("async_redirected_resumes_others", "async_tests", [
        (ASYNC, "\n\t    && __pthread_self()->cancelasync)", ")"),
    ]),
    "dev-null": ("dev_null", "tests", [
        (FD, "\tif (dev) {\n\t\t/* The store has no devices", "\tif (0) {\n\t\t/* The store has no devices"),
    ]),
    "dev-zero": ("dev_memory", "tests", [
        (FD, "\tcase DEV_ZERO: case DEV_FULL:\n\t\tmemset(buf, 0, len);\n\t\treturn len;\n", ""),
    ]),
    "dev-full": ("dev_memory", "tests", [
        (FD, "o->handle == DEV_FULL ? -ENOSPC : (long)len;", "(long)len;"),
    ]),
    "dev-spawn-null-only": ("dev_memory", "tests", [
        (SPAWN, "!__nonos_is_dev_null(in) && in->kind != K_PIPE_R", "in->kind != K_NULL && in->kind != K_PIPE_R"),
    ]),
    "write-largest": ("write_past_largest", "tests", [
        (FD, "\t\tif (r == -ENOSPC) {", "\t\tif (0) {"),
    ]),
    "c1": ("c1_args_grew", "crt_tests", [
        (CRT_ARGS, "\tif (n < 0 || n > cap - 1) n = 0;", "\tif (n < 0) n = 0;"),
    ]),
    "c2": ("c2_full_argv", "crt_tests", [
        (CRT_ARGS, "\tif (need > ARGS_INLINE - 1) {", "\tif (need > ARGS_INLINE) {"),
        (CRT_ARGS, "(long)buf, cap - 1,", "(long)buf, cap,"),
        (CRT_ARGS, "\tif (n < 0 || n > cap - 1) n = 0;", "\tif (n < 0) n = 0;"),
        (CRT_ARGS, "\tbuf[n] = 0;\n", ""),
    ]),
    "c3": ("c3_many_args", "crt_tests", [
        (CRT, "#define MAX_SLOTS 2049", "#define MAX_SLOTS 1024"),
    ]),
    "c4": ("c4_program_headers", "crt_tests", [
        (CRT, "\tif (&__ehdr_start) {", "\tif (0) {"),
    ]),
    "c5": ("c5_hwcap", "crt_tests", [
        (CRT, "\t*p++ = AT_HWCAP;  *p++ = (long)hwcap;\n", ""),
    ]),
    "c5-digits": ("c5_hwcap", "crt_tests", [
        (CRT_HWCAP, "\t\tif (d < 0) return;\n", ""),
    ]),
    "statx-dispatch": ("statx_file", "tests", [
        (FD, "\tcase SYS_statx:\n\t\treturn __nonos_statx(a, (const char *)b, c, d, (struct statx *)e);\n", ""),
    ]),
    "statx-unknown-flag": ("statx_refusals", "tests", [
        (STATX, "\tif (flags & ~KNOWN_FLAGS) return -EINVAL;\n", ""),
    ]),
    "statx-both-sync": ("statx_refusals", "tests", [
        (STATX, "\tif ((flags & SYNC_KINDS) == SYNC_KINDS) return -EINVAL;\n", ""),
    ]),
    "statx-reserved-mask": ("statx_refusals", "tests", [
        (STATX, "\tif (mask & STATX__RESERVED) return -EINVAL;\n", ""),
    ]),
    "statx-null-buffer": ("statx_refusals", "tests", [
        (STATX, "\tif (!out) return -EFAULT;\n", ""),
    ]),
    "statx-null-path": ("statx_refusals", "tests", [
        (STATX, "\t\tif (!(flags & AT_EMPTY_PATH)) return -EFAULT;\n", ""),
    ]),
    "statx-times-mask": ("statx_dir_dev", "tests", [
        (STATX, "(S_ISREG(k->st_mode) ? FILE_TIMES : 0)", "FILE_TIMES"),
    ]),
    "statx-rdev": ("statx_dir_dev", "tests", [
        (STATX, "\tx->stx_rdev_major = major(k->st_rdev);\n", ""),
    ]),
    "epoll-dispatch": ("zig_calls_routed", "sys_tests", [
        (SYS, "\tr = __nonos_epoll_syscall(n, a, b, c, d, e, f, &handled);\n\tif (handled) return r;\n", ""),
    ]),
    "hint-dispatch": ("zig_calls_routed", "sys_tests", [
        (SYS, "\tr = __nonos_hint_syscall(n, a, b, c, d, e, f, &handled);\n\tif (handled) return r;\n", ""),
    ]),
    "mem-dispatch": ("zig_calls_routed", "sys_tests", [
        (SYS, "\tr = __nonos_mem_syscall(n, a, b, c, d, e, f, &handled);\n\tif (handled) return r;\n", ""),
    ]),
    "sysinfo-dispatch": ("zig_calls_routed", "sys_tests", [
        (SYS, "\tcase SYS_sysinfo:     return __nonos_sysinfo((void *)a);\n", ""),
    ]),
    "futex2-dispatch": ("zig_calls_routed", "sys_tests", [
        (SYS, "\tcase SYS_futex_wake:  return futex2_wake((void *)a, b, c, d);\n", ""),
    ]),
    "futex2-flags": ("zig_calls_routed", "sys_tests", [
        (SYS, "\tif (flags & ~(FUTEX2_SIZE_MASK | FUTEX2_NUMA | FUTEX2_PRIVATE)) return -EINVAL;\n", ""),
    ]),
    "futex2-size": ("zig_calls_routed", "sys_tests", [
        (SYS, "\tif ((flags & FUTEX2_SIZE_MASK) != FUTEX2_SIZE_U32 || (flags & FUTEX2_NUMA)) return -EINVAL;\n", ""),
    ]),
    "futex2-mask": ("zig_calls_routed", "sys_tests", [
        (SYS, "\tif (mask >> 32 || !mask || ((uintptr_t)uaddr & 3)) return -EINVAL;\n", ""),
    ]),
    "futex2-wait-dispatch": ("futex2_wait_checks", "sys_tests", [
        (SYS, "\tcase SYS_futex_wait:  return futex2_wait((void *)a, b, c, d, (void *)e, f);\n", ""),
    ]),
    "futex2-wait-fit": ("futex2_wait_checks", "sys_tests", [
        (SYS, "\tif (val >> 32 || mask >> 32) return -EINVAL;\n", ""),
    ]),
    "futex2-wait-clock": ("futex2_wait_checks", "sys_tests", [
        (SYS, "\tif (at && clockid != CLOCK_REALTIME && clockid != CLOCK_MONOTONIC) return -EINVAL;\n", ""),
    ]),
    "futex2-wait-time": ("futex2_wait_checks", "sys_tests", [
        (SYS, "\tif (at && (at->tv_sec < 0 || at->tv_nsec < 0 || at->tv_nsec >= 1000000000)) return -EINVAL;\n", ""),
    ]),
    "futex2-wait-mask": ("futex2_wait_checks", "sys_tests", [
        (SYS, "\tif (!mask || ((uintptr_t)uaddr & 3)) return -EINVAL;\n\tint op", "\tint op"),
    ]),
    "futex2-wait-realtime": ("futex2_wait_checks", "sys_tests", [
        (SYS, "(at && clockid == CLOCK_REALTIME ? FUTEX_CLOCK_REALTIME : 0)", "0"),
    ]),
    "futex2-wait-value": ("futex2_wait_woken", "sys_tests", [
        (SYS, "return do_futex(uaddr, op, (int)val, at, 0, -1);", "return do_futex(uaddr, op, (int)val + 1, at, 0, -1);"),
    ]),
    "futex2-requeue-dispatch": ("futex2_requeue_checks", "sys_tests", [
        (SYS, "\tcase SYS_futex_requeue: return futex2_requeue((void *)a, b, c, d);\n", ""),
    ]),
    "futex2-requeue-flags": ("futex2_requeue_checks", "sys_tests", [
        (SYS, "\tif (flags || !v) return -EINVAL;\n", "\tif (!v) return -EINVAL;\n"),
    ]),
    "futex2-requeue-entry": ("futex2_requeue_checks", "sys_tests", [
        (SYS, "\t\tif ((v[i].flags & FUTEX2_SIZE_MASK) != FUTEX2_SIZE_U32 || (v[i].flags & FUTEX2_NUMA)) return -EINVAL;\n", ""),
    ]),
    "futex2-requeue-reserved": ("futex2_requeue_checks", "sys_tests", [
        (SYS, " || v[i].reserved) return -EINVAL;", ") return -EINVAL;"),
    ]),
    "futex2-requeue-fit": ("futex2_requeue_checks", "sys_tests", [
        (SYS, "\t\tif (v[i].val >> 32 || (v[i].uaddr & 3)) return -EINVAL;\n", ""),
    ]),
    "futex2-requeue-counts": ("futex2_requeue_checks", "sys_tests", [
        (SYS, "\tif (nr_wake < 0 || nr_requeue < 0) return -EINVAL;\n", ""),
    ]),
    "futex2-requeue-compare": ("futex2_requeue_checks", "sys_tests", [
        (SYS, "\tif ((uint32_t)*word != (uint32_t)v[0].val) return -EAGAIN;\n", ""),
    ]),
    "futex2-requeue-wake": ("futex2_requeue_wakes", "sys_tests", [
        (SYS, "\tlong r = futex_wake(word, INT_MAX), most", "\tlong r = 0, most"),
    ]),
    "futex2-requeue-cap": ("futex2_requeue_capped", "sys_tests", [
        (SYS, "\treturn r < most ? r : most;\n}", "\treturn r;\n}"),
    ]),
    "epoll-create-flags": ("epoll_refusals", "tests", [
        (EPOLL, "\tif (flags & ~EPOLL_CLOEXEC) return -EINVAL;\n", ""),
    ]),
    "epoll-target-kind": ("epoll_refusals", "tests", [
        (EPOLL, "\telse if (!watchable(t->kind) && !(t->kind == K_EPOLL && epfd == fd)) rc = -EPERM;\n", ""),
    ]),
    "epoll-exclusive": ("epoll_refusals", "tests", [
        (EPOLL, "\telse if (op == EPOLL_CTL_ADD && (ev->events & EPOLLEXCLUSIVE) && (ev->events & ~EXCLUSIVE_OK))\n\t\trc = -EINVAL;\n", ""),
    ]),
    "epoll-max": ("epoll_refusals", "tests", [
        (EPWAIT, "\tif (max <= 0 || max > EP_MAX_EVENTS) return -EINVAL;\n", ""),
    ]),
    "epoll-mask-size": ("epoll_refusals", "tests", [
        (EPCALLS, "\treturn mask && size != 8 ? -EINVAL : 0;", "\treturn 0;"),
    ]),
    "epoll-read": ("epoll_refusals", "tests", [
        (FD, "\tcase K_EPOLL: return -EINVAL;     /* as Linux: an epoll set is never read */\n", ""),
    ]),
    "epoll-oneshot": ("epoll_timer", "tests", [
        (EPWAIT, "\t\tif (e->events & EPOLLONESHOT) e->events &= EP_FLAGS;\n", ""),
    ]),
    "epoll-turns": ("epoll_level_turns", "tests", [
        (EPWAIT, "\t\tep->list_pos = i + 1;\n", ""),
    ]),
    "epoll-stale": ("epoll_closed_dropped", "tests", [
        (EPWAIT, "\t\tgone[i] = now != c[i].of;\n", "\t\tgone[i] = 0;\n"),
    ]),
    "fadvise-pipe": ("fadvise_cases", "tests", [
        (HINTS, "\tif (kind == K_PIPE_R || kind == K_PIPE_W) return -ESPIPE;\n", ""),
    ]),
    "fadvise-advice": ("fadvise_cases", "tests", [
        (HINTS, "\t}\n\treturn -EINVAL;\n}\n\n#define FALLOC_KNOWN", "\t}\n\treturn 0;\n}\n\n#define FALLOC_KNOWN"),
    ]),
    "fallocate-keep-size": ("fallocate_cases", "tests", [
        (HINTS, "\tif (!rc && mode) rc = -EOPNOTSUPP;\n", ""),
    ]),
    "fallocate-grow": ("fallocate_cases", "tests", [
        (HINTS, "\tif (!rc && k.st_size < end)", "\tif (!rc && 0)"),
    ]),
    "fallocate-no-shrink": ("fallocate_cases", "tests", [
        (HINTS, "\tif (!rc && k.st_size < end)", "\tif (!rc && k.st_size != end)"),
    ]),
    "fallocate-readonly": ("fallocate_cases", "tests", [
        (HINTS, "\tif (!rc && (ofd_flags(o) & O_ACCMODE) == O_RDONLY) rc = -EBADF;\n", ""),
    ]),
    "fallocate-device": ("fallocate_cases", "tests", [
        (HINTS, "\tif (!rc && o->kind != K_FILE) rc = -ENODEV;\n", ""),
    ]),
    "fallocate-efbig": ("fallocate_cases", "tests", [
        (HINTS, "\tif (!rc && off > LONG_MAX - len) rc = -EFBIG;\n", ""),
    ]),
    "mlock-range": ("memlock_cases", "tests", [
        (MEMLOCK, "\tif (whole < span || start + whole < start) return -EINVAL;\n", ""),
    ]),
    "mlock2-flags": ("memlock_cases", "tests", [
        (MEMLOCK, "c & ~MLOCK_ONFAULT ? -EINVAL : ", ""),
    ]),
    "mlockall-flags": ("memlock_cases", "tests", [
        (MEMLOCK, "\tif (!flags || (flags & ~(MCL_CURRENT | MCL_FUTURE | MCL_ONFAULT)) || flags == MCL_ONFAULT)\n\t\treturn -EINVAL;\n", ""),
    ]),
    "sysinfo-null": ("sysinfo_cases", "tests", [(SYSINFO, "\tif (!si) return -EFAULT;\n", "")]),
    "sysinfo-load-shift": ("sysinfo_cases", "tests", [(SYSINFO, " << LOAD_TO_SI;", ";")]),
    "sysinfo-bytes": ("sysinfo_cases", "tests", [
        (SYSINFO, "\t\tsi->totalram = h[H_MEM_TOTAL_KB] * 1024;", "\t\tsi->totalram = h[H_MEM_TOTAL_KB];"),
    ]),
    "sysinfo-mem-unit": ("sysinfo_cases", "tests", [(SYSINFO, "\tsi->mem_unit = 1;\n", "")]),
    "sysinfo-procs": ("sysinfo_cases", "tests", [
        (SYSINFO, "\tif (procs > 0) si->procs = procs > 0xffff ? 0xffff : procs;\n", ""),
    ]),
}


# Changes that wait on a change outside the library: their test fails on the
# code as it is and must pass once the change is made.
# name: (test, binary, [(file, text now, text with the change)])
PENDING = {}


# Fixes whose test fails only under ThreadSanitizer (run.sh builds a TSan
# pass for them): a race shows as a report, not as a wrong answer.
TSAN = {
    "sock-state-lock": ("sock_state_race", "tests", [
        (SOCK, "static void st_set(struct nonos_ofd *o, int bits) { __atomic_fetch_or(&o->sock_state, bits, __ATOMIC_RELEASE); }",
               "static void st_set(struct nonos_ofd *o, int bits) { o->sock_state |= bits; }"),
        (SOCK, "static int st(const struct nonos_ofd *o) { return __atomic_load_n(&o->sock_state, __ATOMIC_ACQUIRE); }",
               "static int st(const struct nonos_ofd *o) { return o->sock_state; }"),
        # UNLOCK first: the text "LOCK(o->state_lock)" is inside it.
        (SOCK, "UNLOCK(o->state_lock)", "(void)0"),
        (SOCK, "LOCK(o->state_lock)", "(void)0"),
    ]),
    "flags-atomic": ("flags_race", "tests", [
        (FD, "\t\tofd_flags_set(o, O_APPEND | O_NONBLOCK, arg & (O_APPEND | O_NONBLOCK));",
             "\t\to->flags = (o->flags & ~(O_APPEND | O_NONBLOCK)) | (arg & (O_APPEND | O_NONBLOCK));"),
        (FD, "\t\tif (*(int *)arg) ofd_flags_set(o, 0, O_NONBLOCK);\n\t\telse ofd_flags_set(o, O_NONBLOCK, 0);",
             "\t\tif (*(int *)arg) o->flags |= O_NONBLOCK;\n\t\telse o->flags &= ~O_NONBLOCK;"),
    ]),
    "port-atomic": ("port_race", "tests", [
        (FD, "\tuint32_t port = __atomic_load_n(&vfs_port, __ATOMIC_ACQUIRE);\n"
             "\tif (!port) {\n"
             "\t\tif (__nonos_service_port(\"vfs_pool\", &port)) return -EIO;\n"
             "\t\t__atomic_store_n(&vfs_port, port, __ATOMIC_RELEASE);\n"
             "\t}",
             "\tif (!vfs_port && __nonos_service_port(\"vfs_pool\", &vfs_port)) return -EIO;\n"
             "\tuint32_t port = vfs_port;"),
    ]),
    "tty-iflag-atomic": ("tty_race", "tests", [
        (FD, "\t__atomic_store_n(&tty.iflag, now.iflag, __ATOMIC_RELAXED);",
             "\ttty.iflag = now.iflag;"),
        (FD, "\tuint32_t i = __atomic_load_n(&tty.iflag, __ATOMIC_RELAXED);",
             "\tuint32_t i = tty.iflag;"),
    ]),
    "ofd-path-lock": ("path_race", "tests", [
        (FD, "\tLOCK(files_lock);\n\tstrcpy(out, o->path);\n\tUNLOCK(files_lock);", "\tstrcpy(out, o->path);"),
    ]),
    "init-std-atomic": ("std_from_threads", "tests", [
        (FD, "\tif (__atomic_load_n(&done, __ATOMIC_ACQUIRE)) return;", "\tif (done) return;"),
        (FD, "\t\t__atomic_store_n(&done, 1, __ATOMIC_RELEASE);", "\t\tdone = 1;"),
    ]),
}


def main():
    if sys.argv[1:] == ["--list"]:
        for name, (test, binary, _) in REVERTS.items():
            print(name, test, binary)
        return
    if sys.argv[1:] == ["--tsan"]:
        for name, (test, binary, _) in TSAN.items():
            print(name, test, binary)
        return
    if sys.argv[1:] == ["--pending"]:
        for name, (test, binary, _) in PENDING.items():
            print(name, test, binary)
        return
    name, src, dst = sys.argv[1], Path(sys.argv[2]), Path(sys.argv[3])
    table = PENDING if name in PENDING else TSAN if name in TSAN else REVERTS
    shutil.rmtree(dst, ignore_errors=True)
    shutil.copytree(src, dst)
    for rel, fixed, before in table[name][2]:
        p = dst / rel
        text = p.read_text()
        if fixed not in text:
            sys.exit(f"reverts.py: {name}: the fixed text is no longer in {rel}")
        p.write_text(text.replace(fixed, before))


if __name__ == "__main__":
    main()
