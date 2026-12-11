# The Tide model set

The models agents run on, by role, each named by the file the data volume
keeps, its length and SHA-256 (the digest its Hugging Face LFS pointer
names). The volume keeps names under 49 bytes, so the Qwen2.5-Coder parts
drop the "-instruct" their upstream names carry
(`qwen2.5-coder-7b-instruct-q4_k_m-00001-of-00002.gguf` upstream); the
bytes and digests are upstream. Weights are
never in this tree. `open_model` names a model by this digest, and a role in
the task graph (`role <role> <model>`, `abi/task_graph.md`) by its tier name.

The Qwen files are the ones the signed personality already pins
(`userland/capsule_linux/src/linux/file/models/pinned_*.rs`); the digests
here are copied from those tables and must stay equal to them. The one
exception is coder-0.5b, Qwen Q4_K_M of Qwen2.5-Coder-0.5B, not
pinned by the personality: llama.cpp keeps most of its tensors in Q5_0
and Q8_0, since its rows are not whole 256-value blocks, so it is the
stock K_M mix the formats of the engine are booted on. The DeepSeek
files are not pinned by the personality yet: no first-party GGUF exists, so
they are third-party conversions of `deepseek-ai` weights, named with
their repository. Pinning them, which signs them into the catalogue the
model fetcher trusts, comes with the engine capsule.

## Planners

| Tier | File | Bytes | SHA-256 | Source |
|---|---|---|---|---|
| r1-qwen-7b | DeepSeek-R1-Distill-Qwen-7B-Q4_K_M.gguf | 4683073248 | 78272d8d32084548bd450394a560eb2d70de8232ab96a725769b1f9171235c1c | unsloth/DeepSeek-R1-Distill-Qwen-7B-GGUF |
| r1-qwen-14b | DeepSeek-R1-Distill-Qwen-14B-Q4_K_M.gguf | 8988109984 | 67a7933cf2ad596a393c8e13b30bc4da2d50b283e250b78554aed18817eca31c | unsloth/DeepSeek-R1-Distill-Qwen-14B-GGUF |
| r1-qwen-32b | DeepSeek-R1-Distill-Qwen-32B-Q4_K_M.gguf | 19851335584 | ca171ca03554ee20cf67ad6b540610ae7eabb95af00c0abd36bb73542e140fb5 | unsloth/DeepSeek-R1-Distill-Qwen-32B-GGUF |
| r1-llama-70b | DeepSeek-R1-Distill-Llama-70B-Q4_K_M.gguf | 42520396448 | 952ff479c48ac3ece81fb6d9a5a03bfeac215e6caac780fbe91ff8cb0e05bcf3 | unsloth/DeepSeek-R1-Distill-Llama-70B-GGUF |

The 70B planner is larger than the memory of a 16 GB machine and runs only
through the waves of Tide.

## Coders

| Tier | File | Bytes | SHA-256 | Source |
|---|---|---|---|---|
| coder-1.5b | qwen2.5-coder-1.5b-instruct-q4_k_m.gguf | 1117320768 | cc324af070c2ecbfd324a30884d2f951a7ff756aba85cb811a6ec436933bb046 | Qwen/Qwen2.5-Coder-1.5B-Instruct-GGUF |
| coder-7b | qwen2.5-coder-7b-q4_k_m-00001-of-00002.gguf | 3993201376 | 89f120544682078148c5a86117de9af3a65c339111262f2d3ff01d80d48b14be | Qwen/Qwen2.5-Coder-7B-Instruct-GGUF |
| | qwen2.5-coder-7b-q4_k_m-00002-of-00002.gguf | 689872288 | 0183b3c850cfa96c31082c3af0123115300d3f62798c4448fa8f57bd0eac05e0 | |
| coder-14b | qwen2.5-coder-14b-q4_k_m-00001-of-00002.gguf | 8000444480 | 310a553a856d7b238c05ed1b0cb877c4dca5b65c2286324854a1397149a00af2 | Qwen/Qwen2.5-Coder-14B-Instruct-GGUF |
| | qwen2.5-coder-14b-q4_k_m-00002-of-00002.gguf | 987665920 | 7a52538b39090d99ce93b1b05a406b805427171f890dbef8684c57fb28b2d96a | |
| coder-32b | qwen2.5-coder-32b-q4_k_m-00001-of-00003.gguf | 7990120512 | 0a9145d25318b7584094e77044cc256bc9f1374c8f168a3812119242b456f69b | Qwen/Qwen2.5-Coder-32B-Instruct-GGUF |
| | qwen2.5-coder-32b-q4_k_m-00002-of-00003.gguf | 7943826304 | de1e27aa436e0856582eed095418fd3db8538b0d5d6e71b6362208b3a7f6d16f | |
| | qwen2.5-coder-32b-q4_k_m-00003-of-00003.gguf | 3917389312 | 4d893bec57ae6b2c898c0f2f0f9804a5d855dc7091255b76f3671cb8787919fe | |
| coder-v2-lite | DeepSeek-Coder-V2-Lite-Instruct-Q4_K_M.gguf | 10364416768 | 603bd3f8a0281d16571da7c08bd661ee17ff0d1be6fcbd1b42242da257ef0bb8 | bartowski/DeepSeek-Coder-V2-Lite-Instruct-GGUF |
| coder-0.5b | qwen2.5-coder-0.5b-q4_k_m.gguf | 491400064 | 1d9614638d18024d0fbb36575a15f1302a3adf044df10345688ec4f6e1c4ff32 | Qwen/Qwen2.5-Coder-0.5B-Instruct-GGUF |

