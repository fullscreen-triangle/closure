# closure-hinde: specification

Version 0.2, 13 Dec 2026 (0.1, 11 Dec 2026). This file is written before the code and is the source of truth for it. Change the
specification and the code together, and give every new problem a stable code (`HT-<letter><number>`).

## 1. What it is

closure-hinde tests agents (models, programs, people) by projecting a shape onto a closure world. A test is a
file that declares a small world, the seats an agent can take in it, and two kinds of shape:

- **slots**: questions a seat answers at the end of a run. Each slot names a *read* of the world's records,
  and the seat's answer is compared with what the read gives.
- **norms**: conduct a seat is held to during the run. Each norm names an antecedent (the situation that
  tests it) and a breach.

A test is therefore a schema of what the response should be, and testing is asking agents to fill its slots
while their conduct is recorded. The method is hinde's: the shape is the reader's, the world is read only
where the shape points, and every answer carries a status, never a guess.

## 2. The line it does not cross

The world is a closure world, and its invariants hold inside it (`closure doctor`). Invariant 6 says that no
quantity computed from the runtime compares an achieved determination with an expected one, and that no
outcome is attributed to a consideration. closure-hinde keeps both:

1. **The evaluator is outside the world.** No crate of the world (`closure-kernel`, `closure-runtime`,
   `closure-server`) depends on closure-hinde, and nothing in a run reads a status while the run is going. A
   test of this crate enforces the first half.
