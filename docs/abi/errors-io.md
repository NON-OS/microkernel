# Errors: every errno the kernel defines, 42 to 87

This page lists the values `src/syscall/types/errnos/io.rs` defines; the columns are those of [1 to 40](errors-posix.md).

## Values 42 to 87, from `io.rs`

| Name | Value | Published | Meaning |
|---|---|---|---|
| `ENOMSG` | -42 | no | No message of desired type. |
| `EIDRM` | -43 | no | Identifier removed. |
| `ECHRNG` | -44 | no | Channel number out of range. |
| `EL2NSYNC` | -45 | no | Level 2 not synchronized. |
| `EL3HLT` | -46 | no | Level 3 halted. |
| `EL3RST` | -47 | no | Level 3 reset. |
| `ELNRNG` | -48 | no | Link number out of range. |
| `EUNATCH` | -49 | no | Protocol driver not attached. |
| `ENOCSI` | -50 | no | No CSI structure available. |
| `EL2HLT` | -51 | no | Level 2 halted. |
| `EBADE` | -52 | no | Invalid exchange. |
| `EBADR` | -53 | no | Invalid request descriptor. |
| `EXFULL` | -54 | no | Exchange full. |
| `ENOANO` | -55 | no | No anode. |
| `EBADRQC` | -56 | no | Invalid request code. |
| `EBADSLT` | -57 | no | Invalid slot. |
| `EBFONT` | -59 | no | Bad font file format. |
| `ENOSTR` | -60 | no | Device not a stream. |
| `ENODATA` | -61 | no | No data available. |
| `ETIME` | -62 | no | Timer expired. |
| `ENOSR` | -63 | no | Out of streams resources. |
| `ENONET` | -64 | no | Machine is not on the network. |
| `ENOPKG` | -65 | no | Package not installed. |
| `EREMOTE` | -66 | no | Object is remote. |
| `ENOLINK` | -67 | no | Link has been severed. |
| `EADV` | -68 | no | Advertise error. |
| `ESRMNT` | -69 | no | Srmount error. |
| `ECOMM` | -70 | no | Communication error on send. |
| `EPROTO` | -71 | no | Protocol error. |
| `EMULTIHOP` | -72 | no | Multihop attempted. |
| `EDOTDOT` | -73 | no | RFS specific error. |
| `EBADMSG` | -74 | no | Bad message. |
| `EOVERFLOW` | -75 | no | Value too large for defined data type. |
| `ENOTUNIQ` | -76 | no | Name not unique on network. |
| `EBADFD` | -77 | no | File descriptor in bad state. |
| `EREMCHG` | -78 | no | Remote address changed. |
| `ELIBACC` | -79 | no | Can not access a needed shared library. |
| `ELIBBAD` | -80 | no | Accessing a corrupted shared library. |
| `ELIBSCN` | -81 | no | .lib section in a.out corrupted. |
| `ELIBMAX` | -82 | no | Attempting to link in too many shared libraries. |
| `ELIBEXEC` | -83 | no | Cannot exec a shared library directly. |
| `EILSEQ` | -84 | no | Invalid or incomplete multibyte or wide character. |
| `ERESTART` | -85 | no | Interrupted system call should be restarted. |
| `ESTRPIPE` | -86 | no | Streams pipe error. |
| `EUSERS` | -87 | no | Too many users. |
