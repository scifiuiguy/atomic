# Cursor as stand-in 3OS agent (Phase 0.5)

Use **Cursor** + **`atomic-mcp`** to exercise editor layout and graph mutations before the 3OS kernel hosts agents.

## Wire MCP

```json
{
  "mcpServers": {
    "atomic": {
      "command": "/path/to/atomic/target/release/atomic-mcp",
      "env": {
        "ATOMIC_REPO_ROOT": "/path/to/atomic",
        "FORMA_BIN": "/path/to/atomic/tools/forma/target/release/forma"
      }
    }
  }
}
```

On Windows, use `.exe` paths. Save as `.cursor/mcp.json` in the repo (or merge into user MCP settings).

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