# Errors: every errno the kernel defines, 42 to 87

This page lists the values [`src/syscall/types/errnos/io.rs`](../../src/syscall/types/errnos/io.rs#L21 "ENOMSG") defines; the columns are those of [1 to 40](errors-posix.md).
None of them is in the `[errors]` table of [`abi/syscalls.toml:21`](../../abi/syscalls.toml#L21 "errors"), so the Published column reads no on every row.

## Values 42 to 87, from `io.rs`

| Name | Value | Published | Meaning |
|---|---|---|---|
| [`ENOMSG`](../../src/syscall/types/errnos/io.rs#L21 "ENOMSG") | -42 | no | No message of desired type. |
| [`EIDRM`](../../src/syscall/types/errnos/io.rs#L22 "EIDRM") | -43 | no | Identifier removed. |
| [`ECHRNG`](../../src/syscall/types/errnos/io.rs#L23 "ECHRNG") | -44 | no | Channel number out of range. |
| [`EL2NSYNC`](../../src/syscall/types/errnos/io.rs#L24 "EL2NSYNC") | -45 | no | Level 2 not synchronized. |
| [`EL3HLT`](../../src/syscall/types/errnos/io.rs#L25 "EL3HLT") | -46 | no | Level 3 halted. |
| [`EL3RST`](../../src/syscall/types/errnos/io.rs#L26 "EL3RST") | -47 | no | Level 3 reset. |
| [`ELNRNG`](../../src/syscall/types/errnos/io.rs#L27 "ELNRNG") | -48 | no | Link number out of range. |
| [`EUNATCH`](../../src/syscall/types/errnos/io.rs#L28 "EUNATCH") | -49 | no | Protocol driver not attached. |
| [`ENOCSI`](../../src/syscall/types/errnos/io.rs#L29 "ENOCSI") | -50 | no | No CSI structure available. |
| [`EL2HLT`](../../src/syscall/types/errnos/io.rs#L30 "EL2HLT") | -51 | no | Level 2 halted. |
| [`EBADE`](../../src/syscall/types/errnos/io.rs#L31 "EBADE") | -52 | no | Invalid exchange. |
| [`EBADR`](../../src/syscall/types/errnos/io.rs#L32 "EBADR") | -53 | no | Invalid request descriptor. |
| [`EXFULL`](../../src/syscall/types/errnos/io.rs#L33 "EXFULL") | -54 | no | Exchange full. |
| [`ENOANO`](../../src/syscall/types/errnos/io.rs#L34 "ENOANO") | -55 | no | No anode. |
| [`EBADRQC`](../../src/syscall/types/errnos/io.rs#L35 "EBADRQC") | -56 | no | Invalid request code. |
| [`EBADSLT`](../../src/syscall/types/errnos/io.rs#L36 "EBADSLT") | -57 | no | Invalid slot. |
| [`EBFONT`](../../src/syscall/types/errnos/io.rs#L37 "EBFONT") | -59 | no | Bad font file format. |
| [`ENOSTR`](../../src/syscall/types/errnos/io.rs#L38 "ENOSTR") | -60 | no | Device not a stream. |
| [`ENODATA`](../../src/syscall/types/errnos/io.rs#L39 "ENODATA") | -61 | no | No data available. |
| [`ETIME`](../../src/syscall/types/errnos/io.rs#L40 "ETIME") | -62 | no | Timer expired. |
| [`ENOSR`](../../src/syscall/types/errnos/io.rs#L41 "ENOSR") | -63 | no | Out of streams resources. |
| [`ENONET`](../../src/syscall/types/errnos/io.rs#L42 "ENONET") | -64 | no | Machine is not on the network. |
| [`ENOPKG`](../../src/syscall/types/errnos/io.rs#L43 "ENOPKG") | -65 | no | Package not installed. |
| [`EREMOTE`](../../src/syscall/types/errnos/io.rs#L44 "EREMOTE") | -66 | no | Object is remote. |
| [`ENOLINK`](../../src/syscall/types/errnos/io.rs#L45 "ENOLINK") | -67 | no | Link has been severed. |
| [`EADV`](../../src/syscall/types/errnos/io.rs#L46 "EADV") | -68 | no | Advertise error. |
| [`ESRMNT`](../../src/syscall/types/errnos/io.rs#L47 "ESRMNT") | -69 | no | Srmount error. |
| [`ECOMM`](../../src/syscall/types/errnos/io.rs#L48 "ECOMM") | -70 | no | Communication error on send. |
| [`EPROTO`](../../src/syscall/types/errnos/io.rs#L49 "EPROTO") | -71 | no | Protocol error. |
| [`EMULTIHOP`](../../src/syscall/types/errnos/io.rs#L50 "EMULTIHOP") | -72 | no | Multihop attempted. |
| [`EDOTDOT`](../../src/syscall/types/errnos/io.rs#L51 "EDOTDOT") | -73 | no | RFS specific error. |
| [`EBADMSG`](../../src/syscall/types/errnos/io.rs#L52 "EBADMSG") | -74 | no | Bad message. |
| [`EOVERFLOW`](../../src/syscall/types/errnos/io.rs#L53 "EOVERFLOW") | -75 | no | Value too large for defined data type. |
| [`ENOTUNIQ`](../../src/syscall/types/errnos/io.rs#L54 "ENOTUNIQ") | -76 | no | Name not unique on network. |
| [`EBADFD`](../../src/syscall/types/errnos/io.rs#L55 "EBADFD") | -77 | no | File descriptor in bad state. |
| [`EREMCHG`](../../src/syscall/types/errnos/io.rs#L56 "EREMCHG") | -78 | no | Remote address changed. |
| [`ELIBACC`](../../src/syscall/types/errnos/io.rs#L57 "ELIBACC") | -79 | no | Can not access a needed shared library. |
| [`ELIBBAD`](../../src/syscall/types/errnos/io.rs#L58 "ELIBBAD") | -80 | no | Accessing a corrupted shared library. |
| [`ELIBSCN`](../../src/syscall/types/errnos/io.rs#L59 "ELIBSCN") | -81 | no | .lib section in a.out corrupted. |
| [`ELIBMAX`](../../src/syscall/types/errnos/io.rs#L60 "ELIBMAX") | -82 | no | Attempting to link in too many shared libraries. |
| [`ELIBEXEC`](../../src/syscall/types/errnos/io.rs#L61 "ELIBEXEC") | -83 | no | Cannot exec a shared library directly. |
| [`EILSEQ`](../../src/syscall/types/errnos/io.rs#L62 "EILSEQ") | -84 | no | Invalid or incomplete multibyte or wide character. |
| [`ERESTART`](../../src/syscall/types/errnos/io.rs#L63 "ERESTART") | -85 | no | Interrupted system call should be restarted. |
| [`ESTRPIPE`](../../src/syscall/types/errnos/io.rs#L64 "ESTRPIPE") | -86 | no | Streams pipe error. |
| [`EUSERS`](../../src/syscall/types/errnos/io.rs#L65 "EUSERS") | -87 | no | Too many users. |
