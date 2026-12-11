# Tide: measured changes

Changes to the speed of the engine are kept only when interleaved runs show
them winning; each below was bit-exact unless it says otherwise. The
design they change is in [design.md](design.md).

## Kept

- **Q4_K scales and minimums four bytes at a time.** `q4_k::scales_mins`
  unpacks the twelve bytes as three 32-bit words, masks keeping each
  the bits of the byte to itself, in place of sixteen byte steps with branches;
  integers, so the bits of every class are as before (checked against the
  byte rule for every byte value in every place). tg128 on the VNNI
  class, 4 threads, six pairs: 18.71 to 19.22 tok/s (+2.7%, four
  faster), llama.cpp no-AMX build at 20.7-21.4 in the same loop.

- **Q4_K multipliers widened by F16C when decoding.** The AVX-512 row
  kernel takes the two f16 multipliers of each block from one `vcvtph2ps` in
  place of the software `f16_to_f32`, twice a block. Widening f16 is
  exact; F16C quiets a signalling NaN that the software keeps, but the
  first multiply quiets it on both ways, so the output of every class is the
  scalar class for all 65,536 f16 patterns in either place. tg128 on
  the VNNI class, 4 threads, six pairs: 21.38 to 22.75 tok/s (+6.4%,
  five faster), llama.cpp no-AMX build at 22.17 on average in the
  same loop.

- **The Q6_K multiplier widened by F16C when decoding.** The same for
  the AVX-512 Q6_K row kernel one multiplier a block, checked for all
  65,536 f16 patterns: tg128 on the VNNI class, six pairs, 22.74 to
  23.13 tok/s (+1.7%, five faster), llama.cpp no-AMX build at 21.82 on
  average in the same loop.

- **The AVX2 row kernels' multipliers by F16C.** The same widening,
  now shared by the AVX2 and AVX-512 row kernels (`x86_f16`, through the
  fold macros), checked for all 65,536 f16 patterns on every class:
  tg128 on the AVX2 class, six pairs, 16.59 to 19.77 tok/s (+19%, six
  faster), llama.cpp built for AVX2 alone at 19.04 on average in the
  same loop; the VNNI class unchanged (22.81 and 23.07).

- **Decoding tasks of 64 rows.** A decoding matmul hands out 64 weight
  rows a task in place of 16. The row kernels prefetch 12 blocks ahead
  within a task run of rows, so the first blocks of each task arrive cold;
  four times fewer tasks, four times fewer cold starts. The same row
  kernels in the same order, so the bits are unchanged. tg128, 4
  threads: VNNI 21.76 to 24.82 tok/s over six pairs (+14%, six faster),
  AMX 22.41 to 26.10 and AVX2 20.04 to 23.18 over three (+16% each,
  every pair faster); llama.cpp in the same loop at 22.31 (no-AMX
  build), 17.77 (AMX build) and 21.95 (AVX2 build).

- **The tile store columns without a closure.** `x86_out`
  activation-order store built each column with `rows.map(|r| r[j])`; the
  closure did not inherit the target features of the function and ran out of
  line, so the store took 10.5% of pp2048. A plain loop moves the same
  values: 3.0%. pp2048 on the VNNI class, six pairs, 120.1 to 129.3
  tok/s (+7.6%, six faster), llama.cpp no-AMX build at 127.7 on
  average in the same loop; pp512, three pairs, 138.8 to 154.7 (+11%),
  llama at 134.6.

- **AVX2 batched Q4_K eight activations at a time.** Each block
  integer sums for eight activations reduced into one register by an
  `hadd` tree (exact), the minimums' sums by one `vpmaddwd` in place of a
  scalar loop, and the eight block terms folded side by side, lane i doing
  activation i `q4_k_step`. pp512 on the AVX2 class, three pairs, 62.9
  to 69.3 tok/s (+10%, three faster); llama.cpp built for AVX2 alone at
  108.4 in the same loop, so the prefill of the class is still 0.64x.

