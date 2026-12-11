/-
NONOS Operating System
Copyright (C) 2026 NONOS Contributors

This program is free software: you can redistribute it and/or modify it under
the terms of the GNU Affero General Public License as published by the Free
Software Foundation, either version 3 of the License, or (at your option) any
later version. See <https://www.gnu.org/licenses/>.

The receipt chain (F-17, a bounded slice): userland/nonos_receipt frame.rs
(`split`), read.rs (`take`), chain.rs (`genesis`, `step`, `Chain::of`) and
abi/receipt_chain.md section 3. A receipt is a 16-byte header (magic
NONOSRCP, version 1, link count 7, reserved 0), then seven links, each an
8-byte head (kind, reserved 0, body length at most MAX_BODY) and its body,
kinds 1 to 7 in order, each once; what follows link 7 is handed back. The
chain is L0 = H(genesis domain | header), Li = H(link domain | L(i-1) |
head i | body i). BLAKE3 is the parameter `H`; what it must give is named
where used: 32-byte outputs, and no collision (idealized: the theorems hold
except with the collision advantage against BLAKE3).
-/

namespace Formal.Receipt

abbrev Bytes := List Nat

def str (s : String) : Bytes := s.toList.map Char.toNat

def MAGIC : Bytes := str "NONOSRCP"
def GENESIS : Bytes := str "NONOS.receipt.genesis.v1"
def LINKDOM : Bytes := str "NONOS.receipt.link.v1"
def MAX_BODY : Nat := 2 ^ 20

def le16 (b : Bytes) (i : Nat) : Nat := b.getD i 0 + 256 * b.getD (i + 1) 0
def le32 (b : Bytes) (i : Nat) : Nat := le16 b i + 65536 * le16 b (i + 2)

/-- read.rs `take`. -/
def take (n : Nat) (bs : Bytes) : Option (Bytes × Bytes) :=
  if n ≤ bs.length then some (bs.take n, bs.drop n) else none

def headerOk (h : Bytes) : Bool :=
  h.take 8 == MAGIC && le16 h 8 == 1 && le16 h 10 == 7 && le32 h 12 == 0

/-- frame.rs `link`: the head, the body, the bytes after. -/
def link (k : Nat) (bs : Bytes) : Option (Bytes × Bytes × Bytes) :=
  match take 8 bs with
  | none => none
  | some (head, r) =>
    if le16 head 0 != k || le16 head 2 != 0 || MAX_BODY < le32 head 4 then none
    else
      match take (le32 head 4) r with
      | none => none
      | some (body, r') => some (head, body, r')

def links : List Nat → Bytes → Option (List (Bytes × Bytes) × Bytes)
  | [], bs => some ([], bs)
  | k :: ks, bs =>
    match link k bs with
    | none => none
    | some (head, body, r) =>
      match links ks r with
      | none => none
      | some (ls, rest) => some ((head, body) :: ls, rest)

structure Frame where
  header : Bytes
  links : List (Bytes × Bytes)
  rest : Bytes

def KINDS : List Nat := [1, 2, 3, 4, 5, 6, 7]

/-- frame.rs `split`. -/
def split (bs : Bytes) : Option Frame :=
  match take 16 bs with
  | none => none
  | some (h, r) =>
    if !headerOk h then none
    else
      match links KINDS r with
      | none => none
      | some (ls, rest) => some ⟨h, ls, rest⟩

variable (H : Bytes → Bytes)

def genesis (header : Bytes) : Bytes := H (GENESIS ++ header)

def step (prev head body : Bytes) : Bytes := H (LINKDOM ++ prev ++ head ++ body)

/-- L0 to Ln over the links, in order. -/
def chainFrom (prev : Bytes) : List (Bytes × Bytes) → List Bytes
  | [] => [prev]
  | (h, b) :: ls => prev :: chainFrom (step H prev h b) ls

/-- chain.rs `Chain::of`: L0 to L7. -/
def chainOf (f : Frame) : List Bytes := chainFrom H (genesis H f.header) f.links

/-- The bytes a frame stands for. -/
def linkBytes : List (Bytes × Bytes) → Bytes
  | [] => []
  | (h, b) :: ls => h ++ b ++ linkBytes ls

end Formal.Receipt
