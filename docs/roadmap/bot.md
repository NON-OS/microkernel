# The NØNOS bot

An agent loop that works on the repository of NØNOS itself and on the
repositories of the user, up to a green pull request. A person always merges. It is
off by default. Rows BOT1 to BOT20 in
[the release rows](../release/0.9.4/bot.md).

## Accounts and identity

- The user brings the account: a GitHub App they install, or their own
  machine account. NØNOS creates no account anywhere.
- Tokens are fine-grained, scoped to the named repositories with the least
  permissions a pull request needs, given an expiry, held only in the
  keyring, and revoked in one press from Settings.
- Commits are made under the pseudonym of the project with the GitHub noreply
  address and signed with a per-pseudonym SSH key, so they verify.
- A scrubber reads every commit, message and pull request text before it
  leaves and refuses any host name, path, user name, time zone or locale.

## The loop

```mermaid
%%{init: {'theme':'neutral','themeVariables':{'fontSize':'16px'}}}%%
flowchart LR
    find[Find work] --> claim[Claim]
    claim --> box[Work in a box]
    box --> prove[Prove locally]
    prove -->|green| pr[Open PR over Tor or Nym]
    pr --> ci[Fix own CI]
    ci --> review[Answer review]
    prove -->|not green| drop[Drop, record why]
```

1. Find: labelled issues, failing CI, fuzz crashes, slow benchmarks, proof
   holes.
2. Claim: a claim comment, so two machines never take the same item.
3. Work in a box holding only that worktree, with the agent rules of
   [agents.md](agents.md).
4. Prove: tests, the sealed tests, fuzz, benchmarks before and after, and
   the Lean build when proofs are touched.
5. Open the pull request over Tor or Nym with the numbers and the receipt.
6. Fix its own CI failures; answer review comments within one idle window.

## What it never does

- Push to a default branch or merge: refused by the client and by the
  scope of the token.
- Touch workflows, secrets or signing files.
- Run on battery or while the user is active.
- Hold more than 3 open pull requests in one repository.

A pull request that touches the trust path is labelled for security review.

## In the repositories of other people

It says it is an automated agent, follows the CONTRIBUTING of the repository and
any policy on AI contributions, and opens nothing where it is not wanted.

## The bar

On the repository of NØNOS itself, over 30 days: at least 60% of its pull requests
merged, zero reverts, every review answered within one idle window. Its
rights are proved in Lean: no route from its box to a default branch, a
secret or a signing file (F-19).
