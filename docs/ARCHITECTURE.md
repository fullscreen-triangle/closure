# Architecture

Six crates, one web app, and a research directory. Only one crate is
load-bearing.

```
        player
          |
     closure-cli ----- mints a token ----+
          |                              |
      (browser)                          v
          |                        closure-server
       web/  <---- /v1 ---------->  sessions, worlds
                                         |
                                  closure-runtime
                                  nodes, agents, scenes
                                         |
                                   closure-kernel
                              graphs, closure, invariants
```

## closure-kernel

The guarantees. Contact graphs and the floor, considerations and closure,
identity as the pair `(chi, m)`, outcomes, and session tokens.

Three invariants are enforced by the type system rather than by discipline:

- `Record` exposes `commit` and `undo` and nothing else. There is no
  `decrement`, no `reset`, no `set`. Invariant 2 holds because the operation
  that would break it does not exist.
- `Agent::determine` checks the phase before running and checks the deposit
  after, returning `InvariantViolation` for either. Invariants 4 and 5 cannot
  be forgotten at a call site.
- No item in the crate compares an achieved state to an expected one. That
  absence is Invariant 6.

`Consideration` carries `provenance` and `veridical` fields that **nothing
reads**. They exist so that provenance- and truth-blindness can be stated and
tested: one cannot permute what is not there.

## closure-runtime

The semantically inert runtime. Its vocabulary is four operations — identify,
read, transform, emit — and there is no fifth. `transform` is deliberately
absent from the `Runtime` type itself, because it is internal to a module and
invisible to the runtime.

Consequences worth knowing before reading the code:

- `execute` runs *every* chunk on a node. A failing chunk yields an error
  value, which is emitted like any other; the run does not halt and no
  emission suppresses another. This costs real cycles on inputs a human would
  already know are corrupt, and that is the right trade for an instrument.
- Edges are produced by reading, not declared. The trajectory is a fixed point
  of the run and is not schedulable in advance, so reproducibility attaches to
  the protocol fingerprint rather than to any reading.
- `converge` is a join-semilattice operation, so the node set does not depend
  on contribution order. Two agents arriving at the same subtask land on one
  node with no merge protocol.

`attention::water_fill` is the one place whose *optimality* is conditional on
the environment rather than on the agent: it needs concave gain profiles. Give
it a non-concave scene and you get a rational obsessive, which is a modelling
choice rather than a defect.

## closure-cli

What a player downloads. Authenticates, mints a token, opens the browser.
Holds no world state — that is deliberate, so that a session survives the
laptop closing and several people can share a city.

`closure doctor` is the auditable surface: it prints the invariants and the
refusals without issuing any verdict of its own.

## closure-server

Owns the world. Sessions map a token to a `Runtime` plus its opening time.

The route table is short and deliberately incomplete in one direction. There
is no `/score`, `/progress`, or `/attribution`, and a test enforces this
against a declared route list, with a companion test that fails if the list
goes stale.

## closure-hinde

The evaluator of agents, and the one crate allowed to compare. It builds a
small world from a test file, puts agents in its seats through a JSON-lines
protocol, and grades what they claimed and did. Its characters answer by
`closure-kernel`'s `is_closed`, `reach` and `Outcome::from_reach`, and a
seat's own commitments are classified by `outcome::classify`. The square calls
the same closure through `closure-runtime`'s `Identity`: a character answers
a player's question only by what was presented to it.

It sits outside the world on purpose. It compares a seat's claims with the
world's records and its conduct with declared norms; it never compares the
world with a task's goal and never attributes an outcome to a consideration.
`tests/boundary.rs` fails if any world crate names it. Instruments are
external programs speaking hinde's K1 tool protocol, run after the run. They
may read files listed with their digests and be asked about one record per
arrival of a seat, each with the fixes of the sensors it carries and its
claim, which is the shape the finance extension's `tool jurisdiction` reads.

## Packaging

`packaging/windows/release.ps1` builds the release binaries, the web client
and the finance extension's wheel, stages them with `uv` and the examples, and
compiles `closure.iss` (Inno Setup) into a per-user installer. It also writes
`latest.json`, the manifest `closure update` reads. `closure-server --web DIR`
serves the built client beside the API on one origin, which is what
`closure up` runs.

The installer's finance task runs `install-finance.cmd`, which installs the
wheel with the bundled `uv` into `tools\` and `python\` inside the install
folder (`UV_TOOL_DIR`, `UV_PYTHON_INSTALL_DIR`, managed Python only), so a
user's own uv tools are never touched, and logs to `finance-install.log`.
`RedirectionGuard=no` is set because uv must follow the junctions of the
Python it manages; the setup is per user and never elevated.
`SPECIFICATION.md` in the crate is the source of truth and comes before the
code.

## web/

React over Vite. Thin: it renders what the session has accumulated and lets a
player talk. Types in `lib/api.ts` are hand-mirrored from the Rust handlers,
which means a shape change needs editing in two places and CI will not catch
the drift.

## zuerich/

The research half: the manuscript, the Python reference implementation, the
24-experiment validation suite, and the normalised substrate.

The Python prototype and the Rust kernel implement the same theory twice, on
purpose. Agreement between them is evidence; a divergence is a bug in one of
them and worth chasing.

## Adding a city

A city is a substrate binding, not a new engine. It discharges four
obligations — receivers, observable, events, floor — and the language depends
on nothing else about it. The floor estimator is the one with empirical
content: discharge it with a sample minimum and it is positive whatever the
data, which tells you nothing.
