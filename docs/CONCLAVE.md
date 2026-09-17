# Relationship to Buhera Conclave

`closure` and *Buhera Conclave* (Kundai Farai Sachikonye, monograph
in preparation) are two artifacts of one research program, built from
overlapping but **not identical** apparatus. This document is the honest
cross-reference: what maps exactly, what rhymes but diverges, and what exists
on only one side. Treat divergences as load-bearing, not as inconsistency to
paper over — the two texts were built at different times, for different
purposes, and reconciling their numbering is a separate piece of work from
what either currently claims.

## Two source manuscripts, not one

`closure-kernel`'s doc comments cite theorem numbers (Def 2.1, Thm 3.2,
Thm 5.4/5.6/5.9, Thm 9.3–9.9, Thm 10.11, §12) that resolve against
[`zuerich/docs/zuerich-common-closure`](../zuerich/docs/zuerich-common-closure/),
a **separate, self-contained manuscript** — not against *Buhera Conclave*.
The two share vocabulary (contact graph, floor, closure, agent) and in most
places share the underlying construction, but they are different documents
with independent numbering. A theorem number cited in the Rust source will
not resolve against a *Conclave* chapter, and vice versa. Where the mapping
below says "implements," it means *the construction in zuerich-common-closure
that `closure-kernel` implements is the same construction `Buhera Conclave`
develops in the cited chapter* — confirm before citing a specific theorem
number across the two.

## What maps exactly

| Conclave (Part I: Exterior) | zuerich-common-closure | closure-kernel |
|---|---|---|
| Ch. 1 — Contact structure, separating cost `σ(v)`, non-completable whole, floor `β>0` | Def 2.1–2.2, Thm 3.1–3.2 | [`graph.rs`](../crates/closure-kernel/src/graph.rs), [`separation.rs`](../crates/closure-kernel/src/separation.rs) — `ContactGraph`, `MediumGraph::separation`, `floor()` |
| Ch. 1 — Experimental agent as exterior-first individuation, medium `⊥` | Def 2.1 (medium), Prop 3.4 (non-uniqueness) | `separation.rs::Medium`, `Separation::minimisers` (reports non-uniqueness rather than tie-breaking — same commitment as `binv:tiebreak`) |
| Ch. 2 — Non-return, temporal non-return, identity as `(χ, m)` | Thm 9.3–9.9 | [`identity.rs`](../crates/closure-kernel/src/identity.rs) — `Agent { chi, record }`, `Record` (commit-only, no decrement) |
| Ch. 2 — Measurement tightens boundary, never touches interior residue | Thm 5.4 (path opacity) | [`psychon.rs`](../crates/closure-kernel/src/psychon.rs) — `Psychon` is private/non-serializable by construction; only `Emitted { terminus, record }` crosses the boundary |
| "Commitment is closure," closure is blind to provenance/truth | Def 4.1–4.4, Thm 4.6/4.9/4.11 | [`closure.rs`](../crates/closure-kernel/src/closure.rs) — `Consideration.provenance`/`.veridical` are stored, read by nothing; `is_closed`, `commits_to` |
| Declination as a value, not a failure | Thm 10.11, Cor 10.12 | [`outcome.rs`](../crates/closure-kernel/src/outcome.rs) — `Outcome::{Resolved, Declined}`, `Route::{Ignorance, Inertia, ...}` |

## What rhymes but is not the same construction

| Conclave (Part II: Coordination) | Nearest closure-runtime analogue | The actual divergence |
|---|---|---|
| Ch. 5 — Semantic uncertainty propagation between receivers | [`forum.rs`](../crates/closure-runtime/src/forum.rs) (`visible_to`, `can_see`) | Conclave's receiver has `(Know, Dec, Proj, floor)`; the runtime's forum has visibility and ordering, not a decoder or projection map. No `Dec`/`Proj` types exist in the runtime. |
| Ch. 6 — Economic agent, valuation | *(none)* | No economic-agent apparatus (utility, valuation functional) exists anywhere in `closure`. This chapter has no runtime counterpart. |
| Ch. 7 — Heterogeneous ensemble, Common-Cell Convergence | [`moderator.rs`](../crates/closure-runtime/src/moderator.rs) (`Moderator`, `amalgamate`) | The moderator is explicitly **not** the ensemble of Ch. 7 — it is one character split into instances with a manufactured deficit (see the module's own doc comment: "the moderator is not an oracle"). Ch. 7's ensemble members are independent agents with disjoint knowledge frameworks; the runtime's instances are regions of *one* character's graph. Superficially similar (both produce agreement without shared belief) but structurally inverted: Ch. 7 starts from many and asks what they share; the moderator starts from one and asks how it can be audible as many. |
| Ch. 8 — Advertising, coordinate receivers | *(none)* | No persuasion/advertising apparatus in the runtime. |
| Ch. 9 — Synchronised agent coordination, partition coordinates, order parameter | *(none)* | No dynamical/time-evolving synchronization state exists. `attention.rs`'s `water_fill` allocates attention across scenes but has no phase, no order parameter, and is not claimed to be Ch. 9's construction. |
| Ch. 10 — Conditions for meaning, naming function | [`voice.rs`](../crates/closure-runtime/src/voice.rs) (`Voice`, `Subgroup`) | Loosely resonant (identification by partial property match vs. voice-to-region binding) but not derived from or verified against Ch. 10's argument. |

## What exists only in closure, with no Conclave counterpart

- **Six implementation invariants** ([`invariants.rs`](../crates/closure-kernel/src/invariants.rs)) — these are *engineering* commitments (no verdict, no cache, no decrement) that operationalize the theory for a running system. Conclave is a monograph deriving structural consequences; it has no notion of "invariant enforced by a missing method," because it has no running system to enforce anything in.
- **Session tokens, phases, the CLI/server/web surface** — pure implementation, no theoretical content to cross-reference.
- **The Zürich empirical binding** (`zuerich/validation/`, β = 0.0197 measured floor) — this is validation of *zuerich-common-closure* specifically, against real municipal data. Conclave makes no empirical claims of this kind; it is derivation from axioms, not measurement against a substrate. Do not cite the β = 0.0197 figure as evidence for a Conclave theorem without checking whether that theorem is actually the one zuerich-common-closure validates.

## Using this document

- If you are drafting a Conclave chapter and want to point to a running
  instantiation of a definition, check the "maps exactly" table first —
  those are safe to cite as "implemented in `closure-kernel`."
- If you are tempted to cite `closure`'s validation suite (24 experiments,
  β floor) as empirical support for a Part II chapter (5–10), stop: the
  validation suite is bound to zuerich-common-closure's construction, and
  Part II's ensemble/economic/synchrony apparatus has no runtime
  implementation at all yet. Claiming otherwise would be citing a build of
  the wrong theorem.
- The "rhymes but is not the same" table is the list of what would need to
  be *built* — not just relabeled — for `closure` to actually test a Part II
  claim. The moderator/ensemble divergence (Ch. 7) is the nearest miss and
  the most promising place to start if the goal is to make the runtime
  exercise a Part II theorem rather than only Part I.

This document does not update itself. Re-check it against both source files
before relying on a specific line after either has changed materially.
