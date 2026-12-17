# 🗺️ Atomic: Implementation Roadmap & Versioning Lifecycle

This roadmap moves **Atomic** from an empty product tree to **v1.0.0**: a demonstrable 3D VPL running on a developer **RTX 3070** workstation with **two Windows VMs** (each hosting a DCC app), **one volume-manager container** (Atomic + 3OS composition), and **Meta Quest 2** viewing the stream via **CloudXR**.

Phases are **dependency-ordered**. Patch releases (`v0.x.y`) land only when the stated gate passes; we do not skip version numbers to “reserve” future work.

```text
v0.0.1 scaffold → v0.1.0 forma glyphs & devlog captures → v0.2 formats → v0.3 IR
    → v0.4 bpy → v0.5 editor runtime → v0.6 Docker VM → v0.7 3OS embed
    → v0.8 VM agent → v0.9 dual DCC/USD → v1.0.0 CloudXR + Quest 2 (laptop prototype)
```

<b>Devlog priority:</b> Phase <b>0.1</b> ships shareable screenshots/GIFs of origami node-glyphs before the full VPL file stack exists.

<b>Headset testing:</b> <b>CloudXR</b> is the production stream at <b>v1.0.0</b>, but you can wear <b>Quest 2</b> in every phase from <b>0.1</b> onward via a documented <a href="#quest-testing-ladder">pre-CloudXR ladder</a> (sideloaded viewers → 3OS Quest harness → interim PCVR stream).

**North-star demo at v1.0.0:** Wear Quest 2 → see the composited 3OS/Atomic volume → select an asset in **VM #1** → open or create a bound `.3vplproj` → edit iconographic nodes in XR (3OS selection model) → hot-reload transpiled script in that DCC → see execution pulses in the graph → confirm **VM #2** (second DCC) is reachable with a second binding or shared USD stage smoke test in the same session → **capstone:** press the agent <b>MIC</b>, speak a graph edit request, hear a bidirectional voice reply, and see <b>new Atomic nodes</b> appear in the live volume (see <a href="#voice-agent-v100">voice agent integration</a>).

Post-**v1.0.0** work (Puget **multi-seat MVP**, full **3OS Bay**, agent layout, extra hosts) is listed in the <a href="#parking-lot-post-v100">parking lot</a> — not part of this plan’s semver bar.

<hr style="border: 1px solid gray;">

<a id="related-repos"></a>
<details>
<summary><b>🔗 Related repositories &amp; version pins</b></summary>
<hr style="border: 1px solid gray;">

| Repo | Role in this plan |
|------|-------------------|
| <b><a href="https://github.com/scifiuiguy/3OS">3OS</a></b> | Volume interaction, workspace containers, kernel ABI consumed by the volume-manager image. Ships the <b>agent widget</b> (Quest mic capture today; placeholder demo audio until the <a href="#voice-agent-v100">v1.0 voice milestone</a>). |
| <b><a href="https://github.com/scifiuiguy/3OS_Unity">3OS_Unity</a></b> | Reference for Quest-side hosting patterns; Atomic may consume 3OS via container stream first, then thin Quest client. |
| <b><a href="https://github.com/wrong-nebula/forma">forma</a></b> | Internal glyph generation (CLI / MCP); vendored or submodule under <code>tools/forma/</code>. |

Document the <b>minimum 3OS tag</b> each Atomic release was validated against in <code>docs/COMPAT.md</code> (created in Phase 0.0).

</details>

<hr style="border: 1px solid gray;">

<a id="v100-acceptance-criteria-definition-of-done"></a>
<details>
<summary><b>✅ v1.0.0 acceptance criteria (definition of done)</b></summary>
<hr style="border: 1px solid gray;">

All items must pass on the <b>prototype hardware</b> target:

| # | Criterion |
|---|-----------|
| 1 | <b>Host:</b> single machine with <b>RTX 3070</b> (8 GB VRAM budget acknowledged; VMs and container co-exist per documented GPU partitioning). |
| 2 | <b>VM #1</b> and <b>VM #2:</b> separate Windows guests, each with GPU passthrough or equivalent partition sufficient for one interactive DCC (see Phase 0.9 for default pair: <b>Blender</b> + <b>Unity</b>). |
| 3 | <b>Volume manager:</b> one <b>Docker</b> (or podman) image on the Linux host running <b>3OS volume composition + Atomic editor runtime</b>. |
| 4 | <b>Streaming:</b> <b>CloudXR</b> (or documented equivalent NVIDIA XR streaming stack) delivers the composited volume to <b>Meta Quest 2</b>. |
| 5 | <b>Authoring:</b> open <code>.3vpl</code> / <code>.3vplproj</code>, manipulate nodes using <b>3OS control semantics</b> (not a parallel raycast UI). |
| 6 | <b>Execution:</b> transpile at least one <b>universal-IR</b> graph to a host script, <b>push over IPC</b> to VM #1, run on DCC main thread without crash. |
| 7 | <b>Telemetry:</b> frame-batched <b>execution pulse</b> (or stub pulse tied to real tick) visible on the graph in the streamed volume. |
| 8 | <b>USD:</b> both VMs participate in a <b>documented OpenUSD</b> handshake (shared export path, live prim path in binding, or agreed file-based sync). |
| 9 | <b>Glyphs:</b> new node type receives a default <b>forma-backed</b> semi-transparent origami-style glyph (cached). |
| 10 | <b>Repro:</b> <code>docs/PROTOTYPE_RUNBOOK.md</code> lets a second developer replay the demo in &lt; 4 hours (fresh VMs except). |
| 11 | <b>Parallelism:</b> dual-VM + container + CloudXR path uses <b>concurrent</b> IPC and per-frame batched telemetry (no serial “one VM at a time” hot path); posture documented in <code>docs/PARALLELISM.md</code>. |
| 12 | <b>Display cadence:</b> telemetry batching and snapshot handoff use <code>display_refresh_hz</code> (default <b>72</b> for Quest 2); changing refresh for a future HMD does not require re-architecting Atomic’s loop. |
| 13 | <b>Voice agent + graph:</b> with CloudXR session active, <b>MIC</b> on Quest → PC <b>STT</b> → agent API → spoken reply via <b>NVIDIA NIM</b> (in <b>3OS</b>) <b>and</b> at least one <b>voice-requested node</b> created through Atomic’s <a href="#voice-agent-v100">node creation API</a> (visible in streamed volume within one refresh frame batch). |

</details>

<hr style="border: 1px solid gray;">

<a id="parallelism-default"></a>
<details>
<summary><b>⚡ Parallelism &amp; concurrency (project default)</b></summary>
<hr style="border: 1px solid gray;">

<p>Atomic should <b>use concurrency and parallelism whenever work is independent</b>, by default—not as a late optimization. The prototype stack is inherently <b>multi-process</b> (2× Windows VMs + Linux volume-manager container + CloudXR + Quest client); design every in-process subsystem so it does not serialize that natural parallelism.</p>

<p><b>Document</b> rules and anti-patterns in <code>docs/PARALLELISM.md</code> (Phase 0.0). Each phase below includes a <b>Parallelism &amp; concurrency</b> panel with phase-specific CPU/GPU expectations.</p>

<table>
<thead><tr><th>Layer</th><th>Default approach</th></tr></thead>
<tbody>
<tr><td><b>Processes</b></td><td>Never block the volume manager on a single VM; talk to VM #1 and VM #2 with <b>concurrent</b> IPC sessions. DCC GPU work stays inside each VM.</td></tr>
<tr><td><b>CPU</b></td><td><b>Thread pools</b> / work-stealing for transpile, validation, layout, glyph batch jobs, telemetry encode, USD file I/O. <b>Async I/O</b> for disk and network; avoid blocking the render or input paths.</td></tr>
<tr><td><b>GPU</b></td><td><b>Volume manager</b> owns compositing, graph drawing, and (with CloudXR) encode—use the GPU for instanced node draws and pulse updates where possible. <b>Overlap</b> CPU graph mutation (double-buffer / RCU snapshot) with GPU frame submission.</td></tr>
<tr><td><b>Frame cadence</b></td><td>Align bursty work to <b>frame boundaries</b> driven by a configurable <b>display refresh</b> (<code>display_refresh_hz</code>)—<b>72 Hz default</b> for Quest 2 v1.0.0, not hardcoded in logic. One telemetry batch per displayed frame, one graph snapshot handoff per frame—not per node or per RPC. Faster HMDs (90 / 120 / 144 Hz+) only require config + encoder/bitrate profiles, not a timing rewrite.</td></tr>
<tr><td><b>Serial zones (explicit)</b></td><td>DCC <b>main-thread</b> mutation only (see <code>HOST_THREADING.md</code>). Holds graph writer lock briefly; readers use immutable snapshots. Never call <code>bpy</code> / Unity API from pool threads.</td></tr>
</tbody>
</table>

</details>

<hr style="border: 1px solid gray;">

<a id="agent-mcp-bridge"></a>
<details>
<summary><b>🤖 Agent bridge: Atomic MCP ↔ 3OS</b></summary>
<hr style="border: 1px solid gray;">

<p><b>3OS</b> is expected to host <b>local agents</b> (avatars / tool-using assistants) that call into language and app tooling. <b>Atomic</b> exposes an <b>MCP server</b> (<code>atomic-mcp</code>) so those agents can operate on graphs—glyphs, layout, validate, transpile, bind—without bespoke per-agent plugins.</p>

