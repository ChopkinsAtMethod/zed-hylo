"""Compare an installed Hylo language server with the Cargo build."""

import argparse
import json
import os
from pathlib import Path
from queue import Empty, Queue
from shutil import which
import subprocess
import sys
from threading import Thread
from time import monotonic


ROOT = Path(__file__).resolve().parents[1]
TIMEOUT = 10


class Session:
    def __init__(self, process):
        self.process = process
        self.messages = Queue()
        self.request_id = 0
        Thread(target=self.read_messages, daemon=True).start()

    def read_messages(self):
        stream = self.process.stdout
        try:
            while True:
                headers = {}
                for line in iter(stream.readline, b"\r\n"):
                    if not line:
                        raise EOFError("language server closed stdout")
                    key, value = line.decode("ascii").split(":", 1)
                    headers[key.lower()] = value.strip()
                payload = stream.read(int(headers["content-length"]))
                self.messages.put(json.loads(payload))
        except (OSError, EOFError, KeyError, ValueError) as error:
            self.messages.put(error)

    def send(self, **message):
        payload = json.dumps({"jsonrpc": "2.0", **message}).encode("utf-8")
        header = f"Content-Length: {len(payload)}\r\n\r\n".encode("ascii")
        self.process.stdin.write(header + payload)
        self.process.stdin.flush()

    def request(self, method, params=None):
        self.request_id += 1
        self.send(id=self.request_id, method=method, params=params)
        deadline = monotonic() + TIMEOUT
        while monotonic() < deadline:
            try:
                response = self.messages.get(timeout=max(0, deadline - monotonic()))
            except Empty:
                break
            if isinstance(response, Exception):
                raise RuntimeError(f"{method}: {response}") from response
            if "method" in response and "id" in response:
                if response["method"] == "workspace/configuration":
                    self.send(id=response["id"], result=[None] * len(response["params"]["items"]))
                else:
                    self.send(
                        id=response["id"], error={"code": -32601, "message": "Unsupported request"},
                    )
            elif response.get("id") == self.request_id:
                if "error" in response:
                    raise RuntimeError(f"{method}: {response['error']}")
                return response["result"]
        raise RuntimeError(f"{method}: no response after {TIMEOUT} seconds")

    def open_document(self, path, source):
        document = {"uri": path.as_uri(), "languageId": "hylo", "version": 1, "text": source}
        self.send(method="textDocument/didOpen", params={"textDocument": document})

    def errors(self, path):
        report = self.request("textDocument/diagnostic", {"textDocument": {"uri": path.as_uri()}})
        return [item for item in report["items"] if item.get("severity", 1) == 1]


