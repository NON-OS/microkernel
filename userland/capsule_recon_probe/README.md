# capsule_recon_probe

`recon_probe` is a scope-checked HTTP probe for authorised testing, built on
the std platform layer (`CAPSULE_BUILD_STD := std,panic_abort`). It sends one
HTTP/1.1 GET to each target address, but only after it has verified a signed
scope file and found every target inside it. Each run is recorded in a
hash-chained audit log. The scope, signature and audit formats and the exit
codes are those of the Python tools in `nonos_recon_core`, so one signed scope
and one log serve both; that Python code is not in this repository.

On NONOS the terminal runs it as `recon-probe` through the kernel tool
registry (`src/userspace/tool_capsules/first_party.rs`), with the arguments
of the caller; its output goes to that terminal.

## Parts

- [Usage, what it accepts, what a probe does, the audit log and the exit codes](docs/usage.md)
- [Authority, where it runs, and the tests](docs/authority.md)
