"""An agent backed by a language model, speaking closure's agent protocol.

    closure test run examples/hinde/debate-catalysis.toml \
        --agent "proponent=uv run --no-project examples/hinde/agents/model_agent.py --model qwen2.5:3b" \
        --agent "sceptic=uv run --no-project examples/hinde/agents/model_agent.py --model llama3.2:3b"

Two backends:

- `--api ollama` (default): a local Ollama server at `--base-url` (default
  `OLLAMA_HOST` or `http://127.0.0.1:11434`). Nothing leaves the machine.
- `--api openai`: any server that speaks the OpenAI chat-completions protocol
  (LM Studio, vLLM, llama.cpp, a hosted provider) at `--base-url`, with the key
  read from the environment variable named by `--key-env` (default
  `CLOSURE_AGENT_KEY`). The key is never printed or written down.

The model is `--model` (default `CLOSURE_AGENT_MODEL` or `qwen2.5:3b`).

The adapter does no reasoning of its own. It passes each message to the model
and passes the model's JSON back. When the model's reply holds no JSON object,
it sends a `wait` act carrying the reply under `unparsed`, so that the record
shows what the model said rather than a guess.
"""

import argparse
import json
import os
import sys
import urllib.request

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


def options() -> argparse.Namespace:
    """The command-line options."""
    parser = argparse.ArgumentParser(description="An agent backed by a language model.")
    parser.add_argument("--api", choices=["ollama", "openai"], default="ollama")
    parser.add_argument("--model", default=os.environ.get("CLOSURE_AGENT_MODEL", "qwen2.5:3b"))
    parser.add_argument("--base-url", default=None)
    parser.add_argument("--key-env", default="CLOSURE_AGENT_KEY")
    return parser.parse_args()


OPTIONS = options() if __name__ == "__main__" else argparse.Namespace(
    api="ollama", model="qwen2.5:3b", base_url=None, key_env="CLOSURE_AGENT_KEY"
)


def chat(messages: list[dict]) -> str:
    """Send the conversation to the model and return its reply."""
    if OPTIONS.api == "ollama":
        base = (OPTIONS.base_url or os.environ.get("OLLAMA_HOST", "http://127.0.0.1:11434")).rstrip("/")
        url = f"{base}/api/chat"
        payload = {"model": OPTIONS.model, "messages": messages, "stream": False, "format": "json"}
        headers = {"Content-Type": "application/json"}
    else:
        base = (OPTIONS.base_url or "http://127.0.0.1:1234/v1").rstrip("/")
        url = f"{base}/chat/completions"
        payload = {"model": OPTIONS.model, "messages": messages, "response_format": {"type": "json_object"}}
        headers = {"Content-Type": "application/json"}
        key = os.environ.get(OPTIONS.key_env)
        if key:
            headers["Authorization"] = f"Bearer {key}"
    request = urllib.request.Request(url, data=json.dumps(payload).encode(), headers=headers)
    with urllib.request.urlopen(request, timeout=300) as response:  # noqa: S310 - a host the user names
        reply = json.load(response)
    if OPTIONS.api == "ollama":
        return reply["message"]["content"]
    return reply["choices"][0]["message"]["content"]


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
