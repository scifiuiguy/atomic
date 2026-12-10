# Atomic MCP (`atomic-mcp`)

Phase **0.1** glyph tools + Phase **0.5** graph editor tools over **stdio MCP** (Content-Length framed JSON-RPC).

## Run

```bash
cargo build --release -p atomic-mcp
./target/release/atomic-mcp
```

Set `FORMA_BIN` to the forma CLI (see [`BUILD.md`](BUILD.md)). Cache root defaults to `.atomic/cache/glyphs/` under `ATOMIC_REPO_ROOT` (repo root).

## Tools

| Tool | Purpose |
|------|---------|
| `generate_glyph` | One `symbol_id` → cached `.glb` + `.3glyph` paths |
| `generate_glyph_batch` | Manifest path or `symbols[]`; bounded parallelism |
| `list_tools` | Same catalog as `tools/list` |
| `validate_project` | Project-mode validation (`.3vplproj` + linked `.3vpl`) |
| `transpile_project` | IR normalize + graph sync + transpile backends (`stub_py`, `python_bpy`, …) |
| `layout_cluster` | Micro-layout solver → `layout_hint` on hulls (Phase 0.5) |
| `apply_layout` | Apply explicit hull positions map |
| `add_node` | Append node (IR-first when `ir` present) |
| `connect_nodes` | Add data/exec edge between ports |

Schemas: [`docs/skills/`](skills/).

## Cursor

```json
{
  "mcpServers": {
    "atomic": {
      "command": "C:/path/to/atomic/target/release/atomic-mcp.exe",
      "env": {
        "FORMA_BIN": "C:/path/to/atomic/tools/forma/target/release/forma.exe",
        "ATOMIC_REPO_ROOT": "C:/path/to/atomic"
      }
    }
  }
}
```

Replace `C:/path/to/atomic` with your clone. On Windows, forward slashes work in JSON; escaped backslashes are fine too.

Cursor stand-in playbook: [`docs/dev/CURSOR_AS_3OS_AGENT.md`](dev/CURSOR_AS_3OS_AGENT.md).

Until 3OS hosts local agents, this server is the canonical agent surface for graph/glyph work in dev — see [`IMPLEMENTATION_PLAN.md`](../IMPLEMENTATION_PLAN.md#agent-mcp-bridge).