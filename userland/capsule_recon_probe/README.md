# capsule_recon_probe

`recon_probe` is a scope-checked HTTP probe for authorised testing, built on
the std platform layer (`CAPSULE_BUILD_STD := std,panic_abort`,
[Capsule.mk](Capsule.mk#L22 "CAPSULE_BUILD_STD")). It sends one HTTP/1.1 GET to each target
address ([`sonda.rs:1`](src/sonda.rs#L1 "GET")), but only after it has verified a signed scope
file and found every target inside it ([`main.rs:6-13`](src/main.rs#L6-L13 "scope")). Each run
is recorded in a hash-chained audit log ([`audit.rs:1-4`](src/audit.rs#L1-L4 "audit")). The scope,
signature and audit formats and the exit codes are those of the Python tools in
`nonos_recon_core` ([`main.rs:15`](src/main.rs#L15 "nonos_recon_core"),
[`scope.rs:3`](src/scope.rs#L3 "nonos_recon_core")), so one signed scope and one log serve both;
that Python code is not in this repository.

On NONOS the terminal runs it as `recon-probe`
([`tool.rs:70`](../capsule_terminal/src/command/builtin/tool.rs#L70 "recon")) through the kernel
tool registry ([`first_party.rs:26-39`](../../src/userspace/tool_capsules/first_party.rs#L26-L39 "nonos")),
with the arguments of the caller; its output goes to that terminal.

## Parts

- [Usage, what it accepts, what a probe does, the audit log and the exit codes](docs/usage.md)
- [Authority, where it runs, and the tests](docs/authority.md)
