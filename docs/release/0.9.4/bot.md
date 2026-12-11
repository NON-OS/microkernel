# 0.9.4 rows: the NØNOS bot and self-improvement

Roadmap: [bot.md](../../roadmap/bot.md),
[agents.md](../../roadmap/agents.md) (NØNOS improving itself).

## The bot

Off by default. It works on NØNOS repository and the repositories of the user, up to a green pull request; a person always merges.

| Row | Gate | Area | Status |
|---|---|---|---|
| BOT1 | off by default; enabling it is one explicit step, recorded | desktop | open |
| BOT2 | the account is the user (a GitHub App or their machine account); NØNOS creates none | desktop | open |
| BOT3 | fine-grained tokens with the least scopes, an expiry, revoked in one press; held only in the keyring | desktop | open |
| BOT4 | commits under the pseudonym of the project with the GitHub noreply address, signed with a per-pseudonym SSH key that verifies | desktop | open |
| BOT5 | a scrubber refuses any commit, message or PR text naming a host, path, user, time zone or locale; tested with planted leaks | desktop | open |
| BOT6 | finds work: labelled issues, failing CI, fuzz crashes, slow benchmarks, proof holes | engine | open |
| BOT7 | claims work so two machines never take the same item | engine | open |
| BOT8 | works in a box holding only that worktree (C5) | engine | open |
| BOT9 | proves the fix locally: tests, sealed tests, fuzz, benchmarks before and after, Lean | engine | open |
| BOT10 | opens the PR over Tor or Nym with the numbers and the receipt | desktop | open |
| BOT11 | fixes its own CI failures on its PR | engine | open |
| BOT12 | answers review comments within one idle window | engine | open |
| BOT13 | never pushes to a default branch and never merges: refused by the client and by the scope of the token | desktop | open |
| BOT14 | never touches workflows, secrets or signing files: refused, recorded | desktop | open |
| BOT15 | a PR on the trust path is labelled for security review | engine | open |
| BOT16 | runs only when idle and on mains power | engine | open |
| BOT17 | at most 3 open PRs per repository | engine | open |
| BOT18 | in the repositories of other people: says it is an automated agent, follows CONTRIBUTING and AI policies, opens nothing where not wanted | desktop | open |
| BOT19 | on the repository of NØNOS: at least 60% of its PRs merged, zero reverts, over 30 days | engine | open |
| BOT20 | the rights of the bot proved in Lean: no route from its box to a default branch, a secret or a signing file | kernel | open |

## Self-improvement

| Row | Gate | Area | Status |
|---|---|---|---|
| T24 | the speed lab improves kernels, drafters and model packs overnight; a weekly leaderboard | engine | open |
| S-1 | one night: tasks found from the measurements of the machine itself, a change proved and applied through the boot slots (S1) | engine | open |
| S-2 | a slower or non-booting change rolled back without help (S2) | engine | open |
| S-3 | a trust-path change never applied by the machine; offered as a patch (S3) | engine | open |
| S-4 | improvements reach NØNOS only through the bot PRs and a human merge, and machines only through signed self-update | release | open |
| S-5 | 30 nights: release rows closed by the machine and the benchmark trend, published (S4) | engine | open |
