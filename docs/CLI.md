# The `closure` command

The CLI does three things: it authenticates you against a host, it mints a
session token for a city, and it opens the web surface. The world itself —
the agents, their graphs, their records — lives on the host, so a session
survives you closing your laptop and several people can inhabit one city.

## Install

```bash
cargo install --path crates/closure-cli
```

Or download a binary from the releases page. There is one executable,
`closure`, with no runtime dependencies.

## First run

```bash
closure login                  # authenticate this machine
closure session new            # mint a token, open the browser
```

That prints something like:

```
  Session opened in zuerich.

      CLOSURE-K4M2-9XPQ-7RTF

  Paste that at https://play.closure.city
```

## Commands

| Command | What it does |
|---|---|
| `closure login` | Authenticate this machine against the host |
| `closure logout` | Forget the stored credential |
| `closure session new` | Mint a token and open the web surface |
| `closure session show` | Show the current session token |
| `closure cities` | List the cities this host can instantiate |
| `closure doctor` | Report the six implementation invariants |
| `closure where` | Print where config and credentials are stored |
| `closure test check FILE` | Check a test file; exits 1 if it has problems |
| `closure test run FILE --agent SEAT=AGENT` | Run a test with agents in its seats and report every slot and norm |
| `closure test protocol` | Print the agent protocol |
| `closure up` | Start a city on 127.0.0.1 (the server beside this program, serving the web client) and open it in the browser |
| `closure update` | Install the latest release after checking its SHA-256; `--check` only says whether there is one |

### Useful flags

| Flag | Effect |
|---|---|
| `--host <url>` | Point at a different host (`CLOSURE_HOST`) |
| `--json` | Machine-readable output, for scripts |
| `-v`, `-vv`, `-vvv` | Increase logging |
| `session new --quiet` | Print only the token |
| `session new --no-open` | Do not launch a browser |

## `closure up`

Runs `closure-server` from the folder of `closure`, on `127.0.0.1:8080`
(`--port`), serving the web client from the `web` folder beside it
(`--web`, `CLOSURE_WEB`), mints a session token for `--city` (default
`somewhere`) and opens the browser at it. Ctrl+C stops the city. Nothing binds
an address other than the loopback one.

## `closure update`

Reads the release manifest at
`https://groupbench.com/download/closure/latest.json` (`--manifest`,
`CLOSURE_UPDATE_URL`): `{"version", "url", "sha256", "notes"}`. When its
version is newer than this program's, it downloads the installer, refuses it
unless its SHA-256 matches, and on Windows runs it silently; the installer
replaces the program in place. `--check` reads the manifest and changes
nothing.

## `closure test`

Tests agents by projecting a shape onto a closure world. The test file declares
the world, the seats, the slots an agent answers at the end and the norms it is
held to; `crates/closure-hinde/SPECIFICATION.md` is the reference and
`crates/closure-hinde/README.md` the guide. It runs offline: no host is
contacted.

```bash
closure test check examples/hinde/gathering.toml
closure test run examples/hinde/gathering.toml \
  --agent "organiser=python examples/hinde/agents/ollama_agent.py" \
  --agent driver=script:examples/hinde/agents/driver-careful.json \
  --repeat 3
```

An agent is `SEAT=COMMAND` (a program speaking the agent protocol on its
standard input and output), `SEAT=script:FILE.json` or `SEAT=idle`. `run`
exits 0 when the run completed, whatever its statuses; 1 on problems in the
file; 2 on a usage error; 3 when an agent or an instrument failed.

## `closure doctor`

Worth running once. It prints the six invariants the runtime honours, what
predicate each requires, and which theorem certifies it — followed by the
three things the instrument refuses to report and why each refusal is a
consequence of the theory rather than a missing feature.

Note that `doctor` issues no pass/fail verdict on your session. It cannot:
Invariant 6 forbids the system from comparing an achieved determination to an
expected one. It reports the commitments themselves.

## Configuration

Stored under the platform config directory; `closure where` prints the exact
path. On Linux that is `~/.config/closure/config.toml`, on macOS
`~/Library/Application Support/city.closure.closure/`, on Windows
`%APPDATA%\closure\closure\config`.

```toml
credential = "..."                    # written by `closure login`
host = "https://api.closure.city"
web = "https://play.closure.city"
```

Set `CLOSURE_CONFIG_DIR` to override the location — useful for testing, and
for keeping several identities apart.

The file is written with `0600` permissions where the platform supports it.

## Running against a local host

```bash
docker compose up --build
closure --host http://localhost:8080 login
closure --host http://localhost:8080 session new
```

Or set `CLOSURE_HOST` once and drop the flag.

## Scripting

```bash
TOKEN=$(closure session new --quiet --no-open)
curl -s "$CLOSURE_HOST/v1/session/$TOKEN" | jq
```

`--json` on any command gives structured output; the shapes match the API
types in `web/src/lib/api.ts`.
