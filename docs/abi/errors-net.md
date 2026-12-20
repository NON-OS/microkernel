# Errors: every errno the kernel defines, 88 to 133

This page lists the values `src/syscall/types/errnos/net.rs` defines; the columns are those of [1 to 40](errors-posix.md).

## Values 88 to 133, from `net.rs`

| Name | Value | Published | Meaning |
|---|---|---|---|
| `ENOTSOCK` | -88 | no | Socket operation on non-socket. |
| `EDESTADDRREQ` | -89 | no | Destination address required. |
| `EMSGSIZE` | -90 | no | Message too long. |
| `EPROTOTYPE` | -91 | no | Protocol wrong type for socket. |
| `ENOPROTOOPT` | -92 | no | Protocol not available. |
| `EPROTONOSUPPORT` | -93 | no | Protocol not supported. |
| `ESOCKTNOSUPPORT` | -94 | no | Socket type not supported. |
| `EOPNOTSUPP` | -95 | no | Operation not supported. |
| `EPFNOSUPPORT` | -96 | no | Protocol family not supported. |
| `EAFNOSUPPORT` | -97 | no | Address family not supported by protocol. |
| `EADDRINUSE` | -98 | no | Address already in use. |
| `EADDRNOTAVAIL` | -99 | no | Cannot assign requested address. |
| `ENETDOWN` | -100 | no | Network is down. |
| `ENETUNREACH` | -101 | no | Network is unreachable. |
| `ENETRESET` | -102 | no | Network dropped connection on reset. |
| `ECONNABORTED` | -103 | no | Software caused connection abort. |
| `ECONNRESET` | -104 | no | Connection reset by peer. |
| `ENOBUFS` | -105 | no | No buffer space available. |
| `EISCONN` | -106 | no | Transport endpoint is already connected. |
| `ENOTCONN` | -107 | no | Transport endpoint is not connected. |
| `ESHUTDOWN` | -108 | no | Cannot send after transport endpoint shutdown. |
| `ETOOMANYREFS` | -109 | no | Too many references: cannot splice. |
| `ETIMEDOUT` | -110 | no | Connection timed out. |
| `ECONNREFUSED` | -111 | no | Connection refused. |
| `EHOSTDOWN` | -112 | no | Host is down. |
| `EHOSTUNREACH` | -113 | no | No route to host. |
| `EALREADY` | -114 | no | Operation already in progress. |
| `EINPROGRESS` | -115 | no | Operation now in progress. |
| `ESTALE` | -116 | no | Stale file handle. |
| `EUCLEAN` | -117 | no | Structure needs cleaning. |
| `ENOTNAM` | -118 | no | Not a XENIX named type file. |
| `ENAVAIL` | -119 | no | No XENIX semaphores available. |
| `EISNAM` | -120 | no | Is a named type file. |
| `EREMOTEIO` | -121 | no | Remote I/O error. |
| `EDQUOT` | -122 | no | Disk quota exceeded. |
| `ENOMEDIUM` | -123 | no | No medium found. |
| `EMEDIUMTYPE` | -124 | no | Wrong medium type. |
| `ECANCELED` | -125 | no | Operation canceled. |
| `ENOKEY` | -126 | no | Required key not available. |
| `EKEYEXPIRED` | -127 | no | Key has expired. |
| `EKEYREVOKED` | -128 | no | Key has been revoked. |
| `EKEYREJECTED` | -129 | no | Key was rejected by service. |
| `EOWNERDEAD` | -130 | no | Owner died. |
| `ENOTRECOVERABLE` | -131 | no | State not recoverable. |
| `ERFKILL` | -132 | no | Operation not possible due to RF-kill. |
| `EHWPOISON` | -133 | no | Memory page has hardware error. |
