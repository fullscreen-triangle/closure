"""An agent backed by a local Ollama model: model_agent.py with its defaults.

    closure test run examples/hinde/gathering.toml \
        --agent "organiser=python examples/hinde/agents/ollama_agent.py" \
        --agent driver=script:examples/hinde/agents/driver-careful.json

The model is `CLOSURE_AGENT_MODEL` (default `qwen2.5:3b`) on `OLLAMA_HOST`
(default `http://127.0.0.1:11434`). Nothing leaves the machine. For other
models and backends, use model_agent.py.
"""

import runpy
from pathlib import Path

if __name__ == "__main__":
    runpy.run_path(str(Path(__file__).with_name("model_agent.py")), run_name="__main__")
