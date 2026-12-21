# 0.9.4 rows: the AI records

Part of [the AI computer rows](ai.md). Roadmap: [tide.md](../../roadmap/tide.md).

Each published beside llama.cpp on the same machine, with a recorded run and
a receipt re-checkable byte for byte (R7). Rows R1-R10 are in
[tide.md](../../roadmap/tide.md); renting a machine for one is approved
before it runs.

| Row | Gate | Area | Status |
|---|---|---|---|
| B-R4 | R4: 70B for 32 agents on 16 GB (10 tokens per second aggregate), 8 agents on 8 GB. Built as the R4 pass of the gate ([`userland/capsule_tide/src/gate_r4.rs:40`](../../../userland/capsule_tide/src/gate_r4.rs#L40 "run")). Open: a run that reaches its gate line; the table below is filled only from the output of one | engine | built |
| B-R2 | R2: DeepSeek 671B on 16 GB, 2 tokens per second. Tide reads DeepSeek-V3 shaped files (sigmoid routing, low-rank query, split latent computed absorbed, `_mla` keys, IQ4_NL; [`userland/tide_engine/src/model/config_read.rs:61`](../../../userland/tide_engine/src/model/config_read.rs#L61 "mla"), [`userland/tide_engine/src/quant/iq4_nl.rs:26`](../../../userland/tide_engine/src/quant/iq4_nl.rs#L26 "BLOCK")) and answered on Moonlight-16B-A3B, one of that shape, on the host ([measured.md](../../userland/tide/measured.md)); the record run is open | engine | open |
| B-R1 | R1: a 1T mixture-of-experts model on 16 GB, 1 token per second. Tide reads DeepSeek-V3 shaped files (sigmoid routing, low-rank query, split latent computed absorbed, `_mla` keys, IQ4_NL; [`userland/tide_engine/src/model/config_read.rs:61`](../../../userland/tide_engine/src/model/config_read.rs#L61 "mla"), [`userland/tide_engine/src/quant/iq4_nl.rs:26`](../../../userland/tide_engine/src/quant/iq4_nl.rs#L26 "BLOCK")) and answered on Moonlight-16B-A3B, one of that shape, on the host ([measured.md](../../userland/tide/measured.md)); the record run is open | engine | open |
| B-R3 | R3: 405B dense serving 64 agents | engine | open |
| B-R8 | R8: a 30B MoE on 8 GB faster than llama.cpp with 32 GB. Run as `--r8` in [0.9.4-tide-ladder.md](../0.9.4-tide-ladder.md): Qwen3-30B-A3B streamed with its pinned fit in an 8 GB KVM guest, llama.cpp on the same file in a 32 GB KVM guest (`nonos-llama-guest.py --record r8`, [`tools/nonos_tide_ladder/guest_main.py:43`](../../../tools/nonos_tide_ladder/guest_main.py#L43 "add_argument")), both reading the model with O_DIRECT. Open: the run, its numbers and receipt | engine | open |

The evidence of B-R4, from the run that reaches its gate, both sides in a
16 GB KVM guest with the model read past the host page cache
(`cache=none`, O_DIRECT):

| Field | Value |
|---|---|
| Commit | pending |
| Image sha256 | pending |
| Machine | pending (CPU model, cores, RAM, drive) |
| NONOS command | `python3 tools/nonos-tide-ladder.py --image <image> --models <dir> --smp 8 --r4 --out target/tide-ladder-r4` |
| NONOS result | pending: r4.md 32-agent tokens/s together, the single session tok/s, `[TIDE-R4]` read rate, the heap line |
| llama.cpp command | `nix build .#llama-guest -o target/llama-guest && python3 tools/nonos-llama-guest.py --guest target/llama-guest --models <dir> --smp 8 --reps 1 --out target/tide-ladder-r4` |
| llama.cpp result | pending: r4-llama-guest.md pp512, tg128, and -npl 1,32 |
| Logs | pending: `16g-r4/serial.log`, `16g-r4/llama-guest.log` |
| Receipt | pending |