- **An AVX2 tile pass for Q4_K.** Eight rows a register, row r four
  values of a step in 32-bit lane r, met by four activations at a time
  with the four values of each one broadcast: the eight steps add of a sub-block in
  i16 and one `vpmaddwd` scales them, where the batched kernel spent one
  `vpmaddwd` and one add for every `vpmaddubsw`; lane r folds row r
  block term in `q4_k_step` order. pp512 on the AVX2 class, three
  pairs, 57.8 to 65.4 tok/s (+13%, three faster), llama.cpp built for
  AVX2 alone at 90.2 in the same loop (0.73x). One activation a weight
  load was slower (47.5).
  The tile entry first handed its row-by-row kinds (Q6_K, Q8_0) the whole
  batch, out of L1; thirty-two activations at a time, as the matmul does
  for untiled classes, took pp512 from 68.4 to 92.8 tok/s (+36%, three
  faster) against llama 102.7 (0.90x).
- **Q6_K in AVX2 tile pass.** Eight rows a register as for Q4_K, each
  value plus 32 as an unsigned byte, two steps added in i16 (at most
  32,256) before one `vpmaddwd` by the sixteen values' scale; the 32 the
  values carry comes back out of the group sums by one `vpmaddwd` a
  scale pair. A single activation keeps the row kernel, since the tile
  would spend each load on three empty activations (decode fell 1.5%
  until it did). pp512, three pairs, 93.6 to 102.7 tok/s (three
  faster) against the AVX2 build of llama.cpp at 101.3 in the same loop
  (1.01x); a second set on the final build 84.5 against 79.9 (1.06x,
  three of three). pp2048, two pairs, 73.6 to 78.5 against 85.8 (0.91x).
- **Paired queries in AVX2 attention.** Two queries that reach the
  same keys share each key and value load, as on AVX-512, at half the
  width so their sums fit sixteen registers: a score block takes its
  eight keys four at a time and the weighing 32 outputs at a time, every
  sum in the same order. pp2048 on the AVX2 class, three pairs, 76.3 to
  80.0 tok/s (three faster) against the AVX2 build of llama.cpp at 86.6
  (0.92x); the VNNI class at pp1024 moved 147.9 to 153.5 (two of two).
- **AVX2 tiles straight into the activation-major result.** A
  register of the tile pass is eight weight rows of one activation, so
  it goes into the row of that activation as one run and the turn after the
  matmul goes, as on the VNNI and AMX classes. AVX2 class, three pairs
  each: pp2048 78.6 to 81.4 tok/s against the AVX2 build of llama.cpp at 85.2
  (0.96x), pp512 95.4 to 97.8 against 90.6 (1.08x), all six faster.
- **Each packed group against all of the rows of a task in AVX2 Q4_K
  tiles.** Past L2 the packed batch is 18 MB for the FFN down matrix,
  and each eight rows streamed all of it; now a task packs its rows'
  blocks first and each sixteen-activation group (143 KB there) meets
  every one of them while it is in L2, its four quads back to back on
  each block. pp2048 on the AVX2 class, three pairs, 84.9 to 93.1 tok/s
  (three faster); against the AVX2 build of llama.cpp, three more, 89.4
  against 84.3 (1.06x). pp512 103.6 to 107.7 (two of three faster);
  decode unchanged.
- **Attention bounds checked once a call.** A third of the paired
  the samples of score kernel were outside its multiply-adds, most of them the
  bounds checks of eight key rows at every step; one assertion up front
  now covers the loads of the paired scores and weighing on AVX-512 and
  AVX2. pp2048, three pairs each: the AMX class 168.7 to 182.6 tok/s,
  AVX2 97.7 to 100.9 (two of three faster). Against llama.cpp native
  AMX build, three more: 172.5 against 188.2 (0.92x, from 0.86x).
  Fused multiply-adds in the same kernels, measured first, bought
  nothing (170.5 to 174.3, within noise), so the bits stay.
- **Activations quantized to Q8_K on AVX2.** The x86 classes make the
  K-quants' activations eight values a register, by the scalar code
  operations, a block with a NaN, an infinity or an overflowing scale
  left to the scalar code; the bits of every class are checked against it
  (`quantize_classes`). Its profile share on the AMX class fell from 5.1%
  to 2.2%. pp2048, nine pairs: AMX 172.3 to 175.3 tok/s (seven faster),
  AVX2 97.6 to 97.3 (flat).
- **Fused multiply-adds in attention, on every class.** The attention
  numeric contract changes: each step of `dot8` eight running sums and
  each key term of the weighing is one fused multiply-add, on every
  class at the same points in the same order (`kernels::fused`: FMADD on
  AArch64, FMLA in NEON, VFMADD on x86, and the software of libm `fmaf`
  elsewhere, held to an exact reference in `fused_fma`). Set aside
  earlier because it bought nothing (below); with the bounds checks gone
  from the paired kernels (above) their loops are bound by floating-point
  issue, which the fusing halves. pp2048, three pairs each: AMX 183.6 to
  186.2 tok/s, VNNI 146.6 to 147.2, AVX2 106.6 to 107.5. A throwaway
  AVX-512-only build measured 173.2 to 180.9 the same way. The scalar
  reference pays for its software `fmaf`: at 128 tokens, three pairs,
  prefill 8.97 to 8.40 tok/s (-6%) and decode 6.02 to 5.74 (-5%). Logits
  change in their last bits; the greedy tokens of the check prompt do not.
- **512-bit weighing on the AVX-512 classes.** The paired weighing takes
  sixteen outputs a register, each output still its own sum in key
  order. pp2048, three pairs each: AMX 180.5 to 192.6 tok/s, VNNI 134.7
  to 140.4, all six faster; against the native AMX of llama.cpp build, three
  more, 187.0 against 196.8 (0.95x, from 0.92x).

## Set aside

Each was bit-exact and measured in interleaved pairs at pp2048 on an
x86-64 KVM guest with AVX-512 VNNI, 4 threads, against the code before
it; none won, so none is in the engine.

- **Q4_K sums eight rows at a time.** Eight rows against two groups,
  each sub-block scaled sums added into the tile in memory, saves
  activation loads but adds a read and a write of the tile per
  sub-block: `tide-kernels` Q4_K fell from about 127 to 108-112 G
  products/s, and pp2048 from 122.1 to 116.4 tok/s (one pair of three
  faster). The register-held four rows by two groups stays.
- **Fused multiply-add in attention.** The two-query scores and value
  weighing on `vfmadd` left their profile shares unchanged (10.0% and
  9.4%) and pp2048 at 137.2 against 136.5 tok/s: attention was then
  bound by its bounds checks, not by floating-point issue. Adopted later,
  once those were gone (above).
- **512-bit attention.** Two keys to a register in the scores and
  sixteen outputs a lane group in the weighing: shares 10% to 10% and
  9.2% to 8.0%, pp2048 within noise.
- **Skipping the zeroing of reused buffers.** The most an engine-held
  buffer stash could save, measured by not zeroing at all: pp2048 126.5
  to 129.9 tok/s (two pairs of three), pp512 149.6 to 146.3; within the
  spread, so no stash.
- **Reshaping attention.** Where the time of the attention goes, by elimination
  on a guest without hardware counters: the footprint of the score matrix is
  not it (4, 8 and 16 rows a task, about 190, 380 and 770 KB of scores:
  the two-query scores stay at 11.4, 11.2 and 11.0% of pp2048 and the
  value weighing at 10.0, 9.9 and 10.5%), nor the decoding of keys and
  values (about 1.3%). The compiled scores loop is tight: per key one
  load, one address add and two multiplies and adds, about 58 µops for
  every 32 floating-point operations. On this core one thread issues
  about 58 G lane operations a second on 256-bit registers and about 74
  on 512-bit ones, each 512-bit operation about 1.6 times as slow, which
  is why wider registers and fused multiply-add moved nothing. A
  flash-style tile would save memory round trips, not operations, and
  its running softmax changes the order of the sums and so every class
  bits. Attention runs near the issue rate for its operation count: a
  later attempt has to start from fewer operations and keep the bits.
- **AMX Q6_K with every tile per pair of groups.** The restructure that
  gave AMX Q4_K 9.8% made Q6_K slower: pp2048 on the AMX class 143.5 to
  132.9 tok/s (no pair of three faster), so AMX Q6_K keeps taking a tile
  at a time.
