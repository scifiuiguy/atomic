# Cursor as stand-in 3OS agent (Phase 0.5)

Use **Cursor** + **`atomic-mcp`** to exercise editor layout and graph mutations before the 3OS kernel hosts agents.

## Wire MCP

With the editor container running, Cursor talks to `tools/desktop_relay_mcp.py`. That process forwards `layout_cluster`, `apply_layout`, `add_node`, and `connect_nodes` to the live editor on `127.0.0.1:9876`. The repo `.cursor/mcp.json` is that connection:

```json
{
  "mcpServers": {
    "atomic": {
      "command": "C:\\Python313\\python.exe",
      "args": ["-u", "F:\\Atomic\\tools\\desktop_relay_mcp.py"]
    }
  }
}
```

`wsl.exe` holds the MCP handshake until the process exits, and Cursor keeps the pipe open, so launching `atomic-mcp` through `wsl.exe` stays on Connecting. The Windows relay answers the handshake itself.

A file-backed `atomic-mcp` on the host, with no `ATOMIC_CONTROL_ADDR`, still edits the project on disk and does not move the live window.

## Playbook

1. **Open project** — e.g. `devlog/samples/ir_smoke.3vplproj`.
2. **`layout_cluster`** — runs flow-tier Y + crossing optimizer; writes `layout_hint` on each hull.
3. **`apply_layout`** — optional manual nudge (`positions`: `{ "sensor": [x,y,z], ... }`).
4. **`add_node` / `connect_nodes`** — IR-first edits; `save` defaults to true.
5. **Desktop check** — `cargo run -p atomic-editor --release -- devlog/samples/ir_smoke.3vplproj` (Space = pulse steps, `L` = re-layout).
6. **Quest bundle** — `atomic export-quest <project>` then push to headset ([`quest/README.md`](../../quest/README.md)).

## Smoke script (agent or human)

| Step | MCP tool | Expect |
|------|----------|--------|
| 1 | `validate_project` | `status: ok` |
| 2 | `layout_cluster` | `hull_positions` for every node |
| 3 | `apply_layout` with small X offset on one hull | layout JSON updates |
| 4 | `transpile_project` `stub_py` | artifacts emitted |

Macro cluster placement (3OS matrix / telekinesis) stays out of scope — only **micro** layout inside one folder graph.

## Related

- [`docs/AGENT_MCP.md`](../AGENT_MCP.md) — full tool catalog
- [`docs/CLUSTER_LAYOUT.md`](../CLUSTER_LAYOUT.md) — layout contract (gate **B**)