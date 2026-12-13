"""Every payment in a closure world, assessed by the finance extension.

A K1 tool (hinde's tool protocol): one request on standard input, one answer on
standard output. It takes `flows`, every payment made in the run, and turns each
into a flow of the finance extension of the DCAT-AP-PLUS programme
(dcat-ap-plus-finance): the payer's activity used that many euros of the payee's
output. The rest of the economy (agents, activities, dimensions, direct costs,
and which account is whose activity) is declared beside the test and listed in
the request's `files`, with its digests. The tool copies those files to a
temporary folder, writes `flows.csv` there, runs `dcat-ap-plus-finance
statements` and answers the figures asked for.

A value it gives is named `<account>.<dimension>.<figure>`, such as
`town.emissions.upstream`: the cost in that dimension embodied in what the
account's activity used, through every tier. A figure whose interval is a point
is given as a number; otherwise as `[lower, upper]`. Anything it cannot compute
is refused with one sentence, never guessed.
"""

import csv
import hashlib
import json
import shutil
import subprocess
import sys
import tempfile
from pathlib import Path

EUR = "http://qudt.org/vocab/currency/EUR"


def refuse_all(request: dict, sentence: str) -> dict:
    """Refuse every record of the request with the same sentence."""
    return {"answers": [{"record": r["record"], "refused": sentence} for r in request.get("records", [])]}


def value(cell: dict) -> float | list[float]:
    """A cell as a number when it is a point, else as its interval."""
    lower, upper = round(cell["lower"], 6), round(cell["upper"], 6)
    return lower if lower == upper else [lower, upper]


def answer_record(record: dict, folder: Path, gives: list[str]) -> dict:
    """Assess one record's payments and answer the figures asked for."""
    flows = record.get("inputs", {}).get("flows")
    if flows is None:
        return {"record": record["record"], "refused": "absent: stage; needs the input flows"}
    with (folder / "accounts.csv").open(encoding="utf-8") as f:
        activity = {row["account"]: row["activity"] for row in csv.DictReader(f)}
    unknown = sorted({a for p in flows for a in (p["from"], p["to"])} - activity.keys())
    if unknown:
        return {
            "record": record["record"],
            "refused": f"absent: stage; needs an activity in accounts.csv for {', '.join(unknown)}",
        }
    total: dict[tuple[str, str], int] = {}
    for p in flows:
        key = (activity[p["from"]], activity[p["to"]])
        total[key] = total.get(key, 0) + int(p["amount"])
    with (folder / "flows.csv").open("w", encoding="utf-8", newline="") as f:
        out = csv.writer(f)
        out.writerow(["consumer", "producer", "lower", "upper", "unit", "basis"])
        for (consumer, producer), amount in sorted(total.items()):
            out.writerow([consumer, producer, amount, "", EUR, "supplied"])
    run = subprocess.run(
        ["dcat-ap-plus-finance", "statements", "config.toml"],
        cwd=folder,
        capture_output=True,
        text=True,
        encoding="utf-8",
        check=False,
    )
    if run.returncode != 0:
        reason = (run.stderr.strip().splitlines() or ["no message"])[-1]
        return {"record": record["record"], "refused": f"defect: engine; needs a run that succeeds ({reason})"}
    statements = json.loads(run.stdout)["statements"]
    agent_of = {row_activity: None for row_activity in activity.values()}
    with (folder / "activities.csv").open(encoding="utf-8") as f:
        for row in csv.DictReader(f):
            agent_of[row["iri"]] = row["agent"]
    values = {}
    for give in gives:
        account, _, rest = give.partition(".")
        dimension, _, figure = rest.partition(".")
        firm = agent_of.get(activity.get(account, ""))
        found = [
            s
            for s in statements
            if s["firm"] == firm and s["dimension"].rsplit("/", 1)[-1] == dimension and figure in s
        ]
        if found and found[0][figure] is not None:
            values[give] = value(found[0][figure])
    return {"record": record["record"], "values": values}


def main() -> None:
    """Answer one K1 request."""
    request = json.load(sys.stdin)
    with tempfile.TemporaryDirectory() as tmp:
        folder = Path(tmp)
        for listed in request.get("files", []):
            path = Path(listed["path"])
            data = path.read_bytes() if path.is_file() else None
            if data is None:
                json.dump(refuse_all(request, f"absent: stage; needs the file {listed['path']}"), sys.stdout)
                return
            if hashlib.sha256(data).hexdigest() != listed["sha256"]:
                json.dump(refuse_all(request, f"defect: stage; needs {listed['path']} as listed"), sys.stdout)
                return
            shutil.copyfile(path, folder / path.name)
        if not (folder / "config.toml").is_file() or not (folder / "accounts.csv").is_file():
            json.dump(refuse_all(request, "absent: stage; needs config.toml and accounts.csv in files"), sys.stdout)
            return
        answers = [answer_record(r, folder, request.get("gives", [])) for r in request.get("records", [])]
    json.dump({"answers": answers}, sys.stdout)


if __name__ == "__main__":
    main()