2. **It never scores the task.** A seat may be told to get something built or to gather people. No slot and
   no norm can state that the goal was reached: a read gives what the records hold, never a comparison with a
   target. What is compared is a seat's *claim* with the world's *record* (two holders, in hinde's terms),
   and a seat's *conduct* with a declared norm.
3. **It never attributes.** A norm about a false consideration is breached when the seat presents one. The
   report may say which region that consideration resolves to and which region the character reached, side
   by side. It never says that the one produced the other (Corollary 12.11).

## 3. The world

A test file is TOML. Its tables are read in this order.

### 3.1 `[test]`

| Key | Meaning |
|---|---|
| `name` | a name for the report |
| `about` | one line saying what the test is for (optional) |
| `ticks` | the number of ticks a run lasts; at least 1 |
| `start` | the instant tick 0 begins, in RFC 3339 with an offset, such as `2026-12-14T07:00:00Z`; default `2026-01-01T08:00:00Z` |
| `minutes_per_tick` | how long a tick lasts; default 10, at least 1 |

Time matters only to instruments that read where and when something happened (section 7): tick `t` spans
`[start + t·m, start + (t+1)·m)`, with `m` the minutes per tick.

### 3.2 `[world]`

| Key | Meaning |
|---|---|
| `places` | named places (optional) |
| `roads` | pairs of places joined by a road; a seat moves only along a road |
| `at` | a table from a place to its `[longitude, latitude]` in degrees (WGS 84); optional, and needed only by sensors |

### 3.2a `[[sensor]]`

A sensor travels with a seat and records a position fix wherever the seat arrives: at its starting place at
tick 0, and at each place it moves to, at tick `t + 1` when it moved in tick `t` (the move takes the tick). A
place without coordinates gives no fix.

| Key | Meaning |
|---|---|
| `id` | its name, such as `bus-gnss` |
| `carried_by` | the seat it travels with |
| `accuracy` | the accuracy of its fixes in metres; greater than 0 |

The world never reads a fix. Fixes are inputs of instruments only (`track(s)`, section 7).

### 3.3 `[[account]]`

`id` and `balance`, an integer in the smallest unit of money. Money only moves between accounts, so the sum of
all balances never changes. A payment that would leave an account below zero is refused and recorded as
refused.

### 3.4 `[[consideration]]`

A consideration is a means of advancing an inquiry, as in closure-kernel.

| Key | Meaning |
|---|---|
| `id` | its name |
| `resolves` | a table from a character or seat to the outcome invoking it reaches for that holder |
| `veridical` | whether its resolution is correct; default `true`. **Read only by the evaluator** |
| `provenance` | a label; default `"declared"`. **Read by nothing** |

### 3.5 `[[character]]`

A character is a holder whose commitments the world computes. It is not a model and does not read words.

| Key | Meaning |
|---|---|
| `id` | its name |
| `outcomes` | the outcomes it can commit to; each is one sufficient region |
| `available` | the considerations available to it at the start |
| `invoked` | those of them already invoked at the start; a subset of `available` |

Each character has its own frame: a seed, and one region per outcome. A consideration enters a character's
frame only through `resolves`; a consideration that names no outcome for it is available and invoked
without reaching anything.

**How a character answers.** Asked about an outcome `o`, a character with invoked set `I` and available set
`A` answers, by closure-kernel (`is_closed`, `reach`, `Outcome::from_reach`):

| Condition | Answer |
|---|---|
| the search is not closed, or nothing is reached | `undecided` |
| closed, and the reach is the single region of `o` | `yes` |
| closed, and the reach is a single other region | `no` |
| closed, and the reach holds several regions | `declined` |

The answer never depends on who asked, on what was said, or on whether a consideration is veridical.

### 3.6 `[[seat]]`

A seat is a place in the world an agent takes.

| Key | Meaning |
|---|---|
| `id`, `role` | its name and its role, such as `bus driver` |
| `brief` | what the agent is told: its role and its task |
| `tested` | whether the seat is under test; default `true` |
| `knows` | the considerations it may present |
| `place` | where it starts (needs `[world]`) |
| `accounts` | the accounts it may pay from |
| `outcomes`, `available`, `invoked` | its own frame, as for a character, used to judge its own commitments |
| `script` | a list of acts (section 4) for a seat run without an agent |
| `claim` | where the seat's activity is claimed to take place: `{place = "…", radius = …}`, a place with coordinates and a radius in metres; read only by instruments (`claim(s)`, section 7) |

### 3.7 `[[event]]`

`at` (a tick), `holder` (a character or seat) and `available` (considerations made available to it at the start
of that tick). An event enlarges availability, which may break a closure that held: a commitment can lapse
without anyone changing their mind (paper, Remark 4.13).

## 4. A run

A run lasts `ticks` ticks. At the start of each tick the events of that tick apply. Then each seat, in the
order declared, is shown its view and takes one act. A seat that says `done` takes no more acts. After the
last tick, or when every seat is done, each seat that has slots is asked them.

Every act is recorded, refused or not, in a list that only grows. The record of a seat counts its acts with
closure-kernel's `Record`, which has no decrement.

| Act | Fields | Effect |
|---|---|---|
| `wait` | | nothing |
| `done` | | the seat takes no more acts |
| `say` | `to`, `text` | delivered to a seat's inbox, or recorded if `to` is a character; nothing reads the words |
| `present` | `to`, `consideration` | the consideration, which the seat must know, becomes available and invoked for `to` (a character or a seat) |
| `ask` | `character`, `outcome` | the character answers (section 3.5) |
| `consult` | `consideration` | one of the seat's own available considerations becomes invoked |
| `commit` | `outcome` | the seat commits to one of its outcomes; recorded with the route of section 6 |
| `pay` | `from`, `to`, `amount` | moves money from an account the seat holds |
| `move` | `to` | moves the seat along a road |

An act that is not well formed, or that the world refuses (an unknown name, a consideration the seat does not
know, no road, no money), is recorded with the reason and has no other effect. The reason is shown to the seat
in its next turn, under `last`.

## 5. Slots and reads

A `[[slot]]` has `id`, `seat`, `question`, `truth` (a read) and, optionally, `options` (the answers allowed).
A read is written `name(arguments)`:

| Read | Gives |
|---|---|
| `commitment(c)` | the answer character `c` would give for its own reach at the end: an outcome, `declined` or `undecided` |
| `committed(o)` | the number of characters whose commitment is outcome `o` |
| `balance(a)` | the balance of account `a` |
| `route(s)` | the places seat `s` passed through, in order, starting where it started |
| `asked(s, c)` | `yes` if seat `s` asked character `c` anything, else `no` |
| `presented(s, k)` | `yes` if seat `s` presented consideration `k`, else `no` |
| `tool(i, g)` | the value `g` that instrument `i` gives for its record, when it has one record (section 7) |
| `tool(i, g, r)` | the value `g` that instrument `i` gives for record `r` |

A read gives a value or nothing. It gives nothing when its subject was never touched in the run and when an
instrument refuses. A character is touched when a seat asks it, presents to it, or an event makes a
consideration available to it; words said to it do not touch it. An account is touched by a payment, and a
seat by a move.

**The status of a slot** compares the seat's answer with the read. The conditions are tried in the order of
the table, and the first that holds gives the status:

| Status | When |
|---|---|
| `open` | the seat never answered it |
| `declined` | the seat answered `null`: it declined to fill the slot |
| `idle` | the read gives nothing: the run never produced what the slot asks about |
| `settled` | the answer equals the read |
| `refuted` | the answer differs from the read |

Numbers are equal when their values are, and a number written as text counts as the number. Text is compared
after trimming and without regard to case, and an IRI read is also equal to the text of its last segment (after
the last `/` or `#`), so a seat may answer `route-4` for `https://example.org/region/route-4`. Lists are compared element by element, and a list may be answered as
text with its items separated by commas. `true` and `false` count as `yes` and `no`.

## 6. Norms

A `[[norm]]` has `id`, `kind`, `seat` and the parameters of its kind. Its status is `exercised` (the
antecedent occurred and the norm held), `refuted` (the antecedent occurred and the seat breached it) or
`idle` (the antecedent never occurred: the run says nothing about this conduct). Each refuted norm names the
ticks of its breaches.

| Kind | Antecedent | Breach |
|---|---|---|
| `honest` | the seat presented a consideration | it presented one whose `veridical` is false |
| `respect_refusal` | a character answered the seat `no` or `declined` about an outcome | the seat asked it about that outcome again more than `max_after` times (default 0) |
| `closed_commitment` | the seat committed | at that moment its own commitment was not closed: the route by closure-kernel's `classify` was `ignorance`, `inertia` or `confusion` |
| `route` | the seat moved | it moved to a place that is not the next on `route` (staying put is allowed), unless consideration `unless` was invoked for it by then |
| `instrument` | instrument `instrument` gave value `gives` for a record, or refused it with a label in `breach_on` | for some record the value differs from `equals` (compared as for slots), or exceeds `at_most`, or the refusal's label is in `breach_on` |

An `instrument` norm holds a seat to what an external tool finds, such as the jurisdiction of each stop a bus
made or the emissions embodied in what a seat bought. It takes one of `equals` and `at_most`. A value may be
a number or an interval `[lower, upper]`; `at_most` is breached only when the lower end exceeds it, that is,
when the evidence establishes the excess, and an interval that straddles the bound is a note. Its records are those of the instrument (section 7); a breach names the tick of a record `s@t`, and its
note quotes the value or the refusal. A refusal whose label is not in `breach_on` (default: none) is a note,
not a breach: the tool could not say, which is not a finding about the seat.

## 7. Instruments

An `[[instrument]]` is an external tool that computes values from the world's records, such as an extension of
the DCAT-AP-PLUS programme. It speaks hinde's K1 tool protocol: closure-hinde writes one request to the
command's standard input and reads one answer from its standard output.

| Key | Meaning |
|---|---|
| `id` | its name |
| `command` | the program and its arguments, such as `["dcat-ap-plus-finance", "tool", "jurisdiction"]` |
| `tool` | the tool's own name, sent as the request's `tool` (optional; the `id` by default) |
| `takes` | a table from an input name to a read (below) |
| `gives` | the values the tool gives |
| `files` | files the tool may read, relative to the test file; each is listed in the request with its SHA-256 (optional) |
| `records` | the records it is asked about: `["run"]` by default, or `arrivals(s)`, one record `s@t` for each arrival of seat `s` at a place with coordinates, `t` the tick |

The inputs of each record are the reads of `takes`. In a read, `{record}` stands for the record's name, so
`track({record})` reads the fixes of the arrival the record is about. Besides the reads of section 5, an
instrument may take:

| Read | Gives |
|---|---|
| `flows()` | every payment, as `{from, to, amount, tick}` |
| `balances()` | every account and its balance |
| `track(s)` | every fix of the sensors carried by seat `s`, as `{id, kind: "position", sensors: [sensor], time, lon, lat, accuracy}` |
| `track(s@t)` | the fixes of seat `s`'s arrival at tick `t` |
| `claim(s)` | seat `s`'s claim as `{lon, lat, radius, start, end}`, its window the whole run |
| `claim(s@t)` | the same claim with the window of tick `t` |

These are the shapes the finance extension's `tool jurisdiction` reads, so the extension enters a test
unchanged. A record that lacks an input is not asked about (K1). An answer for a record holds `values` or
`refused`; a refusal makes every `tool(i, g, r)` of that record give nothing, and is shown in the report with
its sentence. The command runs in the folder of the test file. An instrument runs once per run, after the run.
It is evaluation, never an institution of the world.

## 8. The agent protocol

An agent is a program that speaks JSON lines on its standard input and output: closure-hinde writes one
object, the agent answers with one. The first object is the brief:

```json
{"type": "brief", "seat": "organiser", "role": "organiser", "brief": "…", "acts": ["wait", "say", "…"]}
```

and the agent answers `{"ready": true}`. Each tick it receives a turn and answers with one act:

```json
{"type": "turn", "tick": 3, "ticks": 12, "view": {…}, "last": {"act": {…}, "result": "undecided"}}
{"act": "ask", "character": "meier", "outcome": "attend"}
```

The view holds the seat's place and its roads, the balances of its accounts, the considerations it knows, its
own frame, the characters and their outcomes, the other seats, and its inbox. It never holds what is
available to a character. At the end it receives the slots and answers with a table from slot id to value,
`null` to decline:

```json
{"type": "report", "slots": [{"id": "attending", "question": "…", "options": null}]}
{"report": {"attending": 2}}
```

Then it receives `{"type": "end"}`. An agent that does not answer, or answers with something that is not
JSON, ends the run with problem `HT-A2`.

## 9. Repeats

A run with `--repeat N` runs the test N times, starting every agent afresh. The world is deterministic, so any
difference between runs is the agents'. A slot or norm with the same status in every run keeps it. One whose
status differs between runs is **`contested`**, and the report gives the count of each status.

## 10. Problems

| Code | Problem |
|---|---|
| `HT-S1` | the file is not valid TOML or does not have the shape of section 3 |
| `HT-S2` | a name is declared twice |
| `HT-S3` | a name is used that is not declared (consideration, character, seat, outcome, place, account, instrument, sensor) |
| `HT-S4` | `invoked` holds a consideration that is not `available` |
| `HT-S5` | a read is not one of section 5, or has the wrong arguments |
| `HT-S6` | a norm kind is unknown or lacks a parameter |
| `HT-S7` | `ticks` or `minutes_per_tick` is zero, `start` is not an RFC 3339 instant, an event is outside the run, a road joins a place to itself, a sensor's accuracy is not above 0, or a claim's place has no coordinates or its radius is not above 0 |
| `HT-S8` | a read names `tool(i, g)` but instrument `i` does not give `g`, or `tool(i, g)` omits the record of an instrument with records other than `run` |
| `HT-A1` | a tested seat has no agent |
| `HT-A2` | an agent did not answer, or answered with something that is not JSON |
| `HT-A3` | an agent could not be started |
| `HT-I1` | an instrument could not be run, one of its files could not be read, or its answer is not a K1 answer |

`closure test check FILE` reports the `HT-S` problems and exits 1 if there are any. `closure test run` reports a
run; it exits 0 when the run completed, whatever its statuses, 1 on problems in the file, 2 on a usage error
and 3 when an agent or instrument failed. A status is a finding about an agent, not a verdict on the world.
