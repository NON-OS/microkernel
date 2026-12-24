# Errors: every errno the kernel defines, 88 to 133

This page lists the values [`src/syscall/types/errnos/net.rs`](../../src/syscall/types/errnos/net.rs#L21 "ENOTSOCK") defines; the columns are those of [1 to 40](errors-posix.md).
Only `EOPNOTSUPP`, which `MkProcSpawn` answers for a copy whose parent registers its service, is in the `[errors]` table of [`abi/syscalls.toml:21`](../../abi/syscalls.toml#L21 "errors"); the Published column reads no on every other row.

## Values 88 to 133, from `net.rs`

| Name | Value | Published | Meaning |
|---|---|---|---|
| [`ENOTSOCK`](../../src/syscall/types/errnos/net.rs#L21 "ENOTSOCK") | -88 | no | Socket operation on non-socket. |
| [`EDESTADDRREQ`](../../src/syscall/types/errnos/net.rs#L22 "EDESTADDRREQ") | -89 | no | Destination address required. |
| [`EMSGSIZE`](../../src/syscall/types/errnos/net.rs#L23 "EMSGSIZE") | -90 | no | Message too long. |
| [`EPROTOTYPE`](../../src/syscall/types/errnos/net.rs#L24 "EPROTOTYPE") | -91 | no | Protocol wrong type for socket. |
| [`ENOPROTOOPT`](../../src/syscall/types/errnos/net.rs#L25 "ENOPROTOOPT") | -92 | no | Protocol not available. |
| [`EPROTONOSUPPORT`](../../src/syscall/types/errnos/net.rs#L26 "EPROTONOSUPPORT") | -93 | no | Protocol not supported. |
| [`ESOCKTNOSUPPORT`](../../src/syscall/types/errnos/net.rs#L27 "ESOCKTNOSUPPORT") | -94 | no | Socket type not supported. |
| [`EOPNOTSUPP`](../../src/syscall/types/errnos/net.rs#L28 "EOPNOTSUPP") | -95 | yes | Operation not supported. |
| [`EPFNOSUPPORT`](../../src/syscall/types/errnos/net.rs#L29 "EPFNOSUPPORT") | -96 | no | Protocol family not supported. |
| [`EAFNOSUPPORT`](../../src/syscall/types/errnos/net.rs#L30 "EAFNOSUPPORT") | -97 | no | Address family not supported by protocol. |
| [`EADDRINUSE`](../../src/syscall/types/errnos/net.rs#L31 "EADDRINUSE") | -98 | no | Address already in use. |
| [`EADDRNOTAVAIL`](../../src/syscall/types/errnos/net.rs#L32 "EADDRNOTAVAIL") | -99 | no | Cannot assign requested address. |
| [`ENETDOWN`](../../src/syscall/types/errnos/net.rs#L33 "ENETDOWN") | -100 | no | Network is down. |
| [`ENETUNREACH`](../../src/syscall/types/errnos/net.rs#L34 "ENETUNREACH") | -101 | no | Network is unreachable. |
| [`ENETRESET`](../../src/syscall/types/errnos/net.rs#L35 "ENETRESET") | -102 | no | Network dropped connection on reset. |
| [`ECONNABORTED`](../../src/syscall/types/errnos/net.rs#L36 "ECONNABORTED") | -103 | no | Software caused connection abort. |
| [`ECONNRESET`](../../src/syscall/types/errnos/net.rs#L37 "ECONNRESET") | -104 | no | Connection reset by peer. |
| [`ENOBUFS`](../../src/syscall/types/errnos/net.rs#L38 "ENOBUFS") | -105 | no | No buffer space available. |
| [`EISCONN`](../../src/syscall/types/errnos/net.rs#L39 "EISCONN") | -106 | no | Transport endpoint is already connected. |
| [`ENOTCONN`](../../src/syscall/types/errnos/net.rs#L40 "ENOTCONN") | -107 | no | Transport endpoint is not connected. |
| [`ESHUTDOWN`](../../src/syscall/types/errnos/net.rs#L41 "ESHUTDOWN") | -108 | no | Cannot send after transport endpoint shutdown. |
| [`ETOOMANYREFS`](../../src/syscall/types/errnos/net.rs#L42 "ETOOMANYREFS") | -109 | no | Too many references: cannot splice. |
| [`ETIMEDOUT`](../../src/syscall/types/errnos/net.rs#L43 "ETIMEDOUT") | -110 | yes | Connection timed out. |
| [`ECONNREFUSED`](../../src/syscall/types/errnos/net.rs#L44 "ECONNREFUSED") | -111 | no | Connection refused. |
| [`EHOSTDOWN`](../../src/syscall/types/errnos/net.rs#L45 "EHOSTDOWN") | -112 | no | Host is down. |
| [`EHOSTUNREACH`](../../src/syscall/types/errnos/net.rs#L46 "EHOSTUNREACH") | -113 | no | No route to host. |
| [`EALREADY`](../../src/syscall/types/errnos/net.rs#L47 "EALREADY") | -114 | yes | Operation already in progress. |
| [`EINPROGRESS`](../../src/syscall/types/errnos/net.rs#L48 "EINPROGRESS") | -115 | no | Operation now in progress. |
| [`ESTALE`](../../src/syscall/types/errnos/net.rs#L49 "ESTALE") | -116 | no | Stale file handle. |
| [`EUCLEAN`](../../src/syscall/types/errnos/net.rs#L50 "EUCLEAN") | -117 | no | Structure needs cleaning. |
| [`ENOTNAM`](../../src/syscall/types/errnos/net.rs#L51 "ENOTNAM") | -118 | no | Not a XENIX named type file. |
| [`ENAVAIL`](../../src/syscall/types/errnos/net.rs#L52 "ENAVAIL") | -119 | no | No XENIX semaphores available. |
| [`EISNAM`](../../src/syscall/types/errnos/net.rs#L53 "EISNAM") | -120 | no | Is a named type file. |
| [`EREMOTEIO`](../../src/syscall/types/errnos/net.rs#L54 "EREMOTEIO") | -121 | no | Remote I/O error. |
| [`EDQUOT`](../../src/syscall/types/errnos/net.rs#L55 "EDQUOT") | -122 | no | Disk quota exceeded. |
| [`ENOMEDIUM`](../../src/syscall/types/errnos/net.rs#L56 "ENOMEDIUM") | -123 | no | No medium found. |
| [`EMEDIUMTYPE`](../../src/syscall/types/errnos/net.rs#L57 "EMEDIUMTYPE") | -124 | no | Wrong medium type. |
| [`ECANCELED`](../../src/syscall/types/errnos/net.rs#L58 "ECANCELED") | -125 | no | Operation canceled. |
| [`ENOKEY`](../../src/syscall/types/errnos/net.rs#L59 "ENOKEY") | -126 | no | Required key not available. |
| [`EKEYEXPIRED`](../../src/syscall/types/errnos/net.rs#L60 "EKEYEXPIRED") | -127 | no | Key has expired. |
| [`EKEYREVOKED`](../../src/syscall/types/errnos/net.rs#L61 "EKEYREVOKED") | -128 | no | Key has been revoked. |
| [`EKEYREJECTED`](../../src/syscall/types/errnos/net.rs#L62 "EKEYREJECTED") | -129 | no | Key was rejected by service. |
| [`EOWNERDEAD`](../../src/syscall/types/errnos/net.rs#L63 "EOWNERDEAD") | -130 | no | Owner died. |
| [`ENOTRECOVERABLE`](../../src/syscall/types/errnos/net.rs#L64 "ENOTRECOVERABLE") | -131 | no | State not recoverable. |
| [`ERFKILL`](../../src/syscall/types/errnos/net.rs#L65 "ERFKILL") | -132 | no | Operation not possible due to RF-kill. |
| [`EHWPOISON`](../../src/syscall/types/errnos/net.rs#L66 "EHWPOISON") | -133 | no | Memory page has hardware error. |
