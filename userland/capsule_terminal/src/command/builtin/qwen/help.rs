// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
//
// This program is free software: you can redistribute it and/or modify
// it under the terms of the GNU Affero General Public License as published by
// the Free Software Foundation, either version 3 of the License, or
// (at your option) any later version.
//
// This program is distributed in the hope that it will be useful,
// but WITHOUT ANY WARRANTY; without even the implied warranty of
// MERCHANTABILITY or FITNESS FOR A PARTICULAR PURPOSE. See the
// GNU Affero General Public License for more details.
//
// You should have received a copy of the GNU Affero General Public License
// along with this program. If not, see <https://www.gnu.org/licenses/>.

//! What `help qwen` says under its usage line.

/* The tiers, the models behind them, getting them, and the keys of a chat. */
pub const HELP: &[&[u8]] = &[
    b"  tiers, all offline, each model file verified by SHA-256; with none named,",
    b"  qwen runs the one chosen at setup or in Settings, else the default, said",
    b"    as it starts: qwen3-0.6b, the stick tier, when it fits, else the largest",
    b"    tier this machine's memory runs. The tiers:",
    b"    Qwen2.5: small 0.5B, medium 1.5B, large 3B, xlarge 7B, xxl 14B, max 32B",
    b"    Qwen3: qwen3-0.6b, qwen3-1.7b, qwen3-4b, qwen3-8b, qwen3-14b, qwen3-32b,",
    b"      qwen3-30b-a3b (MoE, 3B active, fast on a CPU)",
    b"    Qwen3.5 and Qwen3.6: qwen3.5-0.8b, qwen3.6-27b",
    b"    Vision: vl-2b, shown a PNG or JPEG: qwen vl-2b QUESTION < FILE (1 MiB at most)",
    b"    Coder: coder-1.5b, coder-7b, coder-14b, coder-32b",
    b"  a tier needs its file size plus up to 0.91 GB of memory to run; qwen tiers says",
    b"    how much each one needs, as qwen get and the Store hold a download to",
    b"  qwen tiers lists every tier, its download, the memory it needs, and if it is here;",
    b"  qwen get TIER... downloads tiers. Both work only on a system built with the",
    b"    signed model catalogue (the marketplace operator key), and fetch from the",
    "    NØNOS model repository when the build named one (NONOS_MODEL_MIRROR), else".as_bytes(),
    b"    from the Hugging Face files each pin names (the Qwen team's, or ggml-org's",
    b"    for Qwen3.5 and Qwen3.6). The kernel keeps a file only if",
    b"    its SHA-256 is the signed pin; Ctrl-C stops, and the next qwen get goes on",
    b"  a download goes over Tor, whatever network the browser uses, waited for",
    b"    while it starts; one past 1 GB is said with an estimate first, and",
    b"    qwen get --direct TIER downloads it direct: faster, but the mirror sees",
    b"    this machine's address. qwen3-0.6b, the stick tier, is imported from a",
    b"    release stick with no network when you open it there",
    "  an installed NØNOS keeps a tier on its disk; a live boot holds it in memory".as_bytes(),
    b"    for this session, gone at power off, so a tier must fit memory twice over",
    b"  otherwise, tools/nonos-qwen-tier.py puts a tier on the disk",
    b"  market uninstall linux.qwen-TIER takes a tier's model off this machine again",
    b"  the rest of the line is the first question; it is not kept in history",
    b"  the answer streams onto the screen as it is written",
    b"  Enter sends a line; Ctrl-D on an empty line ends the chat, Ctrl-C kills it",
    b"  in the chat, /reset starts over and /exit or /bye ends it",
    b"  qwen window [tier] opens the chat in its own desktop window instead;",
    b"    the prompt comes back at once, and the conversation stays in the window",
    b"  to ask a question that starts with window, get or tiers, name a tier first",
];
