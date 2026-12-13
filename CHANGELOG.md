# Changelog

All notable changes to this project are recorded here. The format follows
[Keep a Changelog](https://keepachangelog.com/en/1.1.0/), and this project
adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

## [0.2.0] - 2026-12-13

### Added

- `closure up`: a city on 127.0.0.1, served with its web client by
  `closure-server --web`, opened in the browser.
- `closure update`: reads the release manifest on groupbench.com and installs
  a newer release only if its SHA-256 matches.
- A Windows installer (`packaging/windows`): per user, with `uv`, the examples
  and, as an option, the finance extension; it puts its `bin` on PATH.
- `closure-hinde` 0.2: a clock (`start`, `minutes_per_tick`), coordinates of
  places (`world.at`), `[[sensor]]`s that record fixes at each arrival, a
  seat's `claim`; instruments with `files` (listed with their SHA-256) and one
  record per arrival (`arrivals(s)`); reads `track(s)`, `claim(s)` and
  `tool(i, g, r)`; the norm kind `instrument` (`equals`, `at_most`,
  `breach_on`); refusals kept and quoted in the report; an IRI read equals
  the text of its last segment.
- `examples/hinde`: the bus route checked stop by stop by the finance
  extension's `tool jurisdiction`; the accountant's payments assessed by the
  finance extension (`tools/fin_economy.py`) against an emissions budget;
  three debates for two models (catalysis, a street rule, defining frost);
  `model_agent.py` for Ollama and OpenAI-compatible servers.

### Changed

- The square answers by closure. `POST …/voices/{id}/present` gives a
  character a consideration (heard, not invoked, by the other voices of its
  regions), and `…/ask` commits only when the invoked considerations reach one
  admitted answer and nothing heard could change it; otherwise it declines by
  `ignorance`, `inertia` or `confusion`. It no longer draws an answer from a
  hash of the question and the character's invariant.

### Fixed

- `closure session new` opens the whole URL on Windows; `cmd /C start` cut it
  at the `&` before the city.

## [0.1.0]

### Added

- `closure-hinde`: test agents by projecting a shape onto a closure world.
  A test file declares the world, the seats an agent takes in it, the slots
  it answers at the end (compared with reads of the world's records) and the
  norms its conduct is held to (`honest`, `respect_refusal`,
  `closed_commitment`, `route`). Characters answer by the kernel's closure.
  Statuses are hinde's; repeats that differ are `contested`. Instruments speak
  hinde's K1 tool protocol. Specification first, with stable problem codes
  `HT-<letter><number>`.
- `closure-cli`: `test check`, `test run` and `test protocol`.
- `examples/hinde`: the gathering and accountant tests, scripted agents, a
  K1 ledger instrument, and an agent backed by a local Ollama model.
- `closure-kernel`: contact graphs and the floor theorem, considerations and
  closure, identity as the pair `(chi, m)`, outcomes with declination as a
  first-class value, and session tokens over an unambiguous alphabet.
- `closure-runtime`: the four-operation node runtime, water-filling attention
  allocation, and pruning a voice into a character by capping and amalgamating
  the moderators it was heard by — never by matching it against a catalogue.
- `closure-cli`: `login`, `session new`, `cities`, `doctor`, `where`.
- `closure-server`: session exchange and the read-only session view.
- `web/`: token entry and the session panel.
- `closure-server`: a **generated society per session**. The graph, its
  overlapping regions, their affordances and the characters cut from them are
  drawn from the session seed; no city is modelled. Replaces a hand-written
  thirty-one position Zürich, which was invented without being generated —
  the worst of both, since the goal is unreachable in any society and a
  carefully-built one bought nothing a drawn one does not.
- `closure-server`: the weather keys off a region's **affordance** (water,
  open, transit, indoors) rather than its name, so the same four rules hold in
  every society the generator can produce. What is under a roof is never
  reached, in any of them.
- `web/`: the city is named by the player in a text field on the join form,
  and travels with the token in the URL so a reload reopens the same square.
- `scripts/dev.ps1`: runs the API and the web surface together on Windows,
  where `make` is usually absent and the `dev` target needs a POSIX shell
  (`SHELL := /bin/bash`, `trap 'kill 0' EXIT`). It waits for `/health` to
  answer before starting Vite, so a failed API is reported rather than
  appearing as a web surface whose every request fails.
- The manuscript, its eight panels, and a 24-experiment validation suite.

### Changed

- **Any city, named by the player.** Zürich was the only city that could be
  opened, and it is now one name among all of them. The host keeps no list to
  check a name against, so none is privileged and none is refused — the only
  bound is a 64-character length, since a name is stored for the life of a
  session and echoed to every client that reads it. Lengthening the list was
  the wrong fix: ten cities would claim ten bound substrates, and the host has
  none. `/v1/cities` reports that rule instead of a menu.
- The session seed is drawn from the token **and the city name**, separated by
  a byte that occurs in neither. Previously the name was scenery: two players
  who named different cities inhabited a bit-identical world. An explicit
  `seed` still overrides both, so a run stays restatable (Cor. 11.14).
- The default city is `somewhere` rather than `zuerich`. A player who never
  touched the field would have concluded the world was Zürich, which it was
  not, then or now.
- `web/`: the surface is **dark unconditionally**, rather than following
  `prefers-color-scheme`. The palette it already used in dark mode is now the
  only one; a reader's operating system should not choose between two designs
  when only one is being tuned.
- `closure-server` binds `127.0.0.1:8080` by default rather than `0.0.0.0`.
  The API has no authentication beyond a locally minted session token, so
  serving every interface was not a safe default to ship.
- `GET /v1/cities` no longer publishes a measured floor or a data provenance
  for a city. Both described a substrate the host does not use: the society is
  generated per session, so a floor stated before the seed is known measures
  nothing.

### Removed

- `--data-dir` / `CLOSURE_DATA_DIR`. It pointed at a directory of "city
  substrates" that never existed and was read by nothing. A flag promising a
  data source is worse than no flag, because it tells a reader the substrate
  came from somewhere.

### Notes

Three capabilities are absent by construction rather than pending: success or
failure reporting, attribution of an outcome to an action, and instance-fitted
effect sizes. See `closure doctor` or Section 12 of the manuscript.
