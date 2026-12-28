# Purpose: Deterministic stdio LSP peer used only by isolated process tests.
import json
import os
import sys
import time


def send(value):
    body = json.dumps({"jsonrpc": "2.0", **value}).encode()
    sys.stdout.buffer.write(f"Content-Length: {len(body)}\r\n\r\n".encode() + body)
    sys.stdout.buffer.flush()


def read():
    length = 0
    while True:
        line = sys.stdin.buffer.readline()
        if not line:
            return None
        if line == b"\r\n":
            return json.loads(sys.stdin.buffer.read(length))
        if line.lower().startswith(b"content-length:"):
            length = int(line.split(b":")[1])


def diagnostics(document):
    send({
        "method": "textDocument/publishDiagnostics",
        "params": {
            "uri": document["uri"],
            "version": document["version"],
            "diagnostics": [{
                "range": {"start": {"line": 0, "character": 0}, "end": {"line": 0, "character": 2}},
                "severity": 2,
                "message": "Test warning",
            }],
        },
    })


mode = sys.argv[1] if len(sys.argv) > 1 else "normal"
registered = mode != "configuration-registration"
pending_document = None
with open("pid", "w") as output:
    output.write(str(os.getpid()))
while (message := read()) is not None:
    method = message.get("method", "")
    with open("methods", "a", newline="\n") as output:
        output.write(method + "\n")
    if method == "initialize":
        if mode == "busy":
            time.sleep(0.3)
        if mode == "crash":
            sys.exit(3)
        if mode == "malformed":
            sys.stdout.buffer.write(b"Content-Length: invalid\r\n\r\n")
            sys.stdout.buffer.flush()
            continue
        send({
            "id": message["id"],
            "result": {
                "capabilities": {
                    "textDocumentSync": 2,
                    "hoverProvider": mode != "unsupported",
                    "definitionProvider": True,
                    "completionProvider": {},
                },
            },
        })
    elif method == "initialized" and mode == "configuration-registration":
        send({
            "id": "registration",
            "method": "client/registerCapability",
            "params": {"registrations": [{"id": "configuration", "method": "workspace/didChangeConfiguration"}]},
        })
    elif message.get("id") == "registration":
        if "error" in message:
            sys.exit(3)
        registered = True
        if pending_document:
            diagnostics(pending_document)
            pending_document = None
    elif method in ("textDocument/didOpen", "textDocument/didChange"):
        doc = message["params"]["textDocument"]
        if registered:
            diagnostics(doc)
        else:
            pending_document = doc
    elif method == "textDocument/hover":
        send({"id": message["id"], "result": {"contents": {"kind": "markdown", "value": "`symbol`"}}})
    elif method == "textDocument/completion":
        send({
            "id": message["id"],
            "result": [{"label": "completed", "detail": "function", "documentation": "Test documentation", "kind": 3}],
        })
    elif method == "textDocument/definition":
        send({
            "id": message["id"],
            "result": {
                "uri": message["params"]["textDocument"]["uri"],
                "range": {"start": {"line": 0, "character": 0}, "end": {"line": 0, "character": 2}},
            },
        })
    elif method == "shutdown" and mode == "shutdown-crash":
        sys.exit(3)
    elif method == "shutdown" and mode != "hang":
        send({"id": message["id"], "result": None})
    elif method == "exit" and mode != "hang":
        break
