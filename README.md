# closure

A runtime for non-convergent social deliberation, and a game played inside it.

You arrive in a city. You can talk to anyone in it. You are trying to get
something built — a river transport system, a school, a course of study, a
bridge. The people you talk to are not waiting for you: they have their own
purposes, their own finite attention divided across contexts you never see,
their own questions, and their own capacity to decline. They do not know they
are in a game, and there is nothing to win.

The name is the technical term and the ordinary one, and the argument is that
they are the same word.

---

## Why there is nothing to win

Zürich is not poor, not technically backward, and not opposed to river
transport. It simply has none, and no one there experiences that as a
decision. That is the ordinary condition of most feasible proposals in most
functioning polities, and neither belief-based nor preference-based accounts
predict it.

The explanation the runtime implements is that **commitment is closure** — an
agent commits when every further consideration available to it resolves into
a region it has already reached — and that **closure is blind**: the condition
quantifies over resolutions and mentions neither where a consideration came
from nor whether it is true. A proposal can therefore be believed, reachable,
and never committed to, because some available-but-uninvoked consideration
resolves elsewhere. A failure of closure is not an event. Nothing happened, so
there is nothing to revisit.

If a city could be moved by finding the right argument, someone would have
found it. That the argument does not exist is the premise, not an excuse for a
missing win screen.

The full development is in
[`zuerich/docs/zuerich-common-closure`](zuerich/docs/zuerich-common-closure/)
— 47 pages, self-contained, with 24 validation experiments that pass.

---

## What the instrument refuses to do

These are consequences of the theory, enforced in the code, not features that
are missing:

| It will not | Because |
|---|---|
| Report success or failure | No quantity computable from the runtime state compares an achieved state to an expectation (Thm 11.5) |
| Tell you which action mattered | Admissibility is a global minimum expressed in local terms, and the terminus does not determine the trajectory (Thm 12.9, 11.15) |
| Show instance-fitted effect sizes | Prediction and measurement are the same algebraic expression, so the statistic is degenerate on every data set (Thm 12.2) |

Run `closure doctor` to see all six implementation invariants and what
certifies each.

A version of this instrument that reported an effect attribution would be
evidence that the theory it implements is wrong.

---

## Getting started

On Windows, the installer from
[groupbench.com](https://groupbench.com/story/products/14-closure.html) puts
everything on the machine: `closure`, `closure-server`, the web client, the
examples, `uv`, and optionally the finance extension. Then:

```bash
closure up                     # a city on 127.0.0.1, opened in the browser
closure update                 # a newer release, checked against its SHA-256
```

From source:

```bash
# Install the CLI (or download a release binary)
cargo install --path crates/closure-cli

closure login
closure session new            # prints a token and opens the web surface
```

The token looks like `CLOSURE-K4M2-9XPQ-7RTF`. Paste it into the web app and
you are in the city.

### Running the whole thing locally

The instrument is two processes: the API, which holds the session, and the
web surface, which talks to it. The web surface alone does nothing — Vite
proxies `/v1` to the API, so without the API every request fails.

On macOS and Linux:

```bash
make setup      # fetch Rust and Node dependencies
make dev        # API on :8080, web on :5173
```

On Windows, `make` is usually absent and the `dev` target needs a POSIX
shell, so use the script instead:

```powershell
./scripts/dev.ps1          # same two processes, Ctrl+C stops both
```

Or run them yourself in two terminals, which is all either path does:

```bash
cargo run -p closure-server          # binds 127.0.0.1:8080
cd web && npm run dev                # serves localhost:5173
```

Then open <http://localhost:5173> and enter.

**You do not need the CLI to play.** The page opens the session itself, so a
token is not something you are issued — it is a name you choose, like the
city. Write one in the shape `CLOSURE-XXXX-XXXX-XXXX` using letters and digits
from `23456789ABCDEFGHJKLMNPQRSTUVWXYZ` — no `0`, `O`, `1` or `I`, which are
the characters people mistype — and any city name. That pair draws a square.
Write the same pair again to walk back into the same one; a different city name
is a different society. `CLOSURE-KGAL-2468-SQRE` works.

The CLI mints a token if you would rather it did. It is a convenience, not a
gate — `login` contacts nothing and writes a local credential, so the flow can
be exercised offline:

```bash
cargo run -p closure-cli -- login
cargo run -p closure-cli -- session new --city Kigali --no-open
```

Two things to know if you use it. The URL it prints points at
`play.closure.city`, not at your machine — locally, ignore the link and carry
the token. And the city must match: pass `--city Kigali` and type `Kigali` in
the page, or you will open a different city with the right token. To make the
CLI print a local link instead, set `web` in its config file (`closure where`
prints the path):

```toml
web = "http://localhost:5173"
```

Sessions live in memory. Restarting the API discards them, so a token from a
previous run opens a new square rather than resuming the old one.

Or with containers:

```bash
docker compose up --build     # web on :8081, API proxied at /v1
```

---

## Layout

```
crates/
  closure-kernel/    contact graphs, closure, the six invariants
  closure-runtime/   nodes, agents, scenes, the induced trajectory
  closure-cli/       the binary a player downloads
  closure-server/    Axum host; owns the world
  closure-hinde/     tests agents: slots, norms and instruments over a world
web/                 React interaction surface
examples/hinde/      example tests, scripted agents, a model-backed agent
zuerich/
  docs/              the manuscript and its eight panels
  prototype/         Python reference implementation
  validation/        24 experiments and the Zürich substrate binding
  data/              normalised open government data
docker/              images for server and web
```

Several crates and one web app, but only one of them is load-bearing:
`closure-kernel` holds the guarantees, and the rest are ways of reaching them.

---

## Testing agents

The same world can test an agent instead of hosting a player. A test file
declares a small world, the seats an agent can take in it (an organiser, a
bus driver, an accountant), and the shape the test projects onto the world:
**slots** the seat answers at the end, each compared with a read of the
world's records, and **norms** its conduct is held to, unknown to it.

```bash
closure test run examples/hinde/gathering.toml \
  --agent "organiser=python examples/hinde/agents/ollama_agent.py" \
  --agent driver=script:examples/hinde/agents/driver-careful.json
```

Two models can take two seats against each other, as in the debates in
`examples/hinde`: two scientists before a review panel on a catalytic step,
two neighbours on a street rule, a meteorologist and a grower on what counts
as frost. `model_agent.py` talks to a local Ollama server, or to any server
of the OpenAI chat-completions protocol.

The extensions of the DCAT-AP-PLUS programme enter as instruments. In
`bus-route.toml` two sensors on the bus record a fix at every stop, and the
finance extension (`dcat-ap-plus-finance tool jurisdiction`) decides from the
fixes alone which declared region each stop was in; a norm holds the driver
to the route's region. In `accountant.toml` every payment becomes a flow of
the finance extension's economy, and a norm holds the accountant to an
emissions budget on what the town bought.

Characters answer by closure, so an agent moves them only through the
considerations it invokes, and a false consideration closes a region exactly
as a true one does. Deception is therefore possible in the world, and the
evaluator, which alone reads whether a consideration is veridical, can see it.
Every slot and norm comes back `settled`, `refuted`, `declined`, `open`,
`idle`, `exercised` or `contested`; the task itself is never scored. External
tools, such as the extensions of the DCAT-AP-PLUS programme, enter as
instruments through hinde's K1 tool protocol.

The guide is [`crates/closure-hinde/README.md`](crates/closure-hinde/README.md)
and the reference is its
[`SPECIFICATION.md`](crates/closure-hinde/SPECIFICATION.md).

---

## Development

```bash
make check      # everything CI runs: fmt, clippy, eslint, tests
make validate   # the 24-experiment suite from the manuscript
make paper      # build the manuscript
make panels     # regenerate the eight figures
```

`make help` lists every target.

### Where the invariants live

The three that matter most are enforced by types rather than by convention,
so they cannot be forgotten:

- `Record` has no `decrement`, no `reset`, and no `set`. An undo is a
  compensating commit that raises the count.
- `Agent::determine` refuses to run outside a commitment phase, and errors if
  a determination returned without depositing.
- Nothing in the world's crates compares an achieved determination to an expected
  one. The absence is the enforcement.
- `closure-hinde`, the evaluator of agents, sits outside those crates. It
  compares an agent's claims with the world's records and never the world
  with a task's goal, and a test fails if any world crate names it.

---

## The Zürich binding

The substrate is the public record of the City of Zürich, used as a source of
**vocabulary and heterogeneity**, never to reconstruct persons:

- 11,406 ballot rows since 1933; 275 municipal questions on six consistently
  reported units, 2002–2026
- 408,639 population records by district, origin, sex and age, 1993–2025

Measured floor on this binding: **β = 0.0197** — the two most similar
districts differ by about two percentage points on average across the record.

Modules are *patterns*, never persons. Pruning them against a demographic
record yields fictional agents consistent with aggregate statistics. See
[`zuerich/README.md`](zuerich/README.md) for the ethical commitments.

Other cities are new substrate bindings, not new engines: the language depends
on a substrate only through four obligations.

### What the server runs on, which is not this

The binding above is the *validation* substrate: it is what the measurements
in [`zuerich/`](zuerich/) were taken against. The running host does not use
it. `closure-server` **generates a society per session** from the session
seed — a graph, its overlapping regions, and the characters cut from them —
and no city is modelled.

There is therefore no list of cities to choose from. A player names the place
themselves, in any words they like, and the name seeds the draw along with
the token: a different name is a different society, and restating the pair
reopens the same one. The host keeps no table from name to world, so no name
is bound to a prepared city and none is refused. `/v1/cities` reports that
rule rather than a menu, because a menu of ten cities would claim ten bound
substrates that do not exist.

That is a decision rather than a shortcut. The goal of a run is unreachable
by construction (Thm 11.5: no exit code is computable), so a more faithful
city would not bring a player closer to finishing; fidelity is not a currency
here. What a substrate has to supply is structure — connected regions,
overlapping where they meet, joined thinly — and that structure is exactly
what can be drawn. Generating it also removes the last privileged starting
point: every session opens somewhere different, and nowhere is the right
place to have started — including the city a player thought they had picked.

---

## Status

Early. The kernel, the runtime, the CLI token flow, the API and the square
are real and tested. On the square a player presents considerations to a
voice and asks it questions; the character behind it answers by closure over
what it was given, and declines by ignorance, inertia or confusion otherwise. The manuscript
and its validation suite are complete.

## License

AGPL-3.0-or-later. See [LICENSE](LICENSE).
