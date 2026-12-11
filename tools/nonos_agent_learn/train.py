# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
#
# This program is free software: you can redistribute it and/or modify
# it under the terms of the GNU Affero General Public License as published by
# the Free Software Foundation, either version 3 of the License, or
# (at your option) any later version.
#
# This program is distributed in the hope that it will be useful,
# but WITHOUT ANY WARRANTY; without even the implied warranty of
# MERCHANTABILITY or FITNESS FOR A PARTICULAR PURPOSE. See the
# GNU Affero General Public License for more details.
#
# You should have received a copy of the GNU Affero General Public License
# along with this program. If not, see <https://www.gnu.org/licenses/>.

"""The training: LoRA on the attention projections, one example a step,
the order shuffled each epoch from a fixed seed so a run can be repeated."""

import random

import torch
from peft import LoraConfig, get_peft_model
from transformers import AutoModelForCausalLM, AutoTokenizer

from .examples import encode, load

TARGETS = ["q_proj", "k_proj", "v_proj", "o_proj"]


def train(examples, base, out, epochs, rank, lr, max_len, seed):
    """Trains and writes the adapter to out; yields a line per epoch."""
    random.seed(seed)
    torch.manual_seed(seed)
    tokenizer = AutoTokenizer.from_pretrained(base)
    model = AutoModelForCausalLM.from_pretrained(base, torch_dtype=torch.float32)
    model.gradient_checkpointing_enable()
    model.enable_input_require_grads()
    config = LoraConfig(r=rank, lora_alpha=2 * rank, lora_dropout=0.05, target_modules=TARGETS, task_type="CAUSAL_LM")
    model = get_peft_model(model, config)
    data = [e for e in (encode(tokenizer, m, max_len) for m in load(examples)) if e is not None]
    if not data:
        raise SystemExit("no example fits; nothing to train on")
    yield f"{len(data)} examples, {sum(p.numel() for p in model.parameters() if p.requires_grad)} trained weights"
    optimizer = torch.optim.AdamW((p for p in model.parameters() if p.requires_grad), lr=lr)
    model.train()
    for epoch in range(epochs):
        random.shuffle(data)
        total = 0.0
        for ids, labels in data:
            loss = model(input_ids=torch.tensor([ids]), labels=torch.tensor([labels])).loss
            loss.backward()
            optimizer.step()
            optimizer.zero_grad()
            total += loss.item()
        yield f"epoch {epoch + 1}: mean loss {total / len(data):.4f}"
    model.save_pretrained(out)
    yield f"adapter written to {out}"
