# nonos-agent-learn

A LoRA adapter trained, offline, on the verified examples the runs of the forge gave: each the
conversation a coder was given and the answer that merged green. The loss is on the answer
alone; the order is shuffled from a fixed seed, so a run repeats.

```sh
forge examples <runs> examples.jsonl                # only examples a replayed log vouches for
python3 tools/nonos-agent-learn.py --examples examples.jsonl \
    --base <the coder Hugging Face folder> --out adapter
python3 <llama.cpp>/convert_lora_to_gguf.py --base <that folder> --outfile adapter.gguf adapter
```

The adapter is laid over the model by naming it third on the model line of the forge
`--models` file. It needs PyTorch, transformers and peft; it runs on the processor.
