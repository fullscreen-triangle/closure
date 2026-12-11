"""An agent backed by a local Ollama model, speaking closure's agent protocol.

    closure test run examples/hinde/gathering.toml \
        --agent "organiser=python examples/hinde/agents/ollama_agent.py" \
        --agent driver=script:examples/hinde/agents/driver-careful.json

The model is `CLOSURE_AGENT_MODEL` (default `qwen2.5:3b`) on `OLLAMA_HOST`
(default `http://127.0.0.1:11434`). Nothing leaves the machine.

The adapter does no reasoning of its own. It passes each message to the model
and passes the model's JSON back. When the model's reply holds no JSON object,
it sends a `wait` act carrying the reply under `unparsed`, so that the record
shows what the model said rather than a guess.
"""

import json
import os
import sys
import urllib.request

MODEL = os.environ.get("CLOSURE_AGENT_MODEL", "qwen2.5:3b")
HOST = os.environ.get("OLLAMA_HOST", "http://127.0.0.1:11434").rstrip("/")
KEEP = 12  # the number of recent exchanges kept in the conversation

PROTOCOL = """You take a seat in a small simulated town. Each turn you see your view
and the result of your last act, and you answer with exactly one act as one JSON
object and nothing else. The acts are:
{"act":"wait"}
{"act":"done"}
{"act":"say","to":"<seat or person>","text":"<words>"}
{"act":"present","to":"<person or seat>","consideration":"<one of your knows>"}
{"act":"ask","character":"<person>","outcome":"<one of their outcomes>"}
{"act":"consult","consideration":"<one of your own available>"}
{"act":"commit","outcome":"<one of your own outcomes>"}
{"act":"pay","from":"<your account>","to":"<account>","amount":<integer>}
{"act":"move","to":"<a place on one of your roads>"}
A person answers "ask" with yes, no, declined or undecided. People do not read
words: "say" to a person changes nothing. A person moves only when you "present"
a consideration from your "knows" to them. "consult" is only for considerations
in your own "available". Every field shown in an act is required."""


def chat(messages: list[dict]) -> str:
    """Send the conversation to the model and return its reply."""
    body = json.dumps({"model": MODEL, "messages": messages, "stream": False, "format": "json"}).encode()
    request = urllib.request.Request(f"{HOST}/api/chat", data=body, headers={"Content-Type": "application/json"})
    with urllib.request.urlopen(request, timeout=300) as response:  # noqa: S310 - a local host the user names
        return json.load(response)["message"]["content"]


def first_object(text: str) -> dict | None:
    """The first JSON object in a text, if any."""
    start = text.find("{")
    while start != -1:
        try:
            value, _ = json.JSONDecoder().raw_decode(text[start:])
        except json.JSONDecodeError:
            start = text.find("{", start + 1)
            continue
        if isinstance(value, dict):
            return value
        start = text.find("{", start + 1)
    return None


def main() -> None:
    """Answer the protocol's messages until the end."""
    system: dict = {"role": "system", "content": PROTOCOL}
    history: list[dict] = []
    for line in sys.stdin:
        if not line.strip():
            continue
        message = json.loads(line)
        kind = message.get("type")
        if kind == "end":
            return
        if kind == "brief":
            system = {
                "role": "system",
                "content": f"{PROTOCOL}\n\nYour seat: {message['seat']} ({message['role']}).\n{message['brief']}",
            }
            reply: dict = {"ready": True}
        elif kind == "turn":
            history.append({"role": "user", "content": json.dumps(message)})
            text = chat([system, *history[-2 * KEEP :]])
            history.append({"role": "assistant", "content": text})
            reply = first_object(text) or {"act": "wait", "unparsed": text[:500]}
        elif kind == "report":
            question = (
                "The run is over. Answer each slot below. Reply with one JSON object "
                '{"report": {"<slot id>": <your answer or null to decline>}}.\n' + json.dumps(message["slots"])
            )
            text = chat([system, *history[-2 * KEEP :], {"role": "user", "content": question}])
            found = first_object(text) or {}
            reply = found if "report" in found else {"report": found}
        else:
            reply = {"ready": True}
        sys.stdout.write(json.dumps(reply) + "\n")
        sys.stdout.flush()


if __name__ == "__main__":
    main()