- **No zero hi tile in VNNI fold.** VNNI K-quant sums pass the AMX
  fold a hi tile of zeros, so each row loads, shifts and adds nothing;
  skipping that keeps the bits. Removing the whole Q4_K fold bounds the
  gain at 6.7% (116.9 to 124.7 tok/s), but skipping the zero tile gave
  pp2048 122.4 to 123.4 over six pairs (four faster): within the spread.
  Written with a closure the loads lost their target features and it
  was 7% slower, a trap for later folds.
- **Four Q4_K rows at a time when decoding.** Four rows against the one
  activation, their weights read as four streams and their block terms
  folded side by side in a 128-bit register (bit for bit the row
  kernel): tg128 fell from about 20 to 15-16 tok/s on the VNNI and
  AMX classes, three pairs each, with and without closures. The row
  kernel prefetches 0x700 bytes ahead of the row it reads; four rows
  864 bytes apart put that inside rows already being read, so the
  prefetch no longer runs ahead. Prefetching the next four rows' block
  in its place narrowed the loss but kept it: VNNI 18.78 to 17.58 and
  AMX 18.73 to 17.10 tok/s, no pair of six faster. One row at a time
  stays, for Q6_K too.
- **The queries, keys and values (and the gate and up) in one hand-out
  when decoding.** Every row of the three (or two) tensors in one pool
  job, cutting the workers' meetings from 7 to 4 a layer, bit for bit
  the same rows: tg128 on the VNNI class, 4 threads, six pairs, 18.62
  to 17.99 tok/s (one pair faster), with llama.cpp no-AMX build at
  20.4-21.8 in the same loop. The job went through `pool::each`, one
  item a hand-out and its lists built per call; a later attempt should
  hand out sixteen-row slices as `multiply` does. This guest allows 4
  threads, so the case for many threads is untested here.
- **AVX2 batched Q6_K eight activations at a time.** The Q4_K batch
  the treatment of the kernel (an `hadd` tree for the integer sums, one
  `vpmaddwd` for the offset, the fold lane by lane, the multiplier by
  F16C), bit for bit the same: pp512 on the AVX2 class, three pairs,
  68.5 to 68.8 tok/s (two faster), llama.cpp built for AVX2 alone at
  100.8 in the same loop. Q6_K is about 11% of the prefill of the class, too
  little for its fold to show.
- **Eight activations a weight load in AVX2 tile pass.** The Q4_K
  the sums of the tile for eight activations at a time instead of four halve the
  weight loads but hold sixteen accumulators, more than the sixteen
  registers leave room for: pp512, three pairs, 87.8 to 85.2 tok/s
  against the AVX2 build of llama.cpp at 92.5.
- **Prefetching AVX2 activation-major stores.** A write prefetch of
  each output line before the sums, as the VNNI store does: pp2048, six
  pairs, 83.3 to 83.7 tok/s (four faster), within noise.
- **A packed group quads back to back alone.** The four quads of a
  sixteen-activation group on each block in turn, each eight rows still
  streaming the whole batch: pp2048, six pairs, 82.6 to 82.6 tok/s. The
  win came with the group held across all of the rows of a task (above).
- **Each packed group against all of the rows of a task in AVX2 Q6_K
  tiles.** The Q4_K reorder above applied to Q6_K: pp2048, six pairs,
  98.8 to 99.6 tok/s (three faster), within noise; Q6_K is about a tenth
  of the prefill of the class.
- **Plain loops for the closures around tile loads.** The AMX fold
  quad loads, the AMX tile sums' rows and the VNNI Q4_K sums' group
  loads built their arrays through closures; plain loops in their place
  measured pp2048, three pairs each, AMX 166.9 to 164.8 and VNNI 139.0
  to 136.1 tok/s: the compiler already inlined these.
- **Two keys a 512-bit register in the paired scores.** Key k in the low
  half and k + 4 in the high, each half the eight running sums of its key in
  order: the insert that pairs the keys costs more than the halved
  multiply-adds save. AMX pp2048, three pairs, 190.2 to 184.9 tok/s.
