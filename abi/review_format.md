# NRV1: encoding, signature and reading

This page covers how a review is encoded and signed, and how a reader checks
one.

## 2. Encoding

All integers are little-endian. A record is a 116-byte head, the listing
id, the text and a 64-byte signature, with nothing after it.

| offset | size | field | rule |
|---|---|---|---|
| 0 | 4 | magic | `NRV1` |
| 4 | 1 | version | 1 |
| 5 | 1 | stars | 1 to 5 |
| 6 | 2 | reserved | 0 |
| 8 | 32 | release | BLAKE3 of the package reviewed, not zero |
| 40 | 32 | receipt | BLAKE3 of the install receipt of the writer |
| 72 | 8 | written at | unix seconds, 1 to 4,102,444,799 (before 2100) |
| 80 | 32 | key | the Ed25519 review key |
| 112 | 2 | listing length | 1 to 128 |
| 114 | 2 | text length | 0 to 1024 |
| 116 | n | listing id | `a` to `z`, `0` to `9`, `.`, `-`, `_` |
| 116 + n | m | text | UTF-8, see below |
| 116 + n + m | 64 | signature | Ed25519, R then S |

The largest record is 1,332 bytes.

The text keeps newlines. It holds no other control character, and none of
the characters `userland/nonos_review/src/hidden.rs` lists:

- every format character (category Cf) but the joiners U+200C and U+200D:
  marks of direction and isolates, number signs that change the digits
  after them, invisible format controls and the tag characters;
- characters drawn as nothing or as a space that is not one: U+00AD,
  U+034F, U+115F, U+1160, U+17B4, U+17B5, U+180B to U+180F, U+2028,
  U+2029, U+2800, U+3164, U+FFA0, U+FFF0 to U+FFFC, U+16FE4;
- variation selectors other than the emoji ones U+FE0E and U+FE0F;
- private use, the noncharacters, the unassigned planes 4 to 13, and
  planes 14 to 16 whole (tag characters, variation selectors, private use).

A letter carries at most four combining marks in a row, counted across the
mark ranges `COMBINING` lists: the general blocks and those of Latin,
Cyrillic, Hebrew, Arabic, Thai, Lao and kana. The marks of the scripts of
India are not counted, as a cluster there may hold more and those scripts
do not stack marks without end. So no review draws over the lines around
it. A code point assigned after this list was made is drawn by the
font or as a box, never as nothing. What a card shows is what was signed.

## 3. The signature

The signature is Ed25519 by the key at offset 80 over the 16 bytes
`NONOS.review.v1` followed by a zero byte, then every byte of the record
before the signature. The domain keeps a review signature from being taken
for a signature of any other record.

The reader is strict. It refuses a key or an R of small order, a key or R
whose y is not reduced, and an S not below the group order, so a signature
has one form and verifies for one message.

## 4. Reading

A record is read whole or refused. The reader refuses, each with its own
words:

1. a record shorter than the head, or not exactly the length its head names
   (a listing length past 128 is refused as the listing, and a text length
   past 1024 as the text, before the length is checked);
2. another magic;
3. another version;
4. a reserved byte that is not zero;
5. stars outside 1 to 5;
6. a release of zero: a release pinned by its chunk root alone carries a
   package hash of zero, and a review of it would match every such
   release;
7. a time of 0, or in or after the year 2100, so the time stays a date a
   clock can read;
8. a listing id empty, longer than 128 bytes or outside its characters;
9. a text that is not UTF-8, is longer than 1024 bytes or holds a character
   section 2 excludes;
10. a signature that is not the key over the domain and the record.

The writer refuses the same fields before it signs, so no machine signs a
record another would refuse. A refused record is never stored, counted or
shown.
