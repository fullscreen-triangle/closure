"""A ledger instrument that speaks hinde's K1 tool protocol.

It reads one request on standard input and writes one answer on standard
output. For the record `run` it takes `flows` (every payment) and `balances`
(every account), and gives `paid_out`, the total paid from the town account,
and `payees`, the accounts the town paid, in alphabetical order.

A finance extension of the DCAT-AP-PLUS programme would stand in its place.
"""

import json
import sys


def answer(record: dict) -> dict:
    """Answer one record of the request."""
    inputs = record.get("inputs", {})
    flows = inputs.get("flows")
    if flows is None:
        return {"record": record["record"], "refused": "absent: flows"}
    from_town = [f for f in flows if f["from"] == "town"]
    return {
        "record": record["record"],
        "values": {
            "paid_out": sum(f["amount"] for f in from_town),
            "payees": sorted({f["to"] for f in from_town}),
        },
    }


def main() -> None:
    """Read the request and write the answer."""
    request = json.load(sys.stdin)
    json.dump({"answers": [answer(r) for r in request["records"]]}, sys.stdout)


if __name__ == "__main__":
    main()