<table>
<thead><tr><th>Component</th><th>Role</th></tr></thead>
<tbody>
<tr><td><code>atomic-mcp</code></td><td>In-repo <b>Model Context Protocol</b> server; canonical tool surface for “agent touches Atomic.” First tool <code>generate_glyph</code> in Phase <b>0.1</b>; grows through editor phases.</td></tr>
<tr><td><b>3OS agent connector</b></td><td>Thin adapter in Phase <b>0.7</b> that registers <code>atomic-mcp</code> tools with whatever <b>3OS agent host API</b> lands in <code>3os_kernel</code> (<code>include/ai/</code> is reserved today). Same tool names whether the caller is 3OS or a dev client.</td></tr>
<tr><td><code>atomic-agent</code> (Windows)</td><td><b>Different thing:</b> per-VM <b>DCC host daemon</b> for script hot-reload (Phase 0.8)—not the spatial “3OS agent.”</td></tr>
</tbody>
</table>

<p><b>Until 3OS implements local agents</b> (not in current 3OS builds), use an <b>agent dev shim</b>:</p>

<ul>
<li>Run <code>atomic-mcp</code> locally (stdio or SSE).</li>
<li>Point <b>Cursor</b> (or another MCP client) at it via project <code>.cursor/mcp.json</code> — documented in <code>docs/dev/CURSOR_AS_3OS_AGENT.md</code>.</li>
<li>During tests and demos, <b>Cursor acts as a stand-in 3OS agent</b>. The MCP server runs <b>in the container</b> and applies tools on the live editor. Cursor connects to that server. A later hand-tracked 3OS client, or a local LLM client, connects to the same server.</li>
<li>When the 3OS agent UI exists, that UI chooses a <b>backend</b> without renaming tools. <b>Phase 0.7</b> reserves both options and implements only the Cursor relay:
<ul>
<li><b>Desktop relay.</b> Hand-tracked input is posted back to a 2D workstation agent. <b>Cursor</b> is the first target. <b>Claude Code</b>, <b>Codex</b>, and <b>Copilot</b> are named slots, each added when that host is in use.</li>
<li><b>Local LLM.</b> The same UI can target a local model. No local runtime is installed in 0.7; the config slot (endpoint, model id) is the preparation.</li>
</ul></li>
</ul>

<p>Specify tool schemas under <code>docs/skills/</code> and <code>docs/AGENT_MCP.md</code>.</p>

</details>

<hr style="border: 1px solid gray;">

<a id="voice-agent-v100"></a>
<details>
<summary><b>🎙️ Voice agent integration (v1.0 capstone; split across 3OS + Atomic)</b></summary>
<hr style="border: 1px solid gray;">

<p><b>Today in 3OS:</b> the spatial <b>agent widget</b> already captures <b>Quest 2 microphone</b> input, but the audio UI is a <b>placeholder demo</b>—captured audio only triggers <b>pre-scripted demo interactions</b>, not real conversation or tooling.</p>

<p><b>v1.0.0 goal:</b> replace that stub with a <b>minimal bidirectional voice chat</b> path wired into the same agent session that mutates Atomic graphs. <b>NVIDIA NIM</b> (speech / voice reply) is implemented in the <b>3OS</b> codebase; <b>node creation</b> is implemented in <b>Atomic</b> via a stable hand-off API (not duplicate graph logic in 3OS).</p>

<table>
<thead><tr><th>Step</th><th>Owner</th><th>Behavior</th></tr></thead>
<tbody>
<tr><td>1</td><td><b>3OS (Quest)</b></td><td>User presses agent <b>MIC</b>; headset streams audio to the PC host (existing capture path; retire demo script dispatcher).</td></tr>
<tr><td>2</td><td><b>3OS (PC)</b></td><td>Host receives stream → <b>speech-to-text</b> → text delivered to the configured <b>agent API</b> (LLM + tool use).</td></tr>
<tr><td>3</td><td><b>Agent skill preset</b></td><td>Documented preset (see <code>docs/skills/</code>) replies with tooling: interpret intent, call Atomic graph operations, return structured results for TTS.</td></tr>
<tr><td>4</td><td><b>3OS (PC)</b></td><td>Agent reply audio synthesized/played via <b>NVIDIA NIM</b>; user hears response in-headset while graph updates land in the composited volume.</td></tr>
<tr><td>5</td><td><b>Atomic</b></td><td><b>Node creation API</b> applies <code>add_node</code> / <code>connect_nodes</code> / glyph + layout hooks on the editor main thread (same semantics as <code>atomic-mcp</code>; callable in-process from the volume manager when 3OS forwards agent tool calls).</td></tr>
</tbody>
</table>

<p><b>Atomic deliverable:</b> <code>AtomicNodeCreationAPI</code> (name TBD) — minimal C ABI or C++ interface exported from the editor runtime, documented in <code>docs/NODE_CREATION_API.md</code>, with JSON request/response shapes aligned to <code>atomic-mcp</code> so 3OS does not fork tool schemas.</p>

<p><b>3OS deliverable (tracked here as a cross-repo milestone):</b> see Phase <b>1.0</b> Task <b>10.6</b>; pin the validating 3OS tag in <code>docs/COMPAT.md</code>.</p>

<p><b>Dev before 3OS NIM lands:</b> continue using the <a href="#agent-mcp-bridge">Cursor shim</a>—typed user text instead of STT—to exercise the same MCP tools and the future node API harness.</p>

</details>

<hr style="border: 1px solid gray;">

<a id="quest-testing-ladder"></a>
<details>
<summary><b>🥽 In-headset testing ladder (pre-CloudXR)</b></summary>
<hr style="border: 1px solid gray;">

<p><b>CloudXR</b> (Phase 1.0) streams the <b>live volume-manager compositor</b> from the RTX 3070 host. Phase <b>0.7</b> does not build or sideload a Quest APK. On-device hand input is confirmed on the CloudXR pose stream (tier 5).</p>

<p>Full playbook: <code>docs/QUEST_TESTING.md</code> (stub in Phase 0.0). Target device: <b>Meta Quest 2</b> @ <code>display_refresh_hz: 72</code> unless noted.</p>

<table>
<thead><tr><th>Tier</th><th>When</th><th>What you see in-headset</th><th>How</th></tr></thead>
<tbody>
<tr><td><b>0 — Flat</b></td><td>0.1+</td><td>Devlog PNG/GIF only</td><td>Social capture; not HMD.</td></tr>
<tr><td><b>1 — Glyph gallery</b></td><td><b>0.1</b> (stretch) / <b>0.5</b></td><td>Semi-transparent origami glyphs in a static cluster; head look + controllers</td><td>Sideload <code>atomic-glyph-gallery.apk</code> — loads baked GLBs from <code>devlog/quest/</code> (push via <code>adb</code>). No graph IPC yet.</td></tr>
<tr><td><b>2 — Graph preview</b></td><td><b>0.5</b>–<b>0.6</b></td><td>Exported <code>.3vpl</code> layout + pulses (optional); same gallery tech with graph data</td><td>Sideload <code>atomic-graph-preview.apk</code>; drop updated export on headset (<code>Documents/Atomic/</code>). Desktop editor is still source of truth.</td></tr>
<tr><td><b>3 — 3OS interaction</b></td><td>with the 3OS build</td><td>Atomic volume inside <b>3OS</b> pinch / selection semantics on real graph picks</td><td>Build from <b>3OS_Unity</b> Quest template + Atomic panel plugin; or Atomic repo’s pinned submodule build. Not part of the 0.7 gate.</td></tr>
<tr><td><b>4 — Interim host stream</b></td><td><b>0.8</b>–<b>0.9</b> (optional)</td><td>Live compositor from host PC in headset (higher latency OK for dev)</td><td>Document one path in <code>QUEST_TESTING.md</code>: e.g. <b>Meta Air Link</b> / <b>Link</b> / <b>Virtual Desktop</b> / <b>ALVR</b> viewing the Windows/Linux desktop or a fullscreen offscreen viewer window—not the shipping CloudXR stack. Use to sanity-check VMs + editor while CloudXR is wired.</td></tr>
<tr><td><b>5 — CloudXR</b></td><td><b>1.0</b></td><td>Production stream of volume manager + VMs path</td><td>Replaces tier 4 for the v1.0.0 bar; tier 1–3 APKs remain for fast glyph/graph regression.</td></tr>
</tbody>
</table>

<p><b>Principle:</b> each tier reuses the <b>same glyph assets and graph export formats</b> the shipping stack will use, so sideload tests are not throwaway experiments.</p>

</details>

<hr style="border: 1px solid gray;">

<a id="implementation-phases"></a>
<details>
<summary><b>🛤️ Implementation phases</b></summary>
<hr style="border: 1px solid gray;">

<blockquote>
<details>
<summary><b>⚙️ Phase 0.0: Repo scaffold (v0.0.1)</b></summary>
<hr style="border: 1px solid gray;">

<p><b>Goal:</b> Tree builds, versions export, CI is green, no VPL logic yet.</p>

