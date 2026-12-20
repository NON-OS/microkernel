# tide_engine: gates M6 and M7

Mixture-of-experts layers read expert by expert, and fitted models that keep the most chosen experts in memory.

## Gate M6: mixtures of experts, read expert by expert

The layer of a mixture is read without its experts; the wave routes its rows,
then reads only the experts some row chose, while the next layer is read.
Routing follows llama.cpp for Qwen3: a softmax over every expert, the
most probable kept, their weights divided by their sum, each row experts
added in the order chosen. The proofs show a mixture layer equals its
experts added by hand, a batch equals its steps, and a streamed wave gives
the resident bits while reading only the routed experts.

Qwen3-30B-A3B Q4_K_M (`Qwen3-30B-A3B-Q4_K_M.gguf`, 18556685824 bytes, the
pinned SHA-256 `0d003f6662faee786ed5da3e31b29c978de5ae5d275c8794c606a7f3c01aa8f5`),
48 layers of 128 experts, 8 used, on the 15 GiB bench host (`tide-wave`):

| Sessions | Read per decode wave | Of the file | Peak memory |
|---|---|---|---|
| 1 | 1831 MiB | 10.3% | 1055 MiB |
| 8 | 2050 MiB | 11.6% | 1275 MiB |
| 32 | 2136 MiB | 12.1% | 1625 MiB |

The first 16 greedy tokens of "Write a C function that reverses a string
in place." in ChatML, streamed, are those of llama.cpp, token for token (its
AVX2 build, `--no-repack` so the weights stay in the mapped file).

DeepSeek-Coder-V2-Lite-Instruct Q4_K_M (`deepseek2`, 10364416768 bytes,
SHA-256 `603bd3f8...`, checked): 27 layers, the first dense, the rest 64
experts with 6 used beside 2 shared ones; attention through a 512-wide
latent with 192-wide keys of which 64 turn and 128-wide values; YaRN
stretching 4096 trained positions 40 times. Its own template prompt
("User: Write a C function that reverses a string in place.\n\nAssistant:"),
128 greedy tokens, streamed through the tide on the bench host: Tide gives
the tokens of llama.cpp, all 128, which both its attention paths agree on.
The proofs build a tiny model of the
same shape (YaRN past its trained length, a dense layer, routed and shared
experts) and show a batch equals its steps and a streamed wave the resident
bits, and that its routing scales the softmax weights without
renormalizing them.

## Gate M7: fitted models

A profile counts the experts the waves of a machine choose; the most chosen,
up to a memory budget, are kept in memory (`ExpertCache`), and a row that
chooses another reads it through the tide. A fitted model so made
computes exactly what the full model does, so it passes every sealed test
the full model passes; receipts name it by a digest of the full model and
the experts kept (`Fitted::digest`, `Engine::set_fitted`). The proofs show
it gives the bits of the full model while reading less.

Qwen3-30B-A3B, a profile of 8 sessions asking 16 greedy tokens each, a
budget of 4096 MiB, then 8 other sessions with other prompts (`tide-fit`,
bench host):

| | Experts in memory | Read per wave | Outputs |
|---|---|---|---|
| Full model | 0 | 3006 MiB | 5c6f2e20 |
| Fitted | 1403 of 6144, 3841 MiB | 1647 MiB | 5c6f2e20 |

Pruning experts outright is smaller still, and not exact, so it is
accepted only through sealed tests. A pruned model is a file of its own
(`Gguf::without_experts`: each layer router rows and expert rows for the
experts it keeps, the rest whole, written as a header and ranges copied
from the full file), with a digest of its own for receipts to name. The
proofs show a model keeping every expert gives the logits of the full model,
and one keeping some holds exactly those experts' bytes.

`tide-prune` profiles a workload, keeps the K of each layer most chosen
experts, and runs a sealed set of other requests on the full and the pruned
model: every test must give the full model tokens, or the pruned model
is refused. DeepSeek-Coder-V2-Lite (64 experts a layer, 6 used), chat
requests in its own template, 16 greedy tokens each, streamed on the bench
host:

| Kept | File | Profiled on | Sealed tests passed | Verdict |
|---|---|---|---|---|
| 32 of 64 | 5.59 GB of 10.36 | 8 requests | 7 of 8 (one parts at token 2) | refused |
| 48 of 64 | 7.98 GB | 8 requests | 7 of 8 (one parts at token 15) | refused |
| 56 of 64 | 9.17 GB | 16 requests | 10 of 16 | refused |

DeepSeek-V2 keeps the softmax weights without renormalizing them, so an
expert dropped from a token top six changes that token sum, and greedy
decoding follows. On this model the gate refuses every pruned form tried;
the fitted form above, which is exact, is the one that passes.
