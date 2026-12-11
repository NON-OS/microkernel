# Vault and Harbour

Code: `nonos_vault`, `capsule_keyring`, `capsule_net_nym`,
`nsh_record_store`.

Every project is versioned from its first keystroke, so work is never
lost and nothing needs saving. Backups go encrypted to the other
machines of the person or a drive. Publishing goes to the Agora or a forge under a name
that says nothing about the person.

## Components and gates

| Row | Design | Gate |
|---|---|---|
| V1 continuous history | every write is a checkpoint in a local content-addressed history; the desktop suggests clean commits from it | power pulled mid-edit loses at most the last seconds |
| V2 encrypted backup | keys in the keyring sealed to the TPM; chunks encrypted before they leave; to the machines of the person ([mesh.md](mesh.md)), a drive, or storage they name, over Nym | wipe and restore: every project byte for byte; the backup host can read nothing |
| V3 reminders | unsaved work, unpushed commits and stale backups shown on the desktop with a reminder in words; nothing leaves without a yes; a standing yes per destination, revocable | a reminder for each state; nothing sent without a recorded yes |
| V4 pseudonyms | one signing key and name per project; commits carry no real name, host, time zone or locale; no two pseudonyms linked unless the person links them | a published repository has no field naming the machine or the person |
| V5 publishing | machine to machine over Nym with signed refs; forge accounts the person creates once, token in the keyring, pushes over Nym; every release with its receipt | a second machine clones over Nym and verifies; the forge never sees the machine address |
| V6 secret scan | before any push or backup the kernel scans for keyring secrets and refuses, naming the file | a planted key is refused before it leaves |

NØNOS never creates forge accounts: forges forbid accounts made by
software, and a banned account loses the code of the person. The person creates
the account once; everything after is automatic. Agents commit in their
own worktrees under the pseudonym of the project and never push.