<ul>
<li>[x] <b>Task 0.1: Layout &amp; policy</b>
<ul>
<li>[x] Add root <code>LICENSE</code>, <code>.gitignore</code> updates, <code>docs/</code> (<code>COMPAT.md</code>, <code>PROTOTYPE_RUNBOOK.md</code>, <code>PARALLELISM.md</code>, <code>QUEST_TESTING.md</code> stubs).</li>
<li>[x] Choose primary build orchestration (e.g. <b>CMake</b> superbuild or <b>cargo</b> workspace + CMake for C++ interop) and document in <code>docs/BUILD.md</code>.</li>
<li>[x] Reserve <code>src/</code>, <code>include/</code>, <code>tools/forma/</code>, <code>docker/</code>, <code>schemas/</code>, <code>tests/</code>, <code>devlog/</code> (capture scenes + published PNG/GIF exports; large binaries via <code>.gitignore</code> or release assets).</li>
</ul></li>
<li>[x] <b>Task 0.2: Version &amp; CI</b>
<ul>
<li>[x] Export <code>atomic_version()</code> (or semver file consumed by CI).</li>
<li>[x] GitHub Actions: <b>parallel</b> jobs (Windows + Linux container) on push; builds use parallel compile (<code>cmake --build -j</code> / <code>cargo build -j</code>).</li>
</ul></li>
<li>[x] <b>Task 0.3: Legacy boundary</b>
<ul>
<li>[x] <code>docs/LEGACY_MAP.md</code> — one-page map from <code>legacy/</code> Unity prefabs to new spec terms (no port code required).</li>
</ul></li>
</ul>

<details>
<summary style="font-size: 1.15em; display: list-item;">
<span style="display: inline-flex; justify-content: space-between; align-items: baseline; gap: 1.5rem; width: calc(100% - 1.25em); vertical-align: top;"><span style="font-weight: 600;">Parallelism &amp; concurrency</span></span>
</summary>

<ul>
<li><b>CPU:</b> CI matrix runs OS jobs concurrently; unit tests parallelized where harness supports it (<code>ctest -j</code>).</li>
<li><b>GPU:</b> not required in this phase.</li>
<li><b>Policy:</b> <code>docs/PARALLELISM.md</code> defines thread-pool defaults, “no blocking on hot paths,” the serial DCC exception, and <b>HMD-agnostic frame timing</b> (<code>display_refresh_hz</code>).</li>
</ul>

</details>

<p><b>Gate:</b></p>
<ul>
<li>[x] <code>cmake --build</code> / <code>cargo test --workspace</code> succeed; CI green (Windows + Linux jobs).</li>
<li>[ ] Git tag <code>v0.0.1</code> on the Phase 0.0 scaffold commit (not cut yet; <code>VERSION</code> is already <code>0.1.0</code>).</li>
</ul>

</details>
</blockquote>

---

<blockquote>
<details>
<summary><b>🎴 Phase 0.1: forma glyph pipeline &amp; devlog (v0.1.0)</b></summary>
<hr style="border: 1px solid gray;">

<p><b>Goal:</b> Semi-transparent origami-style node glyphs and <b>social-ready captures</b> (screenshots + GIFs) as early as possible—before <code>.3vpl</code> or the full editor exist.</p>

<ul>
<li>[x] <b>Task 1.1: Vendor forma</b>
<ul>
<li>[x] Submodule or pinned checkout under <code>tools/forma/</code>.</li>
<li>[x] Build / install documented in <code>docs/BUILD.md</code>.</li>
</ul></li>
<li>[x] <b>Task 1.2: <code>atomic-glyph</code> CLI</b>
<ul>
<li>[x] Input: <code>symbol_id</code> + style tokens → output: <b>GLB</b> (or <code>.3glyph</code> aligned with 3OS glyph packs later).</li>
<li>[x] Material defaults: semi-transparent, origami-like faceted mesh (iterate with forma MCP if faster).</li>
<li>[x] Batch mode: generate N glyphs with a <b>bounded worker pool</b> (cap concurrency to avoid thrashing forma).</li>
</ul></li>
<li>[x] <b>Task 1.3: Glyph cache</b>
<ul>
<li>[x] Content-addressed cache <code>~/.atomic/glyphs/</code> or repo <code>.atomic/cache/</code> keyed by <code>symbol_id</code> + style hash.</li>
<li>[x] Wire cache entries into <code>.3vpl</code> <code>glyph_ref</code> in Phase 0.2 (not a blocker for devlog).</li>
</ul></li>
<li>[x] <b>Task 1.4: <code>atomic-mcp</code> (glyph tools only)</b>
<ul>
<li>[x] Implement <code>atomic-mcp</code> (stdio transport minimum).</li>
<li>[x] Tools: <code>generate_glyph</code>, <code>generate_glyph_batch</code>, <code>list_tools</code> — schemas in <code>docs/skills/</code> + <code>docs/AGENT_MCP.md</code>.</li>
</ul></li>
<li>[x] <b>Task 1.5: Devlog capture kit</b>
<ul>
<li>[x] <code>devlog/</code> staging scene: assemble a <b>cluster of sample glyphs</b> (Blender, <code>tools/devlog-viewer</code>, or glTF viewer—pick fastest path).</li>
<li>[x] <code>docs/devlog/CAPTURE.md</code> — lighting, camera angles, export settings for <b>PNG</b> stills and <b>GIF/WebM</b> loops (spin / pulse placeholder OK).</li>
<li>[x] Ship at least one <b>hero still</b> + one <b>short GIF</b> under <code>devlog/out/</code> (gitignored; produced by <code>devlog-viewer</code> — Linux CI smoke uploads <code>hero.png</code> / <code>hero.gif</code> artifacts) or attach to GitHub Release <code>v0.1.0</code>.</li>
</ul></li>
</ul>

<details>
<summary style="font-size: 1.15em; display: list-item;">
<span style="display: inline-flex; justify-content: space-between; align-items: baseline; gap: 1.5rem; width: calc(100% - 1.25em); vertical-align: top;"><span style="font-weight: 600;">Parallelism &amp; concurrency</span></span>
</summary>

<ul>
<li><b>CPU:</b> Each cache miss spawns independent forma jobs; <b>async write</b> to content-addressed cache; dedupe in-flight requests by hash.</li>
<li><b>GPU:</b> Optional GPU viewport for devlog viewer; batch mesh import once per glyph for smooth orbit GIF capture.</li>
<li><b>Agents:</b> <code>generate_glyph_batch</code> so Cursor/devlog scripts do not serialize symbol-by-symbol.</li>
</ul>

</details>

<details>
<summary style="font-size: 1.15em; display: list-item;">
<span style="display: inline-flex; justify-content: space-between; align-items: baseline; gap: 1.5rem; width: calc(100% - 1.25em); vertical-align: top;"><span style="font-weight: 600;">In-headset testing (Quest 2)</span></span>
</summary>

<ul>
<li>[x] <b>Tier 0:</b> flat devlog captures (required gate) — <code>devlog-viewer</code> + <code>docs/devlog/CAPTURE.md</code>.</li>
<li>[ ] <b>Tier 1 (stretch):</b> minimal <code>atomic-glyph-gallery</code> Quest app loads <code>devlog/quest/*.glb</code> — <b>skipped for v0.1.0</b> (product decision); target before <code>v0.5.0</code> if not done in 0.1.</li>
<li>[ ] Document full <code>adb push</code> + sideload steps in <code>docs/QUEST_TESTING.md</code> § tier 1 (stub placeholder only; completes with tier 1 APK).</li>
</ul>

</details>

<p><b>Gate:</b></p>
<ul>
<li>[x] CLI / batch produces 10+ sample glyphs (<code>devlog/samples/glyph_manifest.json</code> — 10 hero + 7 coverage).</li>
<li>[x] Publishable PNG + GIF via <code>devlog-viewer</code> (CI smoke; artifacts <code>devlog-out</code>).</li>
<li>[x] <code>atomic-mcp</code> answers <code>generate_glyph</code> / <code>generate_glyph_batch</code> / <code>list_tools</code>.</li>
<li>[x] CI green on <code>main</code> (forma batch + devlog capture on Linux).</li>
<li>[ ] Git tag <code>v0.1.0</code>.</li>
</ul>

</details>
</blockquote>

---

<blockquote>
<details>
<summary><b>📄 Phase 0.2: Graph &amp; project files (v0.2.0)</b></summary>
<hr style="border: 1px solid gray;">

<p><b>Goal:</b> Canonical on-disk formats with validation and round-trip tests; bind Phase 0.1 <code>glyph_ref</code> into nodes; encode the <a href="docs/NODE_VISUAL_MODEL.md">instance housing + halo port model</a> as stable <code>port_id</code>s (rendering and focus LOD deferred to Phase 0.5).</p>

<ul>
<li>[x] <b>Task 2.0: Node visual contract (doc)</b>
<ul>
<li>[x] <code>docs/NODE_VISUAL_MODEL.md</code> — class origami core vs instance frame; top-in / bottom-out; outer property / inner method rings; exec hubs; focus LOD + debugger navigation semantics.</li>
<li>[x] README Architecture + Control Basics cross-links to the doc.</li>
</ul></li>
<li>[x] <b>Task 2.1: <code>.3vpl</code> schema</b>
<ul>
<li>[x] JSON Schema <code>schemas/3vpl.schema.json</code>: UTF-8 JSON in v0.2.0; reserve binary variant in schema, no encoder yet.</li>
<li>[x] <code>graph_version</code> semver (e.g. <code>0.2.0</code>); <code>nodes[]</code>, <code>edges[]</code>, optional dialect/layout metadata.</li>
<li>[x] Node: <code>node_id</code>, <code>symbol_id</code>, <code>glyph_ref</code> (<code>cache_key</code> + relative <code>glb</code> / optional <code>glyph</code> paths), <code>instance_frame</code> = <code>hull_v1</code>, <code>port_manifest[]</code>, optional <code>host_binding.binding_id</code>, optional empty <code>ir</code> stub.</li>
<li>[x] <code>port_manifest</code>: <b>per-invocation</b> <code>port_id</code> (unique within node), <code>role</code>, validated <code>pole</code>/<code>ring</code>/<code>direction</code>, <code>type_ref</code> built-in enum, <code>member_id</code>, optional <code>paired_port_id</code> (invoke ↔ return). See <code>docs/NODE_VISUAL_MODEL.md</code>.</li>
<li>[x] Edges: <code>{ node_id, port_id }</code> endpoints; <code>edge_kind</code> <code>data</code> \| <code>exec</code>.</li>
</ul></li>
<li>[x] <b>Task 2.2: <code>.3vplproj</code> schema</b>
<ul>
<li>[x] Freeze README sketch + <b>minimal</b> proj ( <code>project_version</code>, <code>vpl_graph_file</code> only) in <code>schemas/3vplproj.schema.json</code>.</li>
<li>[x] Optional <code>language_mode</code>, <code>target_bindings[]</code> when graph crosses container → host/DCC.</li>
</ul></li>
<li>[x] <b>Task 2.3: Tooling</b>
<ul>
<li>[x] Crate <code>atomic-cli</code> binary <code>atomic</code>: <code>validate</code> (per-file + <b>project mode</b>), <code>init</code>.</li>
<li>[x] Validate enforces halo rules, dangling edges, <code>paired_port_id</code> integrity; parallel multi-file validate (thread pool).</li>
<li>[x] Project mode: load <code>.3vplproj</code> → linked <code>.3vpl</code> → optional <code>binding_id</code> / <code>glyph_ref</code> path checks.</li>
<li>[x] <code>atomic-mcp</code> <code>validate_project</code> — same as project mode.</li>
<li>[x] Round-trip tests: load → mutate → save → structural equality (<code>serde_json</code> only; no simdjson).</li>
</ul></li>
<li>[x] <b>Task 2.4: Sample project</b>
<ul>
<li>[x] <code>devlog/samples/example.3vplproj</code> + <code>example.3vpl</code> — two instances, invocation ports (incl. duplicate setter call sites), paired method return, side-effect inner-bottom port, <code>glyph_ref</code> from Phase 0.1 manifest.</li>
</ul></li>
</ul>

<details>
<summary style="font-size: 1.15em; display: list-item;">
<span style="display: inline-flex; justify-content: space-between; align-items: baseline; gap: 1.5rem; width: calc(100% - 1.25em); vertical-align: top;"><span style="font-weight: 600;">Parallelism &amp; concurrency</span></span>
</summary>

<ul>
<li><b>CPU:</b> Parse/validate independent project files concurrently (<code>serde_json</code> in 0.2; simdjson optional later if profiling demands it).</li>
<li><b>Data model:</b> Prefer <b>immutable graph snapshots</b> after load so later phases can read during transpile/render without long-lived locks.</li>
<li><b>GPU:</b> not required.</li>
</ul>

</details>

<details>
<summary style="font-size: 1.15em; display: list-item;">
<span style="display: inline-flex; justify-content: space-between; align-items: baseline; gap: 1.5rem; width: calc(100% - 1.25em); vertical-align: top;"><span style="font-weight: 600;">In-headset testing (Quest 2)</span></span>
</summary>

<ul>
<li>No new APK required; re-export glyph cluster if <code>.3vpl</code> sample exists for tier 1 gallery smoke.</li>
</ul>

</details>

<p><b>Gate:</b></p>
<ul>
<li>[x] <code>atomic validate</code> passes on sample <code>.3vpl</code> + <code>.3vplproj</code> with <code>port_manifest</code> consistent with <code>docs/NODE_VISUAL_MODEL.md</code>.</li>
<li>[x] Round-trip tests green; tag <code>v0.2.0</code>.</li>
</ul>

</details>
</blockquote>

---

<blockquote>
<details>
<summary><b>🔀 Phase 0.3: Universal IR &amp; transpiler interface (v0.3.0)</b></summary>
<hr style="border: 1px solid gray;">

<p><b>Goal:</b> Compiler-shaped seams without committing to every backend. <b>Agents edit IR</b>; graph nodes/ports refresh from IR—authors do not hand-fill <code>ir</code> or edit nodes directly.</p>

<ul>
<li>[x] <b>Task 3.0: Model (0.3 schema)</b>
<ul>
<li>[x] <code>graph_version</code> <b>0.3.0</b>; <b>one node per class file</b> per folder; <code>runtime_multiplicity</code> (+ optional instance id list stub) validate.</li>
<li>[x] Structured JSON in each node <code>ir</code> (not <code>ir_blob</code>). <code>example.3vpl</code> unchanged (empty <code>ir</code>); <code>devlog/samples/ir_smoke.3vpl</code> + goldens via <code>atomic lower</code> / tests only.</li>
</ul></li>
<li>[x] <b>Task 3.1: IR document + crate <code>atomic-ir</code></b>
<ul>
<li>[x] <code>docs/IR.md</code> — broad op catalog, types, control flow, typed-width table, <code>foreign_call</code> + graph-native members.</li>
<li>[x] IR AST, JSON (de)serialize, validate; <b>IR → graph</b> sync (<code>port_manifest</code>, edges). <b>Edge-first lower deferred.</b> Both <code>foreign_call</code> and graph-native member ops in IR.</li>
</ul></li>
<li>[x] <b>Task 3.2: Crate <code>atomic-transpile</code> + CLI/MCP</b>
<ul>
<li>[x] Registry: <code>universal_ir</code>, <code>stub_py</code> (gate), <code>python_bpy</code> (Phase 0.4).</li>
<li>[x] <code>stub_py</code> → fixed Python-<b>shaped</b> annotated header + line map.</li>
<li>[x] Emit iterates <b>method subgraphs</b> in deterministic order (parallel pool optional later).</li>
<li>[x] <code>atomic</code> <code>lower</code> / <code>transpile</code>; MCP <code>transpile_project</code>.</li>
</ul></li>
<li>[x] <b>Task 3.3: Tests</b>
<ul>
<li>[x] Golden: <code>ir_smoke</code> → IR → <code>stub_py</code> output; <code>cargo test</code> + CI transpile smoke.</li>
</ul></li>
</ul>

<details>
<summary style="font-size: 1.15em; display: list-item;">
<span style="display: inline-flex; justify-content: space-between; align-items: baseline; gap: 1.5rem; width: calc(100% - 1.25em); vertical-align: top;"><span style="font-weight: 600;">Parallelism &amp; concurrency</span></span>
</summary>

<ul>
<li><b>CPU:</b> IR construction and text emission run on a <b>thread pool</b>; entire transpile pipeline is async-friendly from the editor’s perspective.</li>
<li><b>GPU:</b> not used in transpile (reserve GPU for viewer/streaming later).</li>
<li><b>Later:</b> multiple <code>transpile_target</code> backends for one graph may run <b>concurrently</b> when bindings demand different hosts.</li>
</ul>

</details>

<details>
<summary style="font-size: 1.15em; display: list-item;">
<span style="display: inline-flex; justify-content: space-between; align-items: baseline; gap: 1.5rem; width: calc(100% - 1.25em); vertical-align: top;"><span style="font-weight: 600;">In-headset testing (Quest 2)</span></span>
</summary>

<ul>
<li>Desktop-only phase; optional tier 1 gallery regression when IR changes node metadata.</li>
</ul>

</details>

<p><b>Gate:</b></p>
<ul>
<li>[x] <code>ir_smoke</code> transpiles to <code>stub_py</code>; <code>cargo test</code> green.</li>
<li>[x] Tag <code>v0.3.0</code> after CI on <code>main</code>.</li>
</ul>
<p><b>Out of scope:</b> editor, <code>CLUSTER_LAYOUT</code> rendering, WASM, real host execution.</p>

</details>
</blockquote>

---

<blockquote>
<details>
<summary><b>🐍 Phase 0.4: First real backend — Blender Python (v0.4.0)</b></summary>
<hr style="border: 1px solid gray;">

<p><b>Goal:</b> Prove deep host API path (script injection, not WASM FFI).</p>

<ul>
<li>[x] <b>Task 4.1: <code>python_bpy</code> backend</b>
<ul>
<li>[x] Minimal nodes: <code>OnTick</code>, <code>GetObject</code>, <code>SetCustomProperty</code>, <code>Log</code> (+ <code>F32Literal</code>, <code>PingPongScale</code> on <code>blender_smoke</code>).</li>
<li>[x] Emit runnable <code>*_behavior.py</code> from IR (tick driver).</li>
<li>[x] <code>schemas/blender_symbols.json</code> catalog.</li>
</ul></li>
<li>[x] <b>Task 4.2: Main-thread contract</b>
<ul>
<li>[x] Document queue semantics (<code>bpy.app.timers</code>) in <code>docs/HOST_THREADING.md</code>.</li>
<li>[x] <code>tools/blender_atomic</code> add-on loads behavior script locally (0.8 agent IPC later).</li>
</ul></li>
<li>[x] <b>Task 4.3: Tests</b>
<ul>
<li>[x] Golden <code>python_bpy</code> output; no headless bpy in CI.</li>
<li>[x] <code>atomic transpile --out-dir</code>.</li>
</ul></li>
</ul>

<details>
<summary style="font-size: 1.15em; display: list-item;">
<span style="display: inline-flex; justify-content: space-between; align-items: baseline; gap: 1.5rem; width: calc(100% - 1.25em); vertical-align: top;"><span style="font-weight: 600;">Parallelism &amp; concurrency</span></span>
</summary>

<ul>
<li><b>CPU:</b> Script <b>generation</b> and file writes are fully parallel; only the <b>dispatch queue</b> into Blender is serial on the DCC main thread.</li>
<li><b>GPU:</b> DCC-internal GPU use is Blender’s concern; Atomic does not share that context.</li>
<li><b>Pattern:</b> “Compile wide, execute narrow”—same model later used for Unity/C# and VM agents.</li>
</ul>

</details>

<details>
<summary style="font-size: 1.15em; display: list-item;">
<span style="display: inline-flex; justify-content: space-between; align-items: baseline; gap: 1.5rem; width: calc(100% - 1.25em); vertical-align: top;"><span style="font-weight: 600;">In-headset testing (Quest 2)</span></span>
</summary>

<ul>
<li>Desktop-only; bpy runs on host/VM, not on Quest.</li>
</ul>

</details>

<p><b>Gate:</b></p>
<ul>
<li>[x] Manual <code>blender_smoke</code> in Blender (<code>docs/dev/BLENDER_SMOKE.md</code>) — ping-pong uniform scale.</li>
<li>[x] <code>cargo test --workspace</code> / CI green on <code>main</code>.</li>
<li>[x] Tag <code>v0.4.0</code>.</li>
</ul>

</details>
</blockquote>

---

<blockquote>
<details>
<summary><b>🖥️ Phase 0.5: Editor runtime (v0.5.0)</b></summary>
<hr style="border: 1px solid gray;">

<p><b>Gate lock (2025-12):</b> Desktop <code>v0.5.0</code> — open project, layout positions, pulse tint in <code>atomic-editor</code>, MCP graph tools, <code>export-quest</code>; <b>no Quest APK</b> required. <b>HMD-only</b> CLUSTER UX (hover, Reveal Reference, billboard focus) and live <b>MCP→HMD node visibility</b> ship with tier-2 APK. Full hull chrome remains in <code>devlog-viewer</code> captures; editor matches pulse + layout bar only.</p>

<p><b>Goal:</b> Atomic can load a graph, display logical layout, simulate pulses on desktop; Quest export bundle for a future APK.</p>

<ul>
<li>[x] <b>Task 5.1: Graph engine</b>
<ul>
<li>[x] In-memory model synced to <code>.3vpl</code>; undo stack (minimal, cap 32).</li>
<li>[x] <b>CLUSTER_LAYOUT (PC):</b> four IO anchors; flow-tier Y + crossing optimizer + spine routes (<code>atomic-layout</code>).</li>
<li>[x] <b>focus anchor</b> data on layout snapshot (<code>atomic-layout</code>).</li>
<li>[ ] <b>HMD:</b> hover highlight + <b>Reveal Reference</b> + billboard focus path — deferred until tier-2 APK (not required on PC).</li>
<li>[x] Agent-driven micro layout via <code>atomic-mcp</code> (Task 5.4).</li>
</ul></li>
<li>[x] <b>Task 5.2: Desktop / offscreen viewer</b>
<ul>
<li>[x] <code>atomic-editor</code> wgpu app — project load, layout positions, pulse tint (gate bar).</li>
<li>[x] <code>devlog-viewer</code> — hull <code>hull_v1</code> spec captures (marketing / spec truth).</li>
<li>[x] Exec pulse simulation (Space in editor; snapshot <code>pulse_exec_nodes</code>).</li>
</ul></li>
<li>[ ] <b>Task 5.3: Bindings UI (minimal)</b> — <i>nice-to-have until APK</i>
<ul>
<li>[ ] <code>target_bindings</code> on snapshot; connected/disconnected wiring.</li>
<li>[x] Sim on snapshot tick (background thread) — Phase 0.6.</li>
</ul></li>
<li>[x] <b>Task 5.4: Agent dev shim (Cursor as stand-in 3OS agent)</b>
<ul>
<li>[x] <code>docs/dev/CURSOR_AS_3OS_AGENT.md</code> + MCP tool catalog.</li>
<li>[x] MCP tools: <code>apply_layout</code>, <code>layout_cluster</code>, <code>add_node</code>, <code>connect_nodes</code>.</li>
<li>[ ] E2E harness: agent adds node → visible in headset — <b>must-have when tier-2 APK ships</b> (not <code>v0.5.0</code>).</li>
</ul></li>
<li>[ ] <b>Task 5.5: Quest graph preview APK (tier 2)</b> — <i>post–<code>v0.5.0</code></i>
<ul>
<li>[ ] Unity OpenXR player under <code>quest/</code> (greenfield).</li>
<li>[x] CLI <code>atomic export-quest &lt;project&gt;</code>.</li>
<li>[ ] Glyph-only fallback mode in APK if needed.</li>
</ul></li>
</ul>

<details>
<summary style="font-size: 1.15em; display: list-item;">
<span style="display: inline-flex; justify-content: space-between; align-items: baseline; gap: 1.5rem; width: calc(100% - 1.25em); vertical-align: top;"><span style="font-weight: 600;">Parallelism &amp; concurrency</span></span>
</summary>

<ul>
<li><b>CPU:</b> <b>Layout</b> (grid/matrix) and <b>graph edits</b> on worker threads; publish immutable snapshot each frame to renderer.</li>
<li><b>GPU:</b> <b>Instanced drawing</b> for nodes/edges; optional compute pass for pulse intensities (avoid per-node draw calls).</li>
<li><b>Threads:</b> At minimum <b>simulation</b>, <b>render submit</b>, and <b>async I/O</b> (load/save, glyph fetch) stay decoupled.</li>
<li><b>MCP:</b> Tool handlers enqueue graph mutations; never block MCP thread on layout or glyph batch (pool + snapshot publish).</li>
</ul>

</details>

<details>
<summary style="font-size: 1.15em; display: list-item;">
<span style="display: inline-flex; justify-content: space-between; align-items: baseline; gap: 1.5rem; width: calc(100% - 1.25em); vertical-align: top;"><span style="font-weight: 600;">In-headset testing (Quest 2)</span></span>
</summary>

<ul>
<li><b><code>v0.5.0</code>:</b> <code>export-quest</code> bundle only; APK sideload deferred.</li>
<li><b>Tier 2 (later):</b> sideload APK; after export refresh, graph cluster + pulse in-headset; MCP add-node visible in HMD.</li>
<li>Hand tracking optional first pass; controllers OK for devlog parity.</li>
</ul>

</details>

<p><b>Gate:</b></p>
<ul>
<li>[x] Open project; glyphs via cache; pulse + layout in <code>atomic-editor</code>.</li>
<li>[x] <code>atomic-mcp</code> layout / add / connect tools.</li>
<li>[x] <code>atomic export-quest</code> bundle.</li>
<li>[x] <code>cargo test --workspace</code> / CI green on <code>main</code>.</li>
<li>[x] Tag <code>v0.5.0</code>.</li>
</ul>

</details>
</blockquote>

---

<blockquote>
<details>
<summary><b>🐳 Phase 0.6: Volume-manager container (v0.6.0)</b></summary>
<hr style="border: 1px solid gray;">

<p><b>Goal:</b> <b>Atomic-only</b> editor image on Linux (WSL2-first); real 3OS volume composition stays <b>0.7</b>. Deliver WSL2 + GPU + <b>WSLg</b> runbook on Windows host.</p>

<p><b>Lock (2025-12):</b> Gate viewer = <code>atomic-editor</code> (wgpu). Compose includes a <b>3OS stub</b> service (healthcheck only, <code>THREEOS_KERNEL_PATH</code> documented). Submodule <code>third_party/3OS</code> pin unchanged until 0.7 link. Task 5.3 background sim tick becomes <b>must-have</b> here.</p>

<ul>
<li>[x] <b>Task 6.1: Docker image</b>
<ul>
<li>[x] <code>docker/volume-manager/Dockerfile</code> — Rust build of editor, CLI, and forma; GPU runtime documented for WSL2.</li>
<li>[x] Entrypoint runs <code>atomic-editor</code> (project mount); Vulkan summary + <code>DISPLAY</code> for WSLg.</li>
</ul></li>
<li>[x] <b>Task 6.2: Compose</b>
<ul>
<li>[x] <code>docker-compose.prototype.yml</code> — <code>atomic-editor</code> (<code>gui</code> profile), <code>threeos-stub</code> healthcheck, USD volume.</li>
<li>[x] <code>docs/dev/WSL2_DOCKER.md</code> — Ubuntu on <code>F:\WSL</code>, Docker Engine, NVIDIA toolkit, WSLg.</li>
</ul></li>
<li>[x] <b>Task 6.3: Config</b>
<ul>
<li>[x] Env-driven: <code>ATOMIC_DATA_DIR</code>, <code>ATOMIC_PROJECT</code>, <code>THREEOS_KERNEL_PATH</code> (reserved), logging.</li>
<li>[x] Editor service capped at 2 CPUs; notes in the runbook.</li>
<li>[x] Sim thread steps pulse and runs <code>layout_cluster</code> when requested; wgpu reads the published snapshot.</li>
</ul></li>
</ul>

<details>
<summary style="font-size: 1.15em; display: list-item;">
<span style="display: inline-flex; justify-content: space-between; align-items: baseline; gap: 1.5rem; width: calc(100% - 1.25em); vertical-align: top;"><span style="font-weight: 600;">Parallelism &amp; concurrency</span></span>
</summary>

<ul>
<li><b>Processes:</b> 3OS kernel tick and Atomic editor are <b>separate threads</b> with a defined snapshot/handoff (no blocking <code>threeos_tick</code> on transpile).</li>
<li><b>GPU:</b> Container holds one logical GPU context for compositing + Atomic viewport; document VRAM budget vs. VMs on RTX 3070.</li>
<li><b>CPU:</b> Prefer <code>nvidia-container-toolkit</code> GPU access plus multi-threaded submission; I/O services (USD watch, IPC listen) on async loop.</li>
</ul>

</details>

<details>
<summary style="font-size: 1.15em; display: list-item;">
<span style="display: inline-flex; justify-content: space-between; align-items: baseline; gap: 1.5rem; width: calc(100% - 1.25em); vertical-align: top;"><span style="font-weight: 600;">In-headset testing (Quest 2)</span></span>
</summary>

<ul>
<li>Repeat tier 2: run <code>atomic export-quest</code> against graph served from container; push bundle to Quest.</li>
<li><b>Tier 4 (optional):</b> fullscreen/Linux viewer window + Air Link / ALVR to glance at live container output—not required for gate.</li>
</ul>

</details>

<p><b>Gate:</b></p>
<ul>
<li>[x] <code>docker compose up</code> on WSL2 opens <code>atomic-editor</code> with a mounted project (WSLg window).</li>
<li>[x] <code>threeos-stub</code> healthy.</li>
<li>[x] <code>wgpu adapter:</code> names the RTX 3070 (<code>device_type=DiscreteGpu</code>) via Mesa Dozen.</li>
<li>[x] Tag <code>v0.6.0</code>.</li>
</ul>
<p><i>CloudXR to Quest is <b>v1.0</b> — does not require WSLg. Quest APK, HMD hover, and bindings UI stay deferred.</i></p>

</details>
</blockquote>

---

<blockquote>
<details>
<summary><b>🧩 Phase 0.7: 3OS embedding (v0.7.0)</b></summary>
<hr style="border: 1px solid gray;">

<p><b>Goal:</b> The live container accepts a pinch on its control socket and a tool call from the container MCP server. Linking the 3OS build waits until that build has an agent UI. This milestone does not build or sideload a Quest APK.</p>

<p><b>Lock (2026-12):</b> Submodule pin stays <code>3ad4e530</code> and is not linked. The wgpu WSLg window stays the desktop viewer. A pinch message flashes that window off purple and the PC plays a beep. That message was confirmed from the XR simulator. On-device hand input waits for the CloudXR pose stream in Phase <b>1.0</b>. A tool call through the container MCP server changes the same live editor.</p>

<ul>
<li>[ ] <b>Task 7.1: SDK / ABI integration</b> — <i>deferred until the 3OS build is integrated</i>
<ul>
<li>[ ] Link against pinned <b>3OS</b> build; register Atomic panel as a <b>3OS volume</b>.</li>
<li>[ ] Forward hover/select/drag from <code>InteractionFacade</code> to graph picks.</li>
</ul></li>
<li>[ ] <b>Task 7.2: Context launch</b> — <i>deferred until the 3OS build is integrated</i>
<ul>
<li>[ ] Hook “Attach script” (or equivalent) from 3OS bridge → spawn/load <code>.3vplproj</code> with captured <code>asset_context</code>.</li>
</ul></li>
<li>[ ] <b>Task 7.3: Tests</b> — <i>deferred with Task 7.1</i>
<ul>
<li>[ ] Headless ABI test with mock <code>InteropInputFrame</code> selecting a node id.</li>
</ul></li>
<li>[ ] <b>Task 7.4: 3OS agent connector (stub until 3OS <code>include/ai/</code> ships)</b>
<ul>
<li>[ ] Define <code>AtomicAgentBridge</code> interface: register MCP tool catalog with 3OS agent host when API exists.</li>
<li>[x] Until then: the container editor accepts the same JSON payloads as <code>atomic-mcp</code> and applies them on the live session.</li>
<li>[ ] Track pinned 3OS issue/version when local agents land; swap shim → connector without renaming tools.</li>
<li>[ ] Reserve hook for <b>in-process</b> forwarding of agent tool calls to the Phase <b>1.0</b> <a href="#voice-agent-v100">node creation API</a> (voice path calls the same entry points as MCP).</li>
</ul></li>
<li>[ ] <b>Task 7.5: Agent integration tests</b>
<ul>
<li>[ ] CI job (optional): submit one <code>atomic-mcp</code> JSON payload to the container editor with no LLM.</li>
<li>[x] A <code>layout_cluster</code> call through the container <code>atomic-mcp</code> changed the running editor (green tint, <code>hulls: 3</code>).</li>
</ul></li>
<li>[x] <b>Task 7.6: Pinch signal</b> — <i>no Quest build in this milestone</i>
<ul>
<li>[x] On pinch, the wgpu window flashes a non-purple clear color and the PC plays a beep. Confirmed from the XR simulator over the control socket.</li>
<li>[x] Quest APK, sideload, and on-device hand confirmation are out of 0.7. They wait for the CloudXR pose stream (Phase <b>1.0</b>).</li>
</ul></li>
<li>[ ] <b>Task 7.7: Agent backend seam</b>
<ul>
<li>[x] <code>desktop_relay</code>: a command typed in Cursor (<code>layout_cluster</code>) is applied on the live editor. The window turns green; reply <code>hulls: 3</code>.</li>
<li>[ ] <code>AgentBackend</code> is a config the 3OS UI can select between <code>desktop_relay</code> and <code>local_llm</code>. Either one calls the same MCP tool names.</li>
<li>[x] <b>Claude Code</b>, <b>Codex</b>, and <b>Copilot</b> are named <code>desktop_relay</code> slots. No implementation for those hosts in 0.7.</li>
<li>[ ] <code>local_llm</code>: config slot only (endpoint, model id). No local model is installed in 0.7.</li>
</ul></li>
</ul>

<details>
<summary style="font-size: 1.15em; display: list-item;">
<span style="display: inline-flex; justify-content: space-between; align-items: baseline; gap: 1.5rem; width: calc(100% - 1.25em); vertical-align: top;"><span style="font-weight: 600;">Parallelism &amp; concurrency</span></span>
</summary>

<ul>
<li><b>CPU:</b> Input handling stays on 3OS path; <b>graph pick tests</b> run against the latest snapshot without locking the editor.</li>
<li><b>GPU:</b> The wgpu WSLg window keeps the swap chain. A pinch only changes the clear color for one flash.</li>
<li><b>Latency:</b> Target &lt; one <b>display frame</b> of queue depth between pinch and highlight (frame length from <code>display_refresh_hz</code>, not a fixed ms constant).</li>
</ul>

</details>

<details>
<summary style="font-size: 1.15em; display: list-item;">
<span style="display: inline-flex; justify-content: space-between; align-items: baseline; gap: 1.5rem; width: calc(100% - 1.25em); vertical-align: top;"><span style="font-weight: 600;">In-headset testing (Quest 2)</span></span>
</summary>

<ul>
<li><b>0.7:</b> no Quest build and no sideload. The pinch is a control-socket message, confirmed from the XR simulator.</li>
<li>On-device hand input is confirmed when CloudXR carries the pose stream (tier 5). Full <b>3OS_Unity</b> pinch-select waits until the 3OS build is integrated.</li>
</ul>

</details>

<p><b>Gate:</b></p>
<ul>
<li>[x] A pinch on the control socket flashes the editor and beeps.</li>
<li>[x] A tool call through the container MCP server changes the running editor.</li>
<li>[x] No Quest APK is required for this milestone.</li>
<li>[ ] Tag <code>v0.7.0</code>.</li>
</ul>
<p>Full 3OS link, the <code>local_llm</code> config slot, and the other desktop agents stay out of this tag. On-device hand input is a Phase <b>1.0</b> CloudXR check.</p>

</details>
</blockquote>

---

<blockquote>
<details>
<summary><b>📡 Phase 0.8: Windows VM agent &amp; hot reload (v0.8.0)</b></summary>
<hr style="border: 1px solid gray;">

<p><b>Goal:</b> Transpiled scripts reach DCCs safely; telemetry returns. (<code>atomic-agent</code> here is the <b>Windows DCC daemon</b>, not the 3OS spatial agent — see <a href="#agent-mcp-bridge">Agent bridge</a>.)</p>

<ul>
<li>[ ] <b>Task 8.1: <code>atomic-agent</code> (Windows)</b>
<ul>
<li>[ ] Service listening on <b>gRPC</b> or <b>ZeroMQ</b> (pick one; document in <code>docs/IPC.md</code>).</li>
<li>[ ] Receive script bundle + main-thread dispatch contract per host adapter.</li>
</ul></li>
<li>[ ] <b>Task 8.2: Hot reload</b>
<ul>
<li>[ ] Versioned script slots; replace on push; error surface back to volume manager.</li>
</ul></li>
<li>[ ] <b>Task 8.3: Telemetry</b>
<ul>
<li>[ ] Frame-batched envelopes: <code>{ frame, node_id, event }</code> — no per-op network spam; batch period follows <code>display_refresh_hz</code> (configurable, default 72).</li>
</ul></li>
<li>[ ] <b>Task 8.4: Hypervisor runbook (stub VMs)</b>
<ul>
<li>[ ] <code>docs/PROTOTYPE_RUNBOOK.md</code> § VMs — create <b>two</b> minimal Windows guests on RTX 3070 host (GPU partition strategy documented).</li>
<li>[ ] IPC server uses <b>async</b> request handling; prepare scripts on container CPU while waiting on VM ACK.</li>
</ul></li>
</ul>

<details>
<summary style="font-size: 1.15em; display: list-item;">
<span style="display: inline-flex; justify-content: space-between; align-items: baseline; gap: 1.5rem; width: calc(100% - 1.25em); vertical-align: top;"><span style="font-weight: 600;">Parallelism &amp; concurrency</span></span>
</summary>

<ul>
<li><b>Processes:</b> Volume manager maintains <b>concurrent</b> connections to each VM agent; never await VM #2 while VM #1 is idle-capable.</li>
<li><b>CPU:</b> Transpile and gzip/script packaging off the IPC thread; agent receives bundles on a <b>receive thread</b>, schedules main-thread DCC work on a single queue per VM.</li>
<li><b>GPU:</b> VMs own their GPUs; container GPU work continues during IPC (encode/composite not blocked on script push).</li>
<li><b>Telemetry:</b> Ingest on a <b>dedicated thread</b>, aggregate into per-frame batch before editor read.</li>
</ul>

</details>

<details>
<summary style="font-size: 1.15em; display: list-item;">
<span style="display: inline-flex; justify-content: space-between; align-items: baseline; gap: 1.5rem; width: calc(100% - 1.25em); vertical-align: top;"><span style="font-weight: 600;">In-headset testing (Quest 2)</span></span>
</summary>

<ul>
<li>Continue <b>tier 3</b> build; optional <b>tier 4</b> stream of host desktop showing live telemetry pulses while VMs hot-reload (see <code>QUEST_TESTING.md</code>).</li>
<li>VM DCC windows stay on host monitors; headset shows Atomic/3OS volume, not full Blender UI.</li>
</ul>

</details>

<p><b>Gate:</b> push script from container to <b>one</b> VM running Blender; see log + one telemetry batch in editor; tag <code>v0.8.0</code>.</p>

</details>
</blockquote>

---

<blockquote>
<details>
<summary><b>🌐 Phase 0.9: Dual DCC + OpenUSD (v0.9.0)</b></summary>
<hr style="border: 1px solid gray;">

<p><b>Goal:</b> Two VMs, two apps, shared USD story — headset via <b>tier 3</b> (+ optional <b>tier 4</b> stream); CloudXR not required yet.</p>

<p><b>Default DCC pair for v1.0.0:</b> <b>Blender</b> (VM #1) + <b>Unity</b> (VM #2). Unreal may substitute VM #2 if Unity licensing/setup is faster; document choice in runbook.</p>

<ul>
<li>[ ] <b>Task 9.1: Bridge plugins</b>
<ul>
<li>[ ] Blender add-on: selection export → binding fields + optional USD export.</li>
<li>[ ] Unity editor script: prim / hierarchy path + USD plugin or export pipeline.</li>
</ul></li>
<li>[ ] <b>Task 9.2: USD exchange</b>
<ul>
<li>[ ] Shared folder or Nucleus-optional path; document prim paths in <code>.3vplproj</code>.</li>
<li>[ ] Smoke test: object rename preserves bind via <code>fallback_guid</code> where supported.</li>
</ul></li>
<li>[ ] <b>Task 9.3: Dual binding demo</b>
<ul>
<li>[ ] One <code>.3vplproj</code> with two <code>target_bindings</code> OR two projects orchestrated in one session.</li>
<li>[ ] Graph in volume manager references both VMs without conflating main-thread queues.</li>
<li>[ ] USD export/import on shared folder uses <b>async file watcher</b> + debounced reconcile (parallel stat/read).</li>
</ul></li>
</ul>

<details>
<summary style="font-size: 1.15em; display: list-item;">
<span style="display: inline-flex; justify-content: space-between; align-items: baseline; gap: 1.5rem; width: calc(100% - 1.25em); vertical-align: top;"><span style="font-weight: 600;">Parallelism &amp; concurrency</span></span>
</summary>

<ul>
<li><b>Processes:</b> <b>True parallelism</b> across VM #1 + VM #2 + container—each DCC renders on its own vGPU while container runs graph + layout CPU/GPU work.</li>
<li><b>CPU:</b> Dual bindings trigger <b>parallel transpile</b> only when targets differ; shared IR lowers once, fan-out emits per host.</li>
<li><b>GPU:</b> No CUDA/graphics context sharing across VMs; USD is a <b>file/IPC contract</b>, not a shared GL context.</li>
<li><b>Demo:</b> hot reload in VM #1 while VM #2 scene stays interactive proves non-blocking IPC.</li>
</ul>

</details>

<details>
<summary style="font-size: 1.15em; display: list-item;">
<span style="display: inline-flex; justify-content: space-between; align-items: baseline; gap: 1.5rem; width: calc(100% - 1.25em); vertical-align: top;"><span style="font-weight: 600;">In-headset testing (Quest 2)</span></span>
</summary>

<ul>
<li>Dual-binding demo narrated in-headset: tier 3 APK or tier 4 stream shows graph pulses while both VMs run (operator switches focus on host).</li>
<li>Rehearse full demo script minus CloudXR install—reduces risk before Phase 1.0.</li>
</ul>

</details>

<p><b>Gate:</b> both VMs interactive; USD handshake script passes; hot reload works in VM #1 while VM #2 scene is addressable; tag <code>v0.9.0</code>.</p>

</details>
</blockquote>

---

<blockquote>
<details>
<summary><b>🥽 Phase 1.0: CloudXR + Quest 2 (v1.0.0)</b></summary>
<hr style="border: 1px solid gray;">

<p><b>Goal:</b> Full prototype stack on RTX 3070 — <b>this release is the laptop/PC bar</b>, not Puget Bay.</p>

<ul>
<li>[ ] <b>Task 10.1: CloudXR server</b>
<ul>
<li>[ ] Install/configure streaming server on host; GPU sharing plan with VMs + container documented.</li>
<li>[ ] Latency / bitrate <b>profiles per refresh tier</b> (start with <code>display_refresh_hz: 72</code> Quest 2; document how to add 90/120 Hz profiles).</li>
<li>[ ] Runtime reads <code>display_refresh_hz</code> (config / CloudXR session / HMD capability) for frame period <code>T = 1/hz</code>—no magic <code>72</code> constants in editor or telemetry code.</li>
</ul></li>
<li>[ ] <b>Task 10.2: Quest 2 client</b>
<ul>
<li>[ ] Sideloadable APK or CloudXR thin client config consuming the streamed volume (may live in sibling repo; artifact linked from release).</li>
<li>[ ] On-device hand pose arrives on the CloudXR media channel. This is the first Quest confirmation; Phase 0.7 does not require a headset build.</li>
<li>[ ] Pairing / session start documented.</li>
</ul></li>
<li>[ ] <b>Task 10.3: End-to-end demo script</b>
<ul>
<li>[ ] Scripted checklist matching <a href="#v100-acceptance-criteria-definition-of-done">v1.0.0 acceptance criteria</a> (including <b>#13</b> voice → node creation).</li>
<li>[ ] Final scene: streamed volume open on a graph → MIC → spoken “add …” (or agreed script) → hear NIM reply → new glyph node(s) visible without desktop intervention.</li>
<li>[ ] Record demo capture optional but recommended for releases page.</li>
</ul></li>
<li>[ ] <b>Task 10.4: Release engineering</b>
<ul>
<li>[ ] GitHub Release <code>v1.0.0</code>: container image digest, VM agent MSI or zip, Quest client APK, sample <code>.3vplproj</code> + graph.</li>
<li>[ ] Soak test: sustained session with <b>overlapped</b> stream encode + dual-VM IPC + telemetry without serial bottlenecks (profile with Tracy / NSight Systems once).</li>
</ul></li>
<li>[ ] <b>Task 10.5: Node creation API (Atomic — agent hand-off)</b>
<ul>
<li>[ ] Implement documented <b>node creation API</b> for 3OS agent sessions: create node(s), connect edges, optional glyph + <code>apply_layout</code>—same rules as <code>atomic-mcp</code> (main-thread enqueue, snapshot publish).</li>
<li>[ ] <code>docs/NODE_CREATION_API.md</code> — request/response JSON, error codes, threading contract, example call from a mock “agent tool” binary.</li>
<li>[ ] <code>docs/skills/atomic_voice_coedit.md</code> (or equivalent) — <b>skill preset</b> mapping natural-language intents to MCP-equivalent operations for the PC agent API.</li>
<li>[ ] Harness test (no LLM): inject a fixed JSON “tool result” through the API; graph diff matches golden file.</li>
<li>[ ] Wire <code>AtomicAgentBridge</code> / volume-manager path so 3OS forwards agent tool calls to this API without a separate MCP hop in the hot path (MCP remains for dev/CI).</li>
</ul></li>
<li>[ ] <b>Task 10.6: Voice agent milestone (<span style="white-space:nowrap;">cross-repo — 3OS</span>)</b>
<ul>
<li><i>Implements in <b>3OS</b> / Quest client; Atomic tracks completion for v1.0 acceptance #13.</i></li>
<li>[ ] Replace agent widget <b>placeholder demo audio</b> with a real session loop: MIC press → stream Quest audio to PC → <b>STT</b> → agent API.</li>
<li>[ ] Bidirectional reply: agent text → <b>NVIDIA NIM</b> audio → playback in-headset (NIM integration lives in 3OS codebase).</li>
<li>[ ] On tool-use results from the agent, invoke Atomic <b>Task 10.5</b> API to create/update nodes per spoken request (at least one node add in the v1.0 demo script).</li>
<li>[ ] Document mic permissions, latency budget, and pinned 3OS + NIM versions in <code>docs/VOICE_AGENT_INTEGRATION.md</code> (Atomic-side playbook; links to 3OS release notes).</li>
<li>[ ] File / link tracking issue in 3OS repo; record closed milestone tag in <code>docs/COMPAT.md</code>.</li>
</ul></li>
</ul>

<details>
<summary style="font-size: 1.15em; display: list-item;">
<span style="display: inline-flex; justify-content: space-between; align-items: baseline; gap: 1.5rem; width: calc(100% - 1.25em); vertical-align: top;"><span style="font-weight: 600;">Parallelism &amp; concurrency</span></span>
</summary>

<ul>
<li><b>GPU:</b> <b>CloudXR encode</b> runs as an asynchronous pipeline fed from the composited frame; avoid stall between game/render thread and encoder (triple-buffer handoff).</li>
<li><b>CPU:</b> Network send/receive for stream and IPC on <b>separate threads</b>; graph + telemetry consume only per-frame batches on the main editor tick.</li>
<li><b>System:</b> On RTX 3070, schedule so <b>VM GPUs + container GPU + encoder</b> time-slice without starving the active display refresh path—document limits per profile in <code>PROTOTYPE_RUNBOOK.md</code> (72 Hz first).</li>
<li><b>Future HMDs:</b> Quest 3 / PCVR @ 90–120 Hz reuse the same pipeline; validate by raising <code>display_refresh_hz</code> and running soak tests (encoder headroom may tighten on 3070).</li>
<li><b>Quest:</b> Client decode/reprojection overlaps incoming frames; Atomic does not assume single-threaded end-to-end delivery.</li>
</ul>

</details>

<details>
<summary style="font-size: 1.15em; display: list-item;">
<span style="display: inline-flex; justify-content: space-between; align-items: baseline; gap: 1.5rem; width: calc(100% - 1.25em); vertical-align: top;"><span style="font-weight: 600;">In-headset testing (Quest 2)</span></span>
</summary>

<ul>
<li><b>Tier 5:</b> CloudXR replaces interim tier 4 for production; sideload tier 1–3 APKs remain regression canaries.</li>
<li>Acceptance criterion streaming (#4) satisfied via CloudXR, not Air Link/ALVR.</li>
<li><b>Voice capstone (#13):</b> exercise agent <b>MIC</b> on Quest 2 over CloudXR; confirm STT → graph mutation → NIM audio reply in one session.</li>
</ul>

</details>

<details>
<summary style="font-size: 1.15em; display: list-item;">
<span style="display: inline-flex; justify-content: space-between; align-items: baseline; gap: 1.5rem; width: calc(100% - 1.25em); vertical-align: top;"><span style="font-weight: 600;">Voice agent (3OS + Atomic)</span></span>
</summary>

<ul>
<li>See <a href="#voice-agent-v100">Voice agent integration</a>; <b>Task 10.5</b> (this repo) + <b>Task 10.6</b> (3OS).</li>
<li><b>CPU:</b> STT / LLM / NIM off the editor thread; graph mutations only via node API queue (mirror MCP parallelism rules).</li>
</ul>

</details>

<p><b>Gate:</b> complete acceptance table (including voice + node API); 3OS voice milestone tag recorded in <code>COMPAT.md</code>; tag <b><code>v1.0.0</code></b>.</p>

</details>
</blockquote>

</details>

<hr style="border: 1px solid gray;">

<a id="cross-cutting"></a>
<details>
<summary><b>📋 Cross-cutting workstreams (ongoing)</b></summary>
<hr style="border: 1px solid gray;">

<p>Track these across phases; do not block early tags unless noted.</p>

| Workstream | Notes |
|------------|--------|
| <b>Security</b> | VM agent auth (token/mTLS) before wide network exposure; secrets never in <code>.3vplproj</code>. |
| <b>WASM backend</b> | Optional after v1.0.0 for volume-manager-local logic (<code>wasmtime</code>); bpy/Unity remain script path. |
| <b>Agents &amp; MCP</b> | <code>atomic-mcp</code> from <b>0.1</b> (glyphs); Cursor shim 0.5–0.7; 3OS connector 0.7; <b>node creation API</b> + <a href="#voice-agent-v100">voice capstone</a> at <b>1.0</b> (NIM in 3OS). |
| <b>SolidWorks / CAD</b> | <code>native_subpart_token</code> schema ready in 0.1; adapters post-1.0. |
| <b>CI cost</b> | GPU jobs optional; majority headless until 0.6+. |
| <b>Parallelism</b> | See <a href="#parallelism-default">project default</a>; review each phase panel before marking done. |
| <b>Profiling</b> | Tracy / NSight / PIX hooks on hot paths from 0.5+; prove no accidental serialization under load before 1.0. |
| <b>Display refresh</b> | Single config key <code>display_refresh_hz</code> (default 72); bitrate/telemetry profiles keyed by tier for future HMD upgrades. |
| <b>Quest pre-CloudXR</b> | <a href="#quest-testing-ladder">Testing ladder</a> tiers 1–4 from Phase 0.1/0.5; CloudXR only at 1.0. |

</details>

<hr style="border: 1px solid gray;">

<a id="parking-lot-post-v100"></a>
<details>
<summary><b>🅿️ Parking lot (post-v1.0.0)</b></summary>
<hr style="border: 1px solid gray;">

<p>Ideas <b>out of scope</b> for <code>v1.0.0</code> semver:</p>

<ul>
<li><b>Puget MVP 3OS Server</b> (3× Ada 5000 + 1× Ada 6000) — <b>single tower</b>, <b>one volume manager</b> (Ada 6000) compositing a <b>shared scene graph</b> to <b>up to three HMDs</b> at once; up to <b>three dual-monitor</b> consoles at desks (paired streams / workspaces). Per-seat DCC may still use Windows guests on the three Ada 5000 GPUs, but the product step-up from v1.0 is <b>multi-user shared volume</b>, not “add another VM” in isolation.</li>
<li>Full <b>3OS Bay</b> (EPYC 9004 + Pro 6000 Blackwell), multi-seat streaming.</li>
<li>Turing-complete native VPL dialects beyond first bpy + universal IR slice.</li>
<li>Production <b>agent</b> auto-layout and diff highlighting at scale.</li>
<li>Native <b>3OS local agents</b> replacing the Cursor MCP shim for in-headset agent UX (connector already wires <code>atomic-mcp</code>).</li>
<li>3OS agent marketplace / OAuth for third-party agent providers.</li>
<li><b>Perforce (P4)</b> integration — enterprise SCM alongside default <b>Git</b> + GitHub Actions (`.3vpl` / `.3vplproj` sync, changelist-friendly exports, optional P4-triggered validate/transpile in VFX/CAD studios).</li>
<li><b>Invocation port collapse</b> — collapsed: N splines → one dome; expanded: even spacing, halo radius from min port padding (<code>docs/NODE_VISUAL_MODEL.md</code>); stable <code>port_id</code>s.</li>
<li><b>Spline throughput thickness</b> — typed-width <code>throughput_units</code>; <code>project_max</code> derived at load; exterior one spline per invocation (Phase 0.5+).</li>
<li><b>Interior LOD</b> — caller origami + param halo + harness; class/method/property nested zoom; value vs reference colors (<code>docs/NODE_VISUAL_MODEL.md</code> L1–L4).</li>
<li><b>Cluster auto-layout</b> — four IO spheres, downward-only + internal feedback IO, center-spine spline dodge, Y from active edges + crossing optimizer, billboard hook (<code>docs/CLUSTER_LAYOUT.md</code>).</li>
<li><b>Cluster UX</b> — normative hover + <b>Reveal Reference</b> (3OS multi-choice); one <code>.3vpl</code> node per class file + RAM <b>multiplicity</b> metadata; drill-down instance ids — parking lot.</li>
<li><b>Runtime multiplicity drill-down</b> — list instance ids under a class hull; stack/heap views — later milestones.</li>
</ul>

<p>When pulling an item into scope, add a <b>new phase section</b> and bump minor/major semver per delivery.</p>

</details>

<hr style="border: 1px solid gray;">

<a id="document-map"></a>
<details>
<summary><b>📎 Document map</b></summary>
<hr style="border: 1px solid gray;">

| Doc | Created |
|-----|---------|
| <code>README.md</code> | Product spec (collapsible) |
| <code>IMPLEMENTATION_PLAN.md</code> | This file |
| <code>docs/BUILD.md</code> | Phase 0.0 |
| <code>docs/COMPAT.md</code> | Phase 0.0 |
| <code>docs/PARALLELISM.md</code> | Phase 0.0 |
| <code>docs/QUEST_TESTING.md</code> | Phase 0.0 (expanded through 0.7) |
| <code>docs/IR.md</code> | Phase 0.3 |
| <code>docs/IPC.md</code> | Phase 0.8 |
| <code>docs/HOST_THREADING.md</code> | Phase 0.4 |
| <code>docs/devlog/CAPTURE.md</code> | Phase 0.1 |
| <code>docs/NODE_VISUAL_MODEL.md</code> | Phase 0.2 (visual contract; rendering Phase 0.5) |
| <code>docs/CLUSTER_LAYOUT.md</code> | Phase 0.5+ (cluster IO nodes, micro layout, 3OS integration) |
| <code>docs/PROTOTYPE_RUNBOOK.md</code> | Phases 0.8–1.0 |
| <code>docs/AGENT_MCP.md</code> | Phase 0.1 |
| <code>docs/dev/CURSOR_AS_3OS_AGENT.md</code> | Phase 0.5 |
| <code>docs/skills/</code> (per-tool schemas) | Phase 0.1+ |
| <code>docs/NODE_CREATION_API.md</code> | Phase 1.0 |
| <code>docs/VOICE_AGENT_INTEGRATION.md</code> | Phase 1.0 |
| <code>docs/skills/atomic_voice_coedit.md</code> | Phase 1.0 |

</details>

<hr style="border: 1px solid gray;">

<i>Last updated: Phase 0.7 control-socket pinch and container MCP tool call confirmed. No Quest build in 0.7; on-device hand input waits for CloudXR. Not tagged <code>v0.7.0</code>.</i>