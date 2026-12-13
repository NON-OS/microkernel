/-
NONOS Operating System
Copyright (C) 2026 NONOS Contributors

This program is free software: you can redistribute it and/or modify it under
the terms of the GNU Affero General Public License as published by the Free
Software Foundation, either version 3 of the License, or (at your option) any
later version. See <https://www.gnu.org/licenses/>.

The framing of the review reader (userland/nonos_review/src/frame.rs, the
record of abi/review.md): a 116-byte head (magic NRV1, version 1, stars,
two reserved zero bytes, release, receipt, time, key, then the listing and
text lengths, little-endian 16-bit at 112 and 114), the listing of at most
128 bytes, the text of at most 1024, and a 64-byte signature, nothing
after. `frame` makes the checks frame.rs makes, in its order, with its
refusals; read.rs reads every field from the head and signs the head, the
listing and the text. formal/scripts/review_diff.sh runs both on the same
bytes.

Proven: what `frame` accepts is the four parts end to end with the lengths
its head names (`frame_spec`), every such four parts are accepted
(`frame_of`), so the bytes are fixed by what is read and no two records
read as one (`frame_inj`), and none is longer than MAX_LEN (`frame_len`).
-/

namespace Formal.Review

abbrev Bytes := List Nat

def HEAD : Nat := 116
def LISTING_MAX : Nat := 128
def TEXT_MAX : Nat := 1024
def SIG : Nat := 64
def MAX_LEN : Nat := HEAD + LISTING_MAX + TEXT_MAX + SIG

/-- "NRV1". -/
def MAGIC : Bytes := [78, 82, 86, 49]
def VERSION : Nat := 1

def le16 (b : Bytes) (i : Nat) : Nat := b.getD i 0 + 256 * b.getD (i + 1) 0

/-- What frame.rs asks of the head. -/
def headOk (h : Bytes) : Bool :=
  h.take 4 == MAGIC && h.getD 4 0 == VERSION && h.getD 6 0 == 0 && h.getD 7 0 == 0
    && decide (le16 h 112 ≤ LISTING_MAX) && decide (le16 h 114 ≤ TEXT_MAX)

/-- The refusals of frame.rs, in the order it makes them. -/
inductive Refused
  | length | magic | version | reserved | listing | text
deriving DecidableEq, Repr

structure Parts where
  head : Bytes
  listing : Bytes
  text : Bytes
  sig : Bytes
deriving DecidableEq

/-- frame.rs `frame`, check for check. -/
def frame (bs : Bytes) : Except Refused Parts :=
  if bs.length < HEAD then .error .length
  else
    let h := bs.take HEAD
    let (ll, tl) := (le16 h 112, le16 h 114)
    if h.take 4 != MAGIC then .error .magic
    else if h.getD 4 0 != VERSION then .error .version
    else if (h.getD 6 0 != 0 || h.getD 7 0 != 0) then .error .reserved
    else if LISTING_MAX < ll then .error .listing
    else if TEXT_MAX < tl then .error .text
    else if bs.length != HEAD + ll + tl + SIG then .error .length
    else .ok ⟨h, (bs.drop HEAD).take ll, (bs.drop (HEAD + ll)).take tl, bs.drop (HEAD + ll + tl)⟩

/-- What one accepted record is. -/
def PartsOk (p : Parts) : Prop :=
  p.head.length = HEAD ∧ headOk p.head = true ∧ p.listing.length = le16 p.head 112
    ∧ p.text.length = le16 p.head 114 ∧ p.sig.length = SIG

def join (p : Parts) : Bytes := p.head ++ p.listing ++ p.text ++ p.sig

theorem split3 (bs : Bytes) (n a b : Nat) :
    bs = bs.take n ++ ((bs.drop n).take a ++ ((bs.drop (n + a)).take b ++ bs.drop (n + a + b))) := by
  conv => lhs; rw [← List.take_append_drop n bs]
  congr 1
  conv => lhs; rw [← List.take_append_drop a (bs.drop n)]
  congr 1
  rw [List.drop_drop]
  conv => lhs; rw [← List.take_append_drop b (bs.drop (n + a))]
  congr 1
  rw [List.drop_drop]

theorem pick (h l t s : Bytes) :
    ((h ++ (l ++ (t ++ s))).drop h.length).take l.length = l ∧
    ((h ++ (l ++ (t ++ s))).drop (h.length + l.length)).take t.length = t ∧
    (h ++ (l ++ (t ++ s))).drop (h.length + l.length + t.length) = s := by
  refine ⟨?_, ?_, ?_⟩
  · simp
  · rw [List.drop_append]; simp
  · rw [Nat.add_assoc, List.drop_append, List.drop_append, List.drop_left]

theorem frame_spec {bs : Bytes} {p : Parts} (e : frame bs = .ok p) : bs = join p ∧ PartsOk p := by
  unfold frame at e
  simp only at e
  split at e; · cases e
  rename_i hl
  split at e; · cases e
  rename_i hm
  split at e; · cases e
  rename_i hv
  split at e; · cases e
  rename_i hr
  split at e; · cases e
  rename_i hli
  split at e; · cases e
  rename_i hte
  split at e; · cases e
  rename_i hn
  cases e
  simp at hm hv hr hli hte hn
  have hh : (bs.take HEAD).length = HEAD := by simp [HEAD] at hl ⊢; omega
  refine ⟨?_, hh, ?_, ?_, ?_, ?_⟩
  · simp only [join, List.append_assoc]
    exact split3 bs HEAD _ _
  · simp [headOk, hm, hv, hr.1, hr.2]; omega
  · simp [List.length_take, List.length_drop]; omega
  · simp [List.length_take, List.length_drop]; omega
  · simp [List.length_drop]; omega

theorem frame_of {p : Parts} (ok : PartsOk p) : frame (join p) = .ok p := by
  obtain ⟨hl, hok, ll, tl, sl⟩ := ok
  obtain ⟨h, l, t, s⟩ := p
  simp only at hl hok ll tl sl
  simp [headOk] at hok
  obtain ⟨⟨⟨⟨⟨hm, hv⟩, h6⟩, h7⟩, hli⟩, hte⟩ := hok
  have tk : (h ++ l ++ t ++ s).take HEAD = h := by
    rw [List.append_assoc, List.append_assoc, ← hl, List.take_left]
  have len : (h ++ l ++ t ++ s).length = HEAD + le16 h 112 + le16 h 114 + SIG := by
    simp [List.length_append]; omega
  obtain ⟨pl, pt, ps⟩ := pick h l t s
  unfold frame join
  simp only
  rw [tk, if_neg (by omega)]
  simp [hm, hv, h6, h7, len, Nat.not_lt.mpr hli, Nat.not_lt.mpr hte]
  rw [← hl, ← ll, ← tl]
  simp only [List.append_assoc, pl, pt, ps, and_self]
  rw [if_pos (by omega)]

theorem frame_inj {a b : Bytes} {p : Parts} (ea : frame a = .ok p) (eb : frame b = .ok p) :
    a = b := by
  rw [(frame_spec ea).1, (frame_spec eb).1]

theorem frame_len {bs : Bytes} {p : Parts} (e : frame bs = .ok p) : bs.length ≤ MAX_LEN := by
  obtain ⟨eq, hl, hok, ll, tl, sl⟩ := frame_spec e
  simp [headOk] at hok
  rw [eq]
  simp [join, List.length_append, hl, ll, tl, sl, MAX_LEN]
  omega

end Formal.Review
