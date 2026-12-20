# The Lean specification corpus

The corpus expresses each trusted-path invariant as an admissible theorem
(Definition 1). A representative selection is stated formally; each is a theorem
in the named module, verified with $\mathrm{Ax}(T) \subseteq \mathcal{S}$.

## Capability delegation

Capabilities are single bits of an authority word. For words $x, m \in
\mathbb{N}$ define the *submask* relation $x \sqsubseteq m \iff \forall i,\;
\mathrm{testBit}(x,i) \Rightarrow \mathrm{testBit}(m,i)$, and grant
$\mathrm{add}(b, c) = b \lor 2^{c}$.

**Theorem 2 (Delegation confinement; `CapMask.subset_no_extra`).**
For all masks $\mathit{child}, \mathit{parent}$ and every capability index $c$,
$$
  \mathit{child} \sqsubseteq \mathit{parent} \;\wedge\;
  \neg\,\mathrm{has}(\mathit{parent}, c)
  \;\Longrightarrow\; \neg\,\mathrm{has}(\mathit{child}, c).
$$
A delegated authority never carries a capability its grantor lacks; combined
with transitivity of $\sqsubseteq$ (`subset_trans`), authority only ever narrows
along a delegation chain.

**Theorem 3 (Grant is monotone and non-aliasing; `CapMask.has_add_other`,
`add_monotone`).** For $c \neq d$, $\mathrm{has}(\mathrm{add}(b,d), c) =
\mathrm{has}(b, c)$, and $\mathrm{has}(b,d) \Rightarrow
\mathrm{has}(\mathrm{add}(b,c), d)$: granting one capability neither adds nor
removes any other, and never revokes.

## The user/kernel boundary

Let $U = \texttt{0x7FFF\_FFFF\_FFFF}$ be the canonical user ceiling and
$M = 2^{26}$ the maximum copy length. The range check $\mathrm{check}(a, \ell)$
mirrors `src/usercopy/policy.rs` and returns a page span or an error.

**Theorem 4 (Boundary confinement; `UserCopy.accepted_within_user`,
`accepted_nonzero_addr`, `accepted_aligned`).** If $\mathrm{check}(a, \ell)$
accepts with span $[s, e]$ (page bases), then $a \neq 0$, $s \equiv e \equiv 0
\pmod P$, and $e \le U$. Consequently every address the copy will touch lies
strictly inside user space: it can reach neither the null page below nor kernel
memory above.

## Anti-rollback, and a concrete refinement

Let a monotone floor $f \in \mathbb{N}$ record the minimum admissible version.

**Theorem 5 (No rollback; `AntiRollback.no_rollback_after_boot`).** Once a
version $v$ is accepted (so $v \neq 0$ and $v \ge f$) and the floor is raised to
$\max(f, v)$, every strictly smaller version $w < v$ is thereafter refused; the
floor never decreases over any trace (`floor_never_decreases_over_any_trace`).

The abstract statement is connected to the executable branch structure by a
refinement.

**Theorem 6 (Concrete refinement; `AntiRollbackState.refines_abstract`).** Let
$\mathrm{check}_{\mathrm{c}}$ be the four-branch `check_kernel_version` of the
bootloader, with its trust gating (uninitialized-and-no-TPM refuses all;
version zero refused). For an initialized state,
$$
  \mathrm{check}_{\mathrm{c}}(s, v) = \mathsf{ok}
  \;\Longleftrightarrow\;
  \mathrm{Accepts}(\pi(s), v),
$$
where $\pi$ projects the concrete state onto the abstract floor and
$\mathrm{Accepts}$ is the abstract predicate of Theorem 5. Thus the abstract
no-rollback theorem holds of the real control flow of the code.