DeepSeek-Coder-V2-Lite is the `deepseek2` architecture: latent attention,
YaRN stretched rotary, and 64 experts, 6 used, beside 2 shared ones. The
engine runs it (README, gate M6), and its file keeps fourteen tensors as
Q5_0, which every class reads.

## Reviewers and testers

| Tier | File | Bytes | SHA-256 | Source |
|---|---|---|---|---|
| qwen3-4b | Qwen3-4B-Q4_K_M.gguf | 2497280256 | 7485fe6f11af29433bc51cab58009521f205840f5b4ae3a32fa7f92e8534fdf5 | Qwen/Qwen3-4B-GGUF |
| qwen3-8b | Qwen3-8B-Q4_K_M.gguf | 5027783488 | d98cdcbd03e17ce47681435b5150e34c1417f50b5c0019dd560e4882c5745785 | Qwen/Qwen3-8B-GGUF |
| qwen3-30b-a3b | Qwen3-30B-A3B-Q4_K_M.gguf | 18556685824 | 0d003f6662faee786ed5da3e31b29c978de5ae5d275c8794c606a7f3c01aa8f5 | Qwen/Qwen3-30B-A3B-GGUF |

## Provers

| Tier | File | Bytes | SHA-256 | Source |
|---|---|---|---|---|
| prover-7b | DeepSeek-Prover-V2-7B-Q4_K_M.gguf | 4223362304 | 1f6039c37ea4197436b3f4fa707afbb83a285c9173a60583e5df063ba432b2d9 | unsloth/DeepSeek-Prover-V2-7B-GGUF |

DeepSeek-Prover-V2-7B writes Lean 4 proofs. It is the `llama`
architecture with DeepSeek byte-level tokenizer (`deepseek-llm`), which
the engine runs: its first 64 greedy tokens on a Lean goal equal
those of llama.cpp, with and without flash attention. Its fallback is the
qwen3-8b reviewer above. Like the other DeepSeek files it is a third-party
conversion of `deepseek-ai` weights, and the personality does not pin it
yet.

## Drafts

Always resident, they propose tokens the wave then checks.

| Tier | File | Bytes | SHA-256 | Source |
|---|---|---|---|---|
| qwen3-0.6b | Qwen3-0.6B-Q8_0.gguf | 639446688 | 9465e63a22add5354d9bb4b99e90117043c7124007664907259bd16d043bb031 | Qwen/Qwen3-0.6B-GGUF |
| qwen3-1.7b | Qwen3-1.7B-Q8_0.gguf | 1834426016 | 061b54daade076b5d3362dac252678d17da8c68f07560be70818cace6590cb1a | Qwen/Qwen3-1.7B-GGUF |

The coders' draft is coder-0.5b (in the coders' table above): it shares
Qwen2.5-Coder vocabulary id for id, and the 16 GB class holds it
(`abi/engine.toml`, role `draft`) to propose for coder-32b. A draft must
share the vocabulary of its target: the Qwen3 drafts serve the
Qwen3 reviewers and, since Qwen2.5 and the R1 Qwen distillations share the
The ids of Qwen2 tokenizer for ordinary text, are checked against each target
vocabulary before a session pairs them.