def position(source, anchor, symbol):
    for index, line in enumerate(source.splitlines()):
        if anchor in line:
            column = line.index(symbol, line.index(anchor))
            return {"line": index, "character": len(line[:column].encode("utf-16-le")) // 2}
    raise ValueError(f"missing smoke-test anchor {anchor!r}")


def location_parameters(path, source, anchor, symbol):
    return {"textDocument": {"uri": path.as_uri()}, "position": position(source, anchor, symbol)}


def at_definition(result, destination, line):
    if not result:
        return False
    locations = result if isinstance(result, list) else [result]
    for location in locations:
        uri = location.get("targetUri", location.get("uri"))
        selection = location.get("targetSelectionRange", location.get("range"))
        if uri == destination.as_uri() and selection and selection["start"]["line"] == line:
            return True
    return False


def report(label, passed):
    print(f"{'PASS' if passed else 'GAP '} {label}")


def probe(session):
    session.request("initialize", {
        "processId": None,
        "rootUri": ROOT.as_uri(),
        "workspaceFolders": [{"uri": ROOT.as_uri(), "name": ROOT.name}],
        "capabilities": {"textDocument": {
            "diagnostic": {"dynamicRegistration": False},
            # Zed requests full semantic tokens and omits the optional range field.
            "semanticTokens": {
                "requests": {"full": {"delta": True}},
                "tokenTypes": ["type", "function"],
                "tokenModifiers": ["declaration"],
                "formats": ["relative"],
            },
        }},
    })
    session.send(method="initialized", params={})

    app = ROOT / "Sources/App/main.hylo"
    echo = ROOT / "Sources/Echo/main.hylo"
    tests = ROOT / "Tests/main.hylo"
    text_io = ROOT / "Sources/TextIO/Text.hylo"
    native = ROOT / "Sources/TextIO/Native.hylo"
    sources = {path: path.read_text(encoding="utf-8") for path in (app, echo, tests, text_io, native)}
    for path, source in sources.items():
        session.open_document(path, source)

    for path in (app, echo, tests):
        errors = session.errors(path)
        report(f"Accepts compiler-valid {path.relative_to(ROOT)}", not errors)
        for item in errors:
            line = item["range"]["start"]["line"] + 1
            print(f"      line {line} {item['message']}")
        if errors:
            raise RuntimeError(f"unexpected errors in {path.relative_to(ROOT)}")

    call = location_parameters(app, sources[app], "writeLine(text: greeting", "writeLine")
    hover = session.request("textDocument/hover", call)
    contents = json.dumps(hover.get("contents")) if hover else ""
    report("Hover resolves the imported writeLine parameter type", "Utf8Text" in contents)

    definition = session.request("textDocument/definition", call)
    declaration = position(sources[text_io], "fun writeLine(", "writeLine")
    report("Go to Definition opens TextIO.writeLine", at_definition(definition, text_io, declaration["line"]))

    call = location_parameters(text_io, sources[text_io], "precondition(nativeWriteLine(", "nativeWriteLine")
    definition = session.request("textDocument/definition", call)
    declaration = position(sources[native], "fun nativeWriteLine(", "nativeWriteLine")
    report("Go to Definition opens the extern in Native.hylo", at_definition(definition, native, declaration["line"]))

    control = ROOT / "LspControl.hylo"
    control_source = (
        "fun one() -> Int { 1 }\n"
        "public fun main() {\n"
        "  let value = one()\n"
        "  let broken: Int = true\n"
        "}\n"
    )
    session.open_document(control, control_source)
    errors = session.errors(control)
    if not any("Bool" in item["message"] and "Int" in item["message"] for item in errors):
        raise RuntimeError("the server missed the intentional Bool-to-Int type error")
    report("Reports an intentional Bool-to-Int type error", True)

    call = location_parameters(control, control_source, "let value = one", "one")
    hover = session.request("textDocument/hover", call)
    if not hover or "Int" not in json.dumps(hover.get("contents")):
        raise RuntimeError("the server missed the Int return type on a same-file call")
    report("Hover resolves a same-file function", True)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--server", type=Path, help="path to a language server executable")
    args = parser.parse_args()

    try:
        server = args.server if args.server is not None else which("hylo-language-server")
        if server is None:
            raise FileNotFoundError("hylo-language-server was not found on PATH")
        server = Path(server).expanduser().resolve()
        if not server.is_file() or not os.access(server, os.X_OK):
            raise ValueError(f"language server is not an executable file: {server}")
        print(f"Language server: {server}", flush=True)
        subprocess.run(["cargo", "build", "--locked"], cwd=ROOT, check=True)
        with subprocess.Popen(
            [server, "--stdio", "--log-level", "critical"],
            cwd=ROOT,
            stdin=subprocess.PIPE,
            stdout=subprocess.PIPE,
        ) as process:
            try:
                session = Session(process)
                probe(session)
                session.request("shutdown")
                session.send(method="exit")
                if process.wait(timeout=TIMEOUT) != 0:
                    raise RuntimeError(f"language server exited with status {process.returncode}")
            finally:
                if process.poll() is None:
                    process.kill()
    except (OSError, RuntimeError, ValueError, KeyError, subprocess.SubprocessError) as error:
        print(f"ERROR {error}", file=sys.stderr)
        return 1
    return 0


if __name__ == "__main__":
    sys.exit(main())
