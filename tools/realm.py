#!/usr/bin/env python3
"""Test client for the payload in a running realm, without the app, over `adb forward`:

    adb forward tcp:15000 vsock:100:5555
    tools/realm.py ready
    tools/realm.py attest evidence.json
    tools/realm.py deliver
    tools/realm.py chat "What is Arm CCA?"

Like the app, it is not trusted: it relays messages and never sees the model's key.
The messages are in docs/vm-messages.md. Needs cbor2."""

import argparse
import base64
import json
import os
import socket
import ssl
import struct
import sys
import time
import urllib.error
import urllib.request
from pathlib import Path

import cbor2

ROOT = Path(__file__).resolve().parents[1]
TAG_BYTES = 16
CHAT_TEMPLATE = "<|im_start|>user\n{}<|im_end|>\n<|im_start|>assistant\n<think>\n\n</think>\n\n"


class Payload:
    """One connection to the payload."""

    def __init__(self, port: int, helper: bool):
        target = "tcp:5100" if helper else "vsock:100:5555"
        try:
            self.socket = socket.create_connection(("127.0.0.1", port), timeout=300)
        except OSError as error:
            sys.exit(f"Cannot connect to port {port} ({error}). Run: adb forward tcp:{port} {target}")
        self.stream = self.socket.makefile("rb")
        if helper:
            self.ask("connect")

    def ask(self, request_type: str, on_text=None, **fields) -> dict:
        """Sends a request and returns its `ok` reply. `data` replies go to `on_text`."""
        body = cbor2.dumps({"type": request_type, **fields})
        try:
            self.socket.sendall(struct.pack(">I", len(body)) + body)
            while True:
                reply = cbor2.loads(self._read(struct.unpack(">I", self._read(4))[0]))
                if reply["type"] == "error":
                    sys.exit(f"The payload refused `{request_type}`: {reply['message']}")
                if reply["type"] == "ok":
                    return reply
                on_text(reply["text"])
        except OSError as error:
            sys.exit(f"The payload closed the connection: {error}. Is the realm running?")

    def _read(self, size: int) -> bytes:
        data = self.stream.read(size)
        if len(data) != size:
            raise ConnectionError("no answer")
        return data


class Server:
    """The delivery server's HTTP API (docs/server-api.md)."""

    def __init__(self, url: str, ca_file: Path):
        self.url = url
        self.context = ssl.create_default_context(cafile=ca_file)

    def open(self, path: str, body: dict | None = None, headers: dict | None = None):
        request = urllib.request.Request(self.url + path, headers=headers or {})
        if body is not None:
            request.data = json.dumps(body).encode()
            request.add_header("Content-Type", "application/json")
        try:
            return urllib.request.urlopen(request, context=self.context, timeout=60)
        except urllib.error.HTTPError as error:
            sys.exit(f"The server answered {error.code}: {error.read().decode(errors='replace')}")
        except urllib.error.URLError as error:
            sys.exit(f"Cannot reach the server at {self.url}: {error.reason}")

    def post(self, path: str, body: dict) -> dict:
        with self.open(path, body) as response:
            return json.load(response)


def evidence_json(token: bytes) -> dict:
    return {"format": "cca-token", "token": base64.b64encode(token).decode()}


def attest(payload: Payload, path: Path) -> None:
    """Saves evidence over a random nonce, to look at it or to approve the realm."""
    reply = payload.ask("attest", nonce=os.urandom(32))
    path.write_text(json.dumps(evidence_json(reply["token"]), indent=2) + "\n")
    print(f"Saved evidence to {path}")


def deliver(payload: Payload, server: Server) -> None:
    """Runs one delivery. The server releases the key only if it accepts the realm's evidence."""
    with server.open("/manifest") as response:
        signed_manifest = response.read()
    # Only the payload checks the manifest's signature. These fields just steer the transfer.
    manifest = cbor2.loads(cbor2.loads(signed_manifest).value[2])
    model = {"model_id": manifest["model_id"], "version": manifest["version"]}

    session = server.post("/challenge", model)
    evidence = payload.ask("attest", nonce=base64.b64decode(session["nonce"]))
    answer = server.post("/attest", {
        "session_id": session["session_id"],
        "evidence": evidence_json(evidence["token"]),
        "ephemeral_public_key": base64.b64encode(evidence["public_key"]).decode(),
    })
    print("Attested: the server released the key")

    release = base64.b64decode(answer["release"])
    index = payload.ask("provision", manifest=signed_manifest, release=release)["next_index"]
    segment_bytes = manifest["chunk_bytes"] + TAG_BYTES
    count = -(-manifest["size"] // manifest["chunk_bytes"])
    start = time.monotonic()
    with server.open("/model", headers={"Range": f"bytes={index * segment_bytes}-"}) as response:
        while index < count:
            segment = response.read(segment_bytes)
            index = payload.ask("chunk", index=index, final=index == count - 1, ciphertext=segment)["next_index"]
            print(f"\rSegment {index} of {count}", end="", flush=True)
    seconds = time.monotonic() - start
    print(f"\nDelivered and loaded {model['model_id']} version {model['version']}: "
          f"{manifest['size']} bytes in {seconds:.1f} s")


def chat(payload: Payload, prompt: str, max_tokens: int) -> None:
    """Prints the answer as it arrives, then its speed. Uses Qwen3's chat template."""
    times = []

    def on_text(text: bytes) -> None:
        times.append(time.monotonic())
        sys.stdout.buffer.write(text)
        sys.stdout.flush()

    payload.ask("prompt", on_text, prompt=CHAT_TEMPLATE.format(prompt), max_tokens=max_tokens)
    print()
    if len(times) > 1:
        print(f"{len(times)} tokens, {(len(times) - 1) / (times[-1] - times[0]):.1f} tokens/s")


def main() -> None:
    parser = argparse.ArgumentParser(description="Talks to the payload in a running realm.")
    parser.add_argument("--port", type=int, default=15000, help="local port of adb forward (default 15000)")
    parser.add_argument("--helper", action="store_true", help="go through the realm helper, as the app does")
    commands = parser.add_subparsers(dest="command", required=True)
    commands.add_parser("ready", help="check that the payload answers")
    save = commands.add_parser("attest", help="save evidence from the realm")
    save.add_argument("evidence", type=Path, help="JSON file to write")
    delivery = commands.add_parser("deliver", help="deliver the server's model to the realm")
    delivery.add_argument("--server", default="https://127.0.0.1:8443")
    delivery.add_argument("--ca", type=Path, default=ROOT / "ca/out/ca.crt", help="CA of the server's certificate")
    ask = commands.add_parser("chat", help="ask the model one question")
    ask.add_argument("prompt")
    ask.add_argument("--max-tokens", type=int, default=256)
    args = parser.parse_args()

    payload = Payload(args.port, args.helper)
    if args.command == "ready":
        payload.ask("ready")
        print("The payload is ready")
    elif args.command == "attest":
        attest(payload, args.evidence)
    elif args.command == "deliver":
        deliver(payload, Server(args.server, args.ca))
    else:
        chat(payload, args.prompt, args.max_tokens)


if __name__ == "__main__":
    main()
