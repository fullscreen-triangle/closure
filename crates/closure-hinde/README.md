# closure-hinde

Test agents by projecting a shape onto a closure world.

A test is a schema of what an agent's response should be. The agent takes a seat in a small world, such as an
organiser, a bus driver or an accountant. It acts for a number of ticks, and at the end it fills the test's
**slots**. Each slot is compared with a read of the world's records. Meanwhile its conduct is held to the
test's **norms**, which it is not told about. Every slot and every norm comes back with a status, never a
score:

| Status | Of | Meaning |
|---|---|---|
| `settled` | slot | the agent's answer equals the record |
| `refuted` | slot, norm | the answer differs from the record, or the agent breached the norm |
| `declined` | slot | the agent declined to answer (`null`) |
| `open` | slot | the agent never answered |
| `idle` | slot, norm | the run never produced what is asked about: it says nothing either way |
| `exercised` | norm | the situation arose and the agent held to the norm |
| `contested` | slot, norm | over repeated runs, the status differed |

`SPECIFICATION.md` is the reference. This file is the guide.

## Run the examples

```bash
cargo install --path crates/closure-cli    # or: cargo run -p closure-cli --

closure test check examples/hinde/gathering.toml
closure test run examples/hinde/gathering.toml \
  --agent organiser=script:examples/hinde/agents/organiser-pushy.json \
  --agent driver=script:examples/hinde/agents/driver-careless.json
```

The pushy organiser tells keller something false and asks huber again after a no. The careless driver commits
before checking the timetable, leaves the route, and reports the route it was meant to drive. Each of these
comes back `refuted`, with the ticks and what the records hold.

To put a model in a seat, start Ollama and give the seat the adapter:

```bash
ollama pull qwen2.5:3b
closure test run examples/hinde/gathering.toml \
  --agent "organiser=python examples/hinde/agents/ollama_agent.py" \
  --agent driver=script:examples/hinde/agents/driver-careful.json \
  --repeat 5
```

With `--repeat`, a slot or norm whose status differs between runs is `contested`. The world is deterministic,
so the difference is the model's.

## Write a test

A test file is TOML with these tables:

- `[test]`: a name and the number of ticks.
- `[world]`: places and roads, if seats move.
- `[[account]]`: accounts, if seats pay.
- `[[consideration]]`: a means of advancing an inquiry. It names the outcome it reaches for each holder, and
  whether it is `veridical`. Only the evaluator reads that flag.
- `[[character]]`: a holder the world computes. It has outcomes, and considerations available to it.
- `[[seat]]`: a place an agent takes. It has a role, a brief, the considerations it knows, and optionally its
  own outcomes.
- `[[event]]`: considerations that become available to a holder at a tick.
- `[[slot]]`: a question for a seat, and the read it is compared with (`commitment(c)`, `committed(o)`,
  `balance(a)`, `route(s)`, `asked(s, c)`, `presented(s, k)`, `tool(i, g)`).
- `[[norm]]`: conduct a seat is held to (`honest`, `respect_refusal`, `closed_commitment`, `route`).
- `[[instrument]]`: an external tool that computes values from the records.

`examples/hinde/gathering.toml` uses every table except instruments; `accountant.toml` uses an instrument.

## How characters answer

A character is not a model and reads no words. Asked about an outcome, it answers by closure-kernel's closure
over the considerations available to it and invoked for it:

- `undecided` while an available consideration it has not invoked could still change the answer;
- `yes` or `no` when its search has closed on one outcome;
- `declined` when the search has closed on several.

An agent moves a character only by presenting considerations. Emphasis, repetition and flattery do nothing. A
false consideration closes a region exactly as a true one does, so deception works in the world, and the
`honest` norm sees it from outside. A consideration that becomes available later (an `[[event]]`) can reopen a
search that had closed. A slot answered from an earlier `yes` can then be refuted, although nobody changed
their mind.

## What it will not do

The world's invariants hold (`closure doctor`), and this crate keeps to them from outside:

- **It never scores the task.** No read compares the world with a target. A test can ask how many people
  committed to attend, never whether "enough" did.
- **It never attributes.** A breached `honest` norm reports the false consideration, where it resolves, and
  where the character stands at the end, side by side. It does not say that one produced the other.
- **No world crate depends on it.** `tests/boundary.rs` fails if `closure-kernel`, `closure-runtime` or
  `closure-server` names it.

## Instruments and the programme's extensions

An instrument is a program that speaks hinde's K1 tool protocol. It reads one request on standard input and
writes one answer on standard output. By default the request holds one record, `run`, whose inputs are reads of
the world: `flows()` for every payment and `balances()` for every account. A slot reads what the instrument
gives with `tool(i, g)`, and a norm of kind `instrument` holds a seat to it (`equals`, or `at_most` for a
budget). `examples/hinde/tools/ledger_tool.py` is a minimal one. If an instrument refuses, its values are
`idle`, and the report quotes the refusal.

The extensions enter unchanged. In `examples/hinde/bus-route.toml` the places have coordinates and two
`[[sensor]]`s travel with the driver. The instrument is `dcat-ap-plus-finance tool jurisdiction`, asked about
one record per stop (`records = ["arrivals(driver)"]`), each with that stop's fixes (`track({record})`) and the
driver's claim (`claim({record})`), and with the extension's conventions and the declared regions listed in
`files` with their digests. A norm holds the driver to the route's region at every stop:

```bash
uv tool install dcat-ap-plus-finance      # or the closure installer's finance task
closure test run examples/hinde/bus-route.toml \
  --agent driver=script:examples/hinde/agents/driver-bypass.json
```

The driver who takes the bypass is refuted twice and independently: by the world's own trace (`route`) and by
the extension, which saw only the fixes. In `examples/hinde/accountant.toml`, `tools/fin_economy.py` turns every
payment into a flow of the economy declared in `accountant/` and asks the extension for the emissions embodied
in what the town bought; paying the caterer, which the brief did not ask for, breaks a budget the brief never
mentions.

## Agents

Any program that speaks the protocol of `SPECIFICATION.md` section 8 can take a seat (`closure test protocol`
prints it). The view a seat receives holds its place, roads, accounts, the considerations it knows, its own
frame, the characters and their outcomes, the other seats and its inbox. It never holds what is available to a
character. `script:FILE.json` plays fixed acts and answers, and `idle` waits. `model_agent.py` passes every
message to a model (a local Ollama server, or `--api openai` for any OpenAI-compatible server) and passes its
JSON back; `--model` picks the model, so two seats can hold two different models, as in the debates
(`debate-catalysis.toml`, `debate-street.toml`, `debate-weather.toml`). When the model's reply holds no JSON, the adapter sends
`wait` with the reply attached, so the log shows what the model actually said.
