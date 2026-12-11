/-
NONOS Operating System
Copyright (C) 2026 NONOS Contributors

This program is free software: you can redistribute it and/or modify it under
the terms of the GNU Affero General Public License as published by the Free
Software Foundation, either version 3 of the License, or (at your option) any
later version. See <https://www.gnu.org/licenses/>.

Paths and folders of the agent box (Box.lean): folders.rs of
userland/capsule_linux/src/linux/boxed (`folder`, `under`, `may_write`) and
the own folders of preset.rs (`OWN`). Paths are byte lists.
-/

namespace Formal.Agent.Box

abbrev Bytes := List Nat

def str (s : String) : Bytes := s.toList.map Char.toNat

def SLASH : Nat := 47

/-- folders.rs `under`: `folder` is a prefix of `path`, followed by nothing or `/`. -/
def under (path folder : Bytes) : Bool :=
  folder.isPrefixOf path && (match path.drop folder.length with
    | [] => true
    | c :: _ => c == SLASH)

def OWN : List Bytes := [str "/dev/shm", str "/home", str "/root", str "/run", str "/tmp", str "/var/tmp"]

/-- Split on `/`, as `split(|b| *b == b'/')`. -/
def parts : Bytes → List Bytes
  | [] => [[]]
  | c :: t => if c == SLASH then [] :: parts t else
    match parts t with
    | [] => [[c]]
    | p :: ps => (c :: p) :: ps

def badPart (p : Bytes) : Bool := p.isEmpty || p == str "." || p == str ".."

/-- folders.rs `folder`. -/
def folder (item : Bytes) : Option Bytes :=
  match item with
  | c :: rest =>
    if c != SLASH then none
    else if !rest.all (fun b => 33 ≤ b && b ≤ 126) then none
    else if (parts rest).any badPart then none
    else if !OWN.any (under item) then none
    else some item
  | [] => none

def mayWrite (folders : List Bytes) (path : Bytes) : Bool := folders.any (under path)

end Formal.Agent.Box
