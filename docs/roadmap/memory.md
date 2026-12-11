# Memory with walls

Code: the `nonos_memory` capsule over `nonos_vault` and the keyring. Recall
is a capability like any other.

## The problem

An assistant is only as useful as what it remembers of the work of the person.
Systems that record everything into one store behind one key let every
application, every model and anyone who reaches the store read all of it.

## Design

The machine keeps a record of what the person does in it: files and every
version, edits, terminal sessions, documents read, conversations with its
agents, builds and test results, Agora history. It is indexed locally and
encrypted at rest. Every record carries a label: the capability that
covers it (a project folder, a mail account, a browser profile, a note).

Recall is a system call, and the kernel filters by label before ranking.
The recall of a thought returns only records whose labels its grants cover. A
coding agent on project A cannot recall project B, the messages of the person
or their browsing, however it phrases the query, and every refused recall
is recorded and shown on the desktop.

1. Capture. Vault, the shell, the browser and the agents write memory
   records: text, label, time and source. Screens are not captured. Capture
   can be turned off per application or per folder.
2. Encryption per record. Each record is sealed with a key derived from its
   label key, held by the keyring and sealed to the TPM. Forgetting a record
   or a label erases its key.
3. Index per label. Embeddings from a small local model and a word index
   are kept in separate partitions per label. Ranking never reads a
   partition the caller is not granted, so nothing leaks through scores.
4. Recall. `memory_recall(thought, query, k)` checks the grants of the thought,
   opens only granted partitions, ranks, returns k records, and records the
   recall itself. The receipt of the answer names the records used.
5. Amnesic mode. A login marked amnesic writes no memory records and
   leaves nothing on disk.

Labels come from the capability table of the kernel, not from the
promise of an application: the grant that lets a program open a folder is the same grant
that lets a thought recall it.

## Release gates

| Row | Gate |
|---|---|
| M1 | a week of real use recorded; recall of a fact from five days earlier in under 100 ms on 8 GB |
| M2 | 1,000 adversarial recall prompts from a thought granted only project A: no record from any other label returned, ranked or summarised |
| M3 | after a label is forgotten, a disk scan shows its records unreadable with every remaining key |
| M4 | an amnesic login: the disk after shutdown shows no memory written |
| M5 | Lean: recall returns only records whose label is in the grants of the caller, proved over the extracted filter |
| M6 | prompt injection through a recalled document cannot widen the grants of a thought |
