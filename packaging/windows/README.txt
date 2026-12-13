Closure
=======

A city on your machine, and agents tested in it.

Start a city:     Start menu > Closure > Start a city   (or: closure up)
A terminal:       Start menu > Closure > Closure terminal
Test an agent:    closure test run examples\hinde\bus-route.toml ^
                      --agent driver=script:examples\hinde\agents\driver-route-4.json
Two models:       closure test run examples\hinde\debate-catalysis.toml ^
                      --agent "proponent=uv run --no-project examples\hinde\agents\model_agent.py --model qwen2.5:3b" ^
                      --agent "sceptic=uv run --no-project examples\hinde\agents\model_agent.py --model llama3.2:3b"
                  (model_agent.py talks to a local Ollama server, or with --api openai to any
                  OpenAI-compatible server)
Update:           closure update

What is installed, in %LOCALAPPDATA%\Programs\Closure:
  bin\closure.exe          the command line: up, test, update, ...
  bin\closure-server.exe   the city's host; `closure up` runs it on 127.0.0.1 only
  bin\web\                 the web client the host serves
  bin\uv.exe               runs the Python tools of the examples and the extensions
  examples\hinde\          tests: a bus route checked by the finance extension, an accountant
                           whose payments the finance extension assesses, and debates
  wheels\                  the finance extension (dcat-ap-plus-finance, MIT licence)
  tools\, python\          where the finance extension and its Python are installed, apart
                           from any uv tools of your own; bin\dcat-ap-plus-finance.exe runs it
  finance-install.log      what uv said when it installed the finance extension

Nothing is sent anywhere by Closure, except `closure update`, which reads
https://groupbench.com/download/closure/latest.json and, when there is a newer release,
downloads its installer and checks its SHA-256 before running it. Installing the finance
extension (an option of the installer) downloads Python 3.13 and the extension's
dependencies once, from python-build-standalone and PyPI.

Closure is free software under the GNU Affero General Public License, version 3 or later
(LICENSE.txt). Its source: https://github.com/fullscreen-triangle/closure
How it works: https://groupbench.com/story/products/14-closure.html
