# capsule_linux_proofs fuzz targets

cargo-fuzz targets for the Linux personality (`userland/capsule_linux`): its
readers of guest and package input, its futex, path and /proc code, and the
wire it serves. Each target runs the shipped source, mounted by path, on
arbitrary input and checks the properties its file states at the top, beyond
the absence of a panic.

| Target | Input and property |
|---|---|
| `box_word` | Any bytes as the box a `linux --box` command names: refused, or a box every part of which is canonical (nonos_capsule_linux_proofs::boxed::check) |
| `cache_names` | Any run of renames rename(2) allows over the family's file copies (file/held/cache/names.rs, as it ships), checked after every step against a list kept by path components: every copy under a renamed name moves with it, a copy at the name it lands on is replaced, and a copy whose name only begins the same stays |
| `install_archive` | Any bytes as a package the installer unpacks (install/tar.rs, deb/ar.rs, unpacked.rs and member/name.rs, as they ship): member bytes stay inside their tar, unpacking within MAX_INFLATED, and no accepted name is absolute or has a `..` component |
| `damage_boxes` | Any boxes a client names in wl_surface.damage_buffer, at any scale, cut to any box a commit shows: at most four kept, none empty, each named box inside one of them, each cut one inside the box shown (nonos_capsule_linux_proofs::damage_boxes_check) |
| `futex` | the pure parts of the futex call as they ship (call/futex_op, futex_time.rs, futex_requeue.rs, guest/futex_pick.rs) on arguments, a timespec, the clocks and a list of parked waiters, all from the input |
| `futex_calls` | The futex call as it ships (call/futex, guest/threads/futex.rs, serve/family_futex.rs) driven by any sequence of WAIT, WAIT_BITSET, WAKE, WAKE_BITSET, REQUEUE, CMP_REQUEUE, WAKE_OP and raw operations from eight threads, with stores to the words, timespecs, the clock moving, threads ending and threads the kernel loses, all from the input |
| `linux_inputs` | What a Linux guest or a package server hands the personality: Wayland wire messages, a guest ELF, tar, deb and gzip archives, base64 and HTTP replies |
| `linux_names` | Any bytes as a DNS question a guest sends and as the head of an image a guest runs (net/dns/name.rs, call/spawn/exec_shebang.rs, as they ship): a name is the labels the question holds, dotted, none over 63 bytes and all of them no more than 255; a `#!` line gives an interpreter with no blank in it and an argument with none at either end, both from the first 127 bytes |
| `linux_words` | Any bytes as the struct sched_attr a guest hands sched_setattr, at any size it names, and as a program's kept closure (call/sched/attr_word.rs, file/store/pack/closure.rs, as they ship): no nice value a process is let keep is lower than the one it has, sched_getattr writes the size it reports, and a closure reads back to the names it keeps |
| `linux_socks` | Any bytes a guest writes to the SOCKS endpoint at 127.0.0.1:9050, in the pieces the input names (nonos_capsule_linux_proofs::linux::net::routed::socks): the SOCKS5 greeting, an RFC 1929 username and password, SOCKS4 and SOCKS4a |
| `openat2` | openat2 checks as they ship (file/calls/openat2), on a struct open_how, a link table, a working directory, a directory descriptor and a name, all from the input. struct open_how is answered exactly as Linux answers it (how_linux.rs), and the flags of openat as Linux takes them; any later refusal is one the walk documents |
| `path_walk` | the path of the Linux personality walk (file/walk/walk_core.rs, as it ships) on a tree and a path a guest chose: up to eight links, each a name and a target, then a root and a path, all from the input: every walk ends under its root with no `.` or `..` left, and is refused only as a loop or a name too long, never so when it has no links and fits |
| `proc_files` | /proc/<pid>/stat, statm, status, cmdline, environ, comm and limits as the personality renders them (made/proc/pid_files, pid_status, as they ship), for a family in any state a guest can bring it to (proc_state.rs): any name, ids, threads and masks, an argument block of any bytes and size, and any measured use, nice values and limits behind the host doubles |
| `proc_views` | /proc as the personality makes it from the view of the family (file/made/ proc, as it ships), on a family, its descriptor tables, its address spaces and a path, all from the input (proc_check.rs) |
| `serve_wire` | What SERVE_Its capsule hands the personality (P.9, the SERVE_ONE design) |
| `termios2_set` | Any bytes as the settings a terminal had and what a guest hands TCSETS2: refused unless 44 bytes, else the settings of the guest with only their line rates chosen (nonos_capsule_linux_proofs::linux::console::termios2_check) |
| `tty_input_map` | Any bytes as a terminal settings and what it sends: each byte read is the one typed, mapped as c_iflag says, or none for a carriage return under IGNCR (nonos_capsule_linux_proofs::console::input_map_check) |
| `xattr_table` | Any run of setxattr, getxattr, removexattr and listxattr on a few paths, with files forgotten and renamed between (file/xattrs/xattr_table, as it ships), checked after every step against a plain list: a name only from a namespace tmpfs keeps, XATTR_CREATE and XATTR_REPLACE answering as setxattr does and both at once refused, no value past 64 KiB kept, and a rename rename(2) allows carrying the attributes of a file, and of everything under a directory, over those of the name it replaces |

Every target is listed in `fuzz/targets.json` under `ci`.

Run one locally with a nightly toolchain and cargo-fuzz:

    cd userland/capsule_linux_proofs/fuzz
    cargo fuzz run box_word -- -max_total_time=60

A crash leaves its input under `artifacts/<target>/`; the corpus each run
grows is under `corpus/<target>/`. See [fuzz/README.md](../../../fuzz/README.md)
for how CI runs them.
