"""Cursor MCP entry for the live editor.

wsl.exe block-buffers stdout until the process exits. Cursor keeps stdin open,
so an MCP handshake run through wsl.exe never arrives and the server stays on
Connecting. This process speaks MCP on Windows and forwards graph tools to the
editor control socket.
"""

import json
import socket
import sys

HOST = "127.0.0.1"
PORT = 9876

TOOLS = [
    {
        "name": "layout_cluster",
        "description": "Run cluster micro-layout on the live Atomic editor. The window turns green for a few seconds.",
        "inputSchema": {
            "type": "object",
            "properties": {
                "project_path": {"type": "string"},
                "save": {"type": "boolean", "default": False},
            },
        },
    },
    {
        "name": "apply_layout",
        "description": "Apply hull positions on the live Atomic editor.",
        "inputSchema": {
            "type": "object",
            "properties": {
                "project_path": {"type": "string"},
                "positions": {"type": "object"},
                "save": {"type": "boolean", "default": False},
            },
            "required": ["positions"],
        },
    },
    {
        "name": "add_node",
        "description": "Add a node on the live Atomic editor.",
        "inputSchema": {
            "type": "object",
            "properties": {
                "project_path": {"type": "string"},
                "node": {"type": "object"},
                "save": {"type": "boolean", "default": False},
            },
            "required": ["node"],
        },
    },
    {
        "name": "connect_nodes",
        "description": "Connect two ports on the live Atomic editor.",
        "inputSchema": {
            "type": "object",
            "properties": {
                "project_path": {"type": "string"},
                "from_node_id": {"type": "string"},
                "from_port_id": {"type": "string"},
                "to_node_id": {"type": "string"},
                "to_port_id": {"type": "string"},
                "edge_kind": {"type": "string", "enum": ["data", "exec"], "default": "data"},
                "save": {"type": "boolean", "default": False},
            },
            "required": ["from_node_id", "from_port_id", "to_node_id", "to_port_id"],
        },
    },
]


def read_message():
    while True:
        line = sys.stdin.buffer.readline()
        if line == b"":
            return None
        stripped = line.strip()
        if not stripped:
            continue
        if stripped.startswith(b"{"):
            return json.loads(stripped)
        if stripped.lower().startswith(b"content-length:"):
            length = int(stripped.split(b":", 1)[1].strip())
            while True:
                blank = sys.stdin.buffer.readline()
                if blank in (b"\r\n", b"\n", b""):
                    break
            return json.loads(sys.stdin.buffer.read(length))


def write_message(msg):
    sys.stdout.buffer.write(json.dumps(msg).encode() + b"\n")
    sys.stdout.buffer.flush()


def forward(name, arguments):
    payload = json.dumps({"op": "tool", "name": name, "arguments": arguments or {}}) + "\n"
    with socket.create_connection((HOST, PORT), timeout=8) as sock:
        sock.sendall(payload.encode())
        data = b""
        while b"\n" not in data:
            chunk = sock.recv(4096)
            if not chunk:
                break
            data += chunk
    line = data.decode().split("\n", 1)[0]
    parsed = json.loads(line) if line else {"ok": False, "error": "empty reply"}
    if not parsed.get("ok"):
        raise RuntimeError(line or "editor rejected the tool")
    return line


def handle(msg):
    method = msg.get("method") or ""
    params = msg.get("params") or {}
    if method == "initialize":
        version = params.get("protocolVersion") or "2024-11-05"
        return {
            "protocolVersion": version,
            "capabilities": {"tools": {}},
            "serverInfo": {"name": "atomic-desktop-relay", "version": "0.7.0"},
        }
    if method == "tools/list":
        return {"tools": TOOLS}
    if method == "tools/call":
        name = params.get("name") or ""
        try:
            text = forward(name, params.get("arguments") or {})
            return {"content": [{"type": "text", "text": text}]}
        except Exception as exc:
            return {
                "content": [{"type": "text", "text": str(exc)}],
                "isError": True,
            }
    if method in ("ping", "notifications/initialized"):
        return {}
    raise RuntimeError(f"unknown method {method}")


def main():
    while True:
        msg = read_message()
        if msg is None:
            return
        if "id" not in msg:
            continue
        try:
            result = handle(msg)
            write_message({"jsonrpc": "2.0", "id": msg["id"], "result": result})
        except Exception as exc:
            write_message(
                {
                    "jsonrpc": "2.0",
                    "id": msg["id"],
                    "error": {"code": -32603, "message": str(exc)},
                }
            )


if __name__ == "__main__":
    main()
