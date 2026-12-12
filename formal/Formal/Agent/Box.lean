/-
NONOS Operating System
Copyright (C) 2026 NONOS Contributors

This program is free software: you can redistribute it and/or modify it under
the terms of the GNU Affero General Public License as published by the Free
Software Foundation, either version 3 of the License, or (at your option) any
later version. See <https://www.gnu.org/licenses/>.

The agent box (F-16, C5, a bounded slice): the box a `linux --box` run is
held in, userland/capsule_linux/src/linux/boxed: preset.rs (`parse`, `OWN`),
items.rs (`allowed`), folders.rs (`folder`, `under`, `may_write`) and the
empty case of dests.rs (`list`). Paths are byte lists; `dlist` stands for
the rest of dests.rs, which is checked by the differential, not modelled.

Hypothesis, named where it is used: the path `may_write` is asked about is
the walked path (file/walk, `follow`: links followed, `.` and `..` resolved,
byte exact, no case folding), so a link inside a box folder is checked as
its target. The walk is not modelled.

- under_sep (Box/Under.lean, with under_trans and folder_ok): `under` needs
  a separator after the folder, so /tmp/a does not cover /tmp/ab;
- under_trans: a path under a folder under an own folder is under that own
  folder;
- folder_ok: a folder a box accepts is absolute, printable ASCII, has no
  empty, . or .. part, and lies under one of OWN;
- parse_folders_own (BoxRules.lean, with the rest below): every folder of
  every box lies under one of OWN;
- box_write_own: a write a box allows is under one of OWN, and under a
  folder the box names;
- strict_tmp: strict leaves only /tmp;
- mask_no_user: no box mask grants FILES_USER (the user-files broker, which
  never asks `may_write`);
- mask_net: a box grants the network exactly when it names a destination;
  strict, offline and learn name none;
- a_box_allows: the statements are not empty.

Out of scope (the row stays partial): that the Rust `folder`, `parse` and
items.rs are this model (`under` and `may_write` are, in
verification/extraction BoxRulesRefinement.lean); that every write asks `may_write` (open/named.rs answers dev, pty, /models, the
user broker and synth paths first, outside the rule); the walk; the rest of
dests.rs; the spending limit of C5; sealed tests.
-/
import Formal.Agent.Box.Path

namespace Formal.Agent.Box

/-- Mask bits of nonos_linux_policy::mask. -/
def NET_ANON : Nat := 2
def FILES_HOME : Nat := 8
def FILES_USER : Nat := 16
def EXEC : Nat := 64
def TTY : Nat := 256

inductive Preset
  | strict
  | offline
  | allow
  | learn
  deriving DecidableEq

structure BoxPolicy where
  preset : Preset
  mask : Nat
  folders : List Bytes
  dests : Bytes

/-- Split on `,`. -/
def items : Bytes → List Bytes
  | [] => [[]]
  | c :: t => if c == 44 then [] :: items t else
    match items t with
    | [] => [[c]]
    | p :: ps => (c :: p) :: ps

variable (dlist : List Bytes → Option Bytes) (sortDedup : List Bytes → List Bytes)

/-- dests.rs `list`: empty for no item; the rest is `dlist`. -/
def destList (ns : List Bytes) : Option Bytes := if ns = [] then some [] else dlist ns

/-- `collect` of `folder` over the items: none at the first one refused. -/
def folderAll : List Bytes → Option (List Bytes)
  | [] => some []
  | x :: xs =>
    match folder x, folderAll xs with
    | some f, some fs => some (f :: fs)
    | _, _ => none

/-- items.rs `allowed`; `sortDedup` (sort, dedup) is a parameter. -/
def allowed (its : Bytes) : Option (List Bytes × Bytes) :=
  let split := items its
  let nets := split.filterMap fun i => if (str "net:").isPrefixOf i then some (i.drop 4) else none
  match folderAll (split.filter fun i => !(str "net:").isPrefixOf i), destList dlist nets with
  | some fs, some d => some (sortDedup fs, d)
  | _, _ => none

/-- preset.rs `parse`. -/
def parse (word : Bytes) : Option BoxPolicy :=
  if word = str "strict" then some ⟨.strict, TTY ||| EXEC, [str "/tmp"], []⟩
  else if word = str "offline" then some ⟨.offline, TTY ||| EXEC ||| FILES_HOME, OWN, []⟩
  else if word = str "learn" then some ⟨.learn, TTY ||| EXEC ||| FILES_HOME, OWN, []⟩
  else if (str "allow:").isPrefixOf word then
    match allowed dlist sortDedup (word.drop 6) with
    | none => none
    | some (fs, d) => some ⟨.allow, TTY ||| EXEC ||| FILES_HOME ||| (if d.isEmpty then 0 else NET_ANON), fs, d⟩
  else none

end Formal.Agent.Box
