# tide_engine: gates M8 and M9

Sessions that sleep to a vault and wake intact, and the lane that serves an interactive chat beside the waves.

## Gate M8: agents as processes

A session that is not riding the waves can sleep: its cache is written to
a vault (a file per session on a host, a kernel object on the drive in
NONOS) with a SHA-256 over every byte, its memory is given back, and it
wakes with every byte as it was. `make_room` puts idle sessions to sleep,
the longest idle first, until the caches in memory fit a budget;
`wake_busy` wakes those given work. The proofs show a session that sleeps
mid-request, at any width and on a shared prefix, makes the tokens and
receipt it would have made awake, holds no cache while asleep, rides no
wave, and that a cut or changed image is refused.

Qwen3-0.6B resident, 1024 agents on a shared prefix at the 4-bit width,
each asking its own question for 8 tokens, 32 riding a wave, the caches
kept to what the agents of one wave need (`tide-agents`, bench host, vault on
the container disk):

| | |
|---|---|
| Agents alive | 1024 |
| Tokens made | 8072 |
| Caches in memory | 18.8 MiB at the end, 37.9 MiB at most |
| Caches in the vault | 565.0 MiB, 962 agents asleep |
| Waking 31 agents | 4.19 ms each |
| Peak resident memory | 1424 MiB, the 610 MiB model included |

Memory holds the agents riding a wave, not the agents alive: a thousand
agents cost the memory of the 32 at work.

## Gate M9: a chat beside the agents

Interactive sessions ride their own lane: a wave leaves them alone, and
the host runs the lane (`Engine::step_interactive`) from a hook the
resident runner calls after each layer and the tide after each unit, so a
chat never waits for a whole wave. A wave can also cap its rows
(`set_rows_per_wave`), writing a long prompt over several waves so no
layer runs long. A wave gives at most `WAVE_LOGITS` rows of logits, and the
working memory of a wave of its rows, bounded from the dimensions of the
model (`wave_bytes`), is held from the open of the model on (`hold_wave`),
so the caches of sessions never take it. The proofs show the lane makes the tokens a wave session
would, and that any row cap, with or without a draft, changes no receipt.

The host decides how much of the time the lane takes: after each layer
or unit, `tide-chat` runs chat tokens until the lane has used a SHARE of
the time since it last ran: a chat on Qwen3-0.6B beside 32 agents, the
agents' model resident or streamed through the tide. This page gives no
lane timing, which is the scheduler to set. NONOS, which owns the scheduler, can give the lane a
core of its own.
