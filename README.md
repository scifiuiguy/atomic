# Atomic: A 3D Visual Programming Language for Spatial Computing

[![3OS](https://img.shields.io/badge/OS-3OS-blue.svg)](https://github.com/scifiuiguy/3OS)
[![CI](https://github.com/scifiuiguy/atomic/actions/workflows/ci.yml/badge.svg)](https://github.com/scifiuiguy/atomic/actions/workflows/ci.yml)
[![Spec](https://img.shields.io/badge/Status-Pre--alpha-lightgrey.svg)]()

Visual Studio did not invent C++, but for a generation of Windows developers it became the default surface for reading, writing, and debugging high-level code. **Atomic** aims to play a similar role inside **[3OS](https://github.com/scifiuiguy/3OS)**: the default **3D visual programming language (VPL)** for authoring, inspecting, and live-debugging spatial behavior across hybrid 2D/3D enterprise workspaces.

Where 2D node graphs force you to zoom in on rectangles to read text labels, Atomic treats programs as **iconographic 3D glyphs** arranged in clusters and matrices—layouts that agents can auto-compose, and that humans can still read at a glance when execution lights up across the whole field.

**[3OS](https://github.com/scifiuiguy/3OS)** supplies volumetric **selection and manipulation** for VPL nodes (pinch, drag, multi-select, telekinesis, voodoo volumes, and the rest of the OS interaction model). In most workflows, **agents**—not manual placement—will arrange node graphs into clusters and matrices tuned for adjacency and live execution visualization. Direct hand-editing remains supported wherever precision or pedagogy demands it.


<hr style="border: 1px solid gray;">

<a id="introduction"></a>
<details>
<summary><b>🧊 Introduction</b></summary>
<hr style="border: 1px solid gray;">

<blockquote>
<details>
<summary><b>🌐 What is Atomic?</b></summary>
<hr style="border: 1px solid gray;">

Atomic is a <b>Turing-complete 3D VPL</b> intended for cross-app spatial logic: wiring behavior to real assets in Blender, SolidWorks, Unity, and other hosts that run inside <b><a href="https://github.com/scifiuiguy/3OS">3OS</a></b> volume managers and Windows VMs.

Programs are <b>spatial graphs</b> (<code>.3vpl</code>) bound to real-world context via lightweight project manifests (<code>.3vplproj</code>). A universal intermediate representation can transpile to host-native scripts where deep DCC APIs demand it, while standalone spatial logic can target portable runtimes where that is a better fit.

Nodes are meant to be <b>legible at a distance</b>: each <b>class</b> has its own <b>semi-transparent origami-like glyph</b>; each <b>instance</b> places that core inside a shared <b>hull</b>—the same open-frame chrome on every node, with <b>inputs on top</b> and <b>outputs on bottom</b>—so wiring never depends on per-class mesh shape. Class names and types stay in the metadata layer until focus. See <b>The instance hull</b> under Architecture.

Full visual contract: <a href="docs/NODE_VISUAL_MODEL.md"><code>docs/NODE_VISUAL_MODEL.md</code></a> (Phase 0.2 on-disk fields).

</details>
</blockquote>

---

<blockquote>
<details>
<summary><b>🔗 Atomic is the default language for 3OS</b></summary>
<hr style="border: 1px solid gray;">

Just as <b>C++</b> became the de facto high-level language carried by <b>Visual Studio</b> in the 1990s—not because MSVC owned the language, but because the IDE made that language the default place to think—<b>Atomic</b> is meant to become the default VPL surface bundled with <b>3OS</b> for agentic and human co-development in XR.

3OS provides the <b>room-scale OS</b>: volumes, focus anchors, app containers, and hand-first interaction. Atomic provides the <b>program-shaped layer</b> agents and developers use to collaboratively create visual code together.


</details>
</blockquote>

---

<blockquote>
<details>
<summary><b>🤖 Layout: agents, clusters, and matrices</b></summary>
<hr style="border: 1px solid gray;">

<b>3OS</b> handles pointer-equivalent interaction on nodes—hover, select, multi-select, drag, and context actions—using the same volumetric interaction model documented in the <a href="https://github.com/scifiuiguy/3OS">3OS README</a>.

<b>Layout</b> (which nodes sit in which cluster, spacing, matrix grids) is expected to be <b>agent-driven by default</b>, optimized for skimmable execution visualization at zoomed-out scale. Related classes in the same directory form a <b>spatial cluster</b>: one <b>hull per class file</b> (multiplicity for many RAM instances in metadata), four <b>cluster IO spheres</b> (external/internal in/out), output-heavy classes higher and input-heavy lower, with a periodic <b>crossing optimizer</b> (see <a href="docs/CLUSTER_LAYOUT.md"><code>CLUSTER_LAYOUT.md</code></a>). <b>3OS</b> places cluster volumes in the field; Atomic billboards the cluster to the viewer and registers a <b>focus anchor</b> per cluster. Atomic is designed to present an entire application in one field of view, but also enable drill-down via expansion/collapse into classes, methods, properties, and lower-level views. Users can override layout; agents reshape after edit bursts. New and diffed nodes can be optionally highlighted.


</details>
</blockquote>

---

<blockquote>
<details>
<summary><b>🧪 What exists today?</b></summary>
<hr style="border: 1px solid gray;">

| Area | Status |
|------|--------|
| <b>This repository (root)</b> | <b><code>v0.3.0</code></b>: <code>atomic-ir</code> + <code>atomic-transpile</code>, CLI <code>lower</code>/<code>transpile</code>, MCP <code>transpile_project</code>, <code>ir_smoke</code> sample; editor and <code>CLUSTER_LAYOUT</code> render in 0.5+ (see <a href="IMPLEMENTATION_PLAN.md">IMPLEMENTATION_PLAN</a>). |
| <b><code>legacy/</code></b> | Early Unity/MR prototype (~2020) migrated from the original repo; reference only. |
| <b>3OS integration</b> | Planned; node manipulation defers to 3OS interaction primitives. |
| <b>Glyph pipeline</b> | <b><code>v0.1.0</code></b>: <b><a href="https://github.com/wrong-nebula/forma">forma</a></b> + <code>atomic-glyphs</code> + devlog PNG/GIF; sample nodes reference cached glyphs via <code>glyph_ref</code> (Phase 0.2). |
| <b>Dev hardware</b> | Stripped-down laptop prototype now; Puget MVP server next; full <b>3OS Bay</b> edge stack later (see Getting Started). |


</details>
</blockquote>

</details>

<hr style="border: 1px solid gray;">

<a id="architecture"></a>
<details>
<summary><b>🏗️ Architecture</b></summary>
<hr style="border: 1px solid gray;">

<blockquote>
<details>
<summary><b>⚙️ Where WASM fits (and where you can skip it)</b></summary>
<hr style="border: 1px solid gray;">

Portable <b>WebAssembly</b> is one candidate backend for <b>heavy spatial math, state machines, and multi-app logic</b> running inside a Linux volume-manager container (or a lightweight host plugin) at near–native speed without per-OS recompilation.

<b>Deep host API manipulation</b> (B-Rep faces in CAD, Blender modifier stacks, Unity prefabs) likely stays on <b>direct source transpilation</b> (Python <code>bpy</code>, C#, MEL, Verse, etc.) injected over IPC/RPC into the Windows VM—avoiding fragile FFI across DCC internal pointers.


</details>
</blockquote>

---

<blockquote>
<details>
<summary><b>📊 Execution backends (sketch)</b></summary>
<hr style="border: 1px solid gray;">

| Execution mode | Candidate backend | Rationale |
|----------------|-------------------|-----------|
| Deep app API manipulation (extrude CAD face, edit Blender stack, spawn Unity prefab) | Direct transpilation to host scripts | Host APIs are tied to in-process object models; script injection via 3OS agent is simpler than universal FFI. |
| Heavy spatial math, cross-app rules inside volume manager | WASM module from VPL IR | Single binary, sandboxed, fast math in the container that orchestrates workspaces. |

<i>(Placeholder — finalize IR stages, fallback when a host has no script API.)</i>

</details>
</blockquote>

---

<blockquote>
<details>
<summary><b>🔀 Cross-VM workflow (end-to-end)</b></summary>
<hr style="border: 1px solid gray;">

Sketched pipeline when a user selects an object in a DCC app via 3OS and attaches behavior:

1. <b>Context capture</b> — Bridge plugin records VM id, application, file URI, scene path / native handles.
2. <b>Spatial VPL launch</b> — Volume manager opens the Atomic editor with an <b>instance</b> for the bound object: class origami core inside the standard <b>hull</b>, with <b>halos</b> on the top and bottom poles for properties, methods, and execution flow (see <a href="docs/NODE_VISUAL_MODEL.md">node visual model</a>).
3. <b>Dual-mode authoring</b> — Native dialect nodes <i>or</i> universal low-verbosity spatial nodes backed by IR.
4. <b>Hot-reload &amp; telemetry</b> — Transpiled scripts push to the Windows <b>3OS agent</b>; execution pulses, stack frames, and memory stats stream back into the VPL viewport.

<i>(Placeholder — sequence diagrams, failure modes, offline editing.)</i>

</details>
</blockquote>

---

<blockquote>
<details>
<summary><b>🧩 Dual-mode authoring</b></summary>
<hr style="border: 1px solid gray;">

<ul>
<li><b>Native VPL mode</b> — Surface host-specific node palettes (e.g. Blender Python / <code>bpy</code>) for experts who want 1:1 parity with script APIs.</li>
<li><b>Universal 3D VPL mode</b> — Iconographic spatial nodes with a shared IR that transpiles to the binding target declared in the project file.</li>
</ul>

<i>(Placeholder — rules for mixing dialects in one graph, agent translation between modes.)</i>

</details>
</blockquote>

---

<blockquote>
<details>
<summary><b>🎴 Internal glyph generation (<a href="https://github.com/wrong-nebula/forma">forma</a>)</b></summary>
<hr style="border: 1px solid gray;">

Atomic needs an <b>internal, lightweight glyph generator</b> so agents and the editor can mint node visuals on demand without hand-modeling every class in a DCC tool.

<b>Plan:</b> integrate <b><a href="https://github.com/wrong-nebula/forma">forma</a></b>—a small, headless 3D B-rep / modeling stack (Rust, CLI, MCP)—as an <b>in-repo glyph creation tool</b>. Any <b>agent connected to 3OS</b> will expose a <b>defined skill</b> that calls forma (or a thin Atomic wrapper around it) to produce <b>simple semi-transparent origami-style shapes</b> from identifiers such as class names, module paths, or agent-supplied semantic tags.

<ul>
<li><b>Human authors</b> get consistent default glyphs when a new node type appears in a graph.</li>
<li><b>Agents</b> generate or refresh glyphs while refactoring so layout clusters stay visually coherent at zoomed-out scale.</li>
<li><b>Caching</b> (hash of identifier + style token → mesh/material asset) keeps regeneration cheap across sessions.</li>
</ul>

See <a href="docs/BUILD.md">BUILD.md</a>, <a href="docs/AGENT_MCP.md">AGENT_MCP.md</a>, and Phases 0.1–0.2 in <a href="IMPLEMENTATION_PLAN.md">IMPLEMENTATION_PLAN.md</a> for forma, cache paths, and graph validation.

</details>
</blockquote>

---

<blockquote>
<details>
<summary><b>🔌 The instance hull (<code>hull_v1</code>), halos, and ports</b></summary>
<hr style="border: 1px solid gray;">

<p><b>What is a hull?</b> In Atomic, a <b>hull</b> is the <b>shared instance frame</b> around a node’s class glyph—not part of the class mesh, and identical in layout for every instance. It is an <b>open cylinder</b> (no sidewalls): the origami <b>core</b> sits on the axis like a power source, while all wiring attaches to the <b>top pole</b> (inputs) and <b>bottom pole</b> (outputs). That separation exists because class shapes are too different for a single “pin equator” on each origami mesh.</p>

<p>On disk, each node declares which hull rig it uses via <code>instance_frame</code>. Phase <b>0.2</b> defines one variant: <code>hull_v1</code> (see <code>devlog/samples/example.3vpl</code>). Future hull versions could change ring rules or spacing without breaking stable <code>port_id</code>s inside a version.</p>

<p><b>Halos</b> are the concentric port rings on each pole of the hull—plus a <b>center exec hub</b> for control flow—not the hull itself. Atomic separates <b>type art</b> (core) from <b>instance chrome</b> (hull + halos):</p>

<ul>
<li><b>Class core</b> — unique origami glyph per <code>symbol_id</code> (<code>glyph_ref</code>).</li>
<li><b>Hull</b> — top/bottom poles only; flow convention is <b>in from the top</b>, <b>out from the bottom</b>.</li>
<li><b>Top / bottom halos</b> — two concentric rings per pole (slight vertical offset for side readability) and a center exec hub.</li>
<li><b>Outer rings</b> — property <b>setters</b> in (top only); official <b>returns</b> and getters out (bottom).</li>
<li><b>Inner rings</b> — one top port per <b>method invocation</b> (call site), not per method; bottom inner for <b>side effects</b> / callbacks / external refs; bottom outer pairs 1:1 with returns.</li>
<li><b>Invocation ports</b> — five callers to the same setter ⇒ five top outer ports on the callee instance (see parking lot if halos overcrowd).</li>
</ul>

<b>Focus LOD</b> is a <b>multi-level zoom</b> (cluster → inside hull → class members → property/method): exterior shows <b>one spline per invocation</b> with thickness from <b>typed-width throughput</b> (max derived at load); inside the hull, caller <b>origami</b>, per-arg domes, and a merging <b>harness</b> into methods (properties toward the hull periphery, methods toward center). Names appear <b>only when zoomed inside</b>; value vs <b>reference</b> properties use distinct colors and navigation jumps to the referenced hull.

Normative spec: <a href="docs/NODE_VISUAL_MODEL.md"><code>docs/NODE_VISUAL_MODEL.md</code></a>. <code>.3vpl</code> <code>port_manifest</code> and edges ship in <b>0.2</b>; splines, collapse, and interior LOD in <b>0.5+</b>.

</details>
</blockquote>

---

<blockquote>
<details>
<summary><b>📡 Hot-reload, IPC, and live debugging</b></summary>
<hr style="border: 1px solid gray;">

Candidate transport between volume manager and Windows VM agents: <b>gRPC</b>, <b>ZeroMQ</b>, or <b>WebSockets</b> on the virtualized LAN.

The VPL viewport should show <b>frame-batched</b> execution feedback (pulses per graph region, heatmaps) rather than per-node network chatter—especially when telemetry crosses VirtIO/vSwitch on an on-prem host.

<i>(Placeholder — telemetry schema, privacy, replay recordings.)</i>

</details>
</blockquote>

---

<blockquote>
<details>
<summary><b>📁 <code>.3vplproj</code> solution and context binding</b></summary>
<hr style="border: 1px solid gray;">

Mirror the Visual Studio <code>.sln</code> / <code>.csproj</code> pattern: a manifest (<code>.3vplproj</code>) points at a graph (<code>.3vpl</code>). **Container-only** graphs may use a **minimal** proj (graph path only). When any node crosses into a **DCC VM / host PC**, the proj stores <code>target_bindings[]</code> and nodes optionally reference them via <code>host_binding.binding_id</code> so paths and handles restore on reopen.

**Minimal** (no DCC boundary):

```json
{
  "project_version": "1.0",
  "vpl_graph_file": "example.3vpl"
}
```

**Full binding** (README sketch — canonical for Phase 0.2 schema):

```json
{
  "project_version": "1.0",
  "vpl_graph_file": "wheel_suspension_logic.3vpl",
  "language_mode": "universal_ir",
  "target_bindings": [
    {
      "binding_id": "primary_wheel",
      "host_vm": "WinVM_02",
      "application": {
        "name": "Blender",
        "version": "4.3",
        "transpile_target": "python_bpy"
      },
      "asset_context": {
        "file_uri": "smb://nas/projects/rover/rover_main.blend",
        "scene_graph_path": "/Collection/Drivetrain/Wheel_FL",
        "fallback_guid": "a8f9-44c2-910b",
        "native_subpart_token": ""
      }
    }
  ]
}
```

Samples: <code>devlog/samples/</code>. Normative port rules: <a href="docs/NODE_VISUAL_MODEL.md">NODE_VISUAL_MODEL.md</a>.

</details>
</blockquote>

---

<blockquote>
<details>
<summary><b>🔁 Resilient re-binding</b></summary>
<hr style="border: 1px solid gray;">

Store both a <b>hierarchical path</b> (OpenUSD prim path or DCC outliner path) and a <b>fallback GUID</b> so renames and light scene edits do not orphan graphs. Per-host <code>native_subpart_token</code> carries opaque handles where paths are insufficient (CAD topological refs, etc.).

<i>(Placeholder — migration tools, conflict UI when GUID and path disagree.)</i>

</details>
</blockquote>

---

<blockquote>
<details>
<summary><b>⚠️ Engineering challenges (watch list)</b></summary>
<hr style="border: 1px solid gray;">

<details>
<summary style="font-size: 1.15em; display: list-item;">
<span style="display: inline-flex; justify-content: space-between; align-items: baseline; gap: 1.5rem; width: calc(100% - 1.25em); vertical-align: top;"><span style="font-weight: 600;">DCC main-thread locking</span></span>
</summary>

Scene mutation APIs are UI-thread bound; the bridge daemon must queue script updates onto safe ticks (<code>bpy.app.timers</code>, idle events, etc.).

</details>

<details>
<summary style="font-size: 1.15em; display: list-item;">
<span style="display: inline-flex; justify-content: space-between; align-items: baseline; gap: 1.5rem; width: calc(100% - 1.25em); vertical-align: top;"><span style="font-weight: 600;">Sub-part addressing differences</span></span>
</summary>

Unity/USD paths vs. CAD persistent topological IDs; schema must stay extensible per bridge plugin.

</details>

<details>
<summary style="font-size: 1.15em; display: list-item;">
<span style="display: inline-flex; justify-content: space-between; align-items: baseline; gap: 1.5rem; width: calc(100% - 1.25em); vertical-align: top;"><span style="font-weight: 600;">Cross-VM latency for live debugging</span></span>
</summary>

Batch telemetry per frame; target sub-millisecond LAN hops on collocated VMs when possible.

</details>

<i>(Placeholder — expand each into acceptance tests and MVP cut lines.)</i>

</details>
</blockquote>

</details>

<hr style="border: 1px solid gray;">

<a id="control-basics"></a>
<details>
<summary><b>🎮 Control Basics</b></summary>
<hr style="border: 1px solid gray;">

<blockquote>
<details>
<summary><b>✋ 3OS-owned node interaction</b></summary>
<hr style="border: 1px solid gray;">

Atomic <b>does not reinvent XR pointing</b>. Node hover, selection, multi-selection, dragging, and spatial navigation use <b><a href="https://github.com/scifiuiguy/3OS#-control-basics">3OS Control Basics</a></b> (primary/secondary/ternary triggers, telekinesis, voodoo volumes, etc.).

The VPL editor registers as a <b>3OS volume</b> or embedded panel; node widgets participate in the same selection model as other volumetric UI.

<i>(Placeholder — focus rules when pointer crosses app boundary vs. graph panel.)</i>

</details>
</blockquote>

---

<blockquote>
<details>
<summary><b>🧮 Clusters, matrices, and agent layout</b></summary>
<hr style="border: 1px solid gray;">

Default graph presentation: <b>clusters</b> of <b>class hulls</b> per folder, loose vertical “school” layout, splines only via <b>cluster IO nodes</b> across folders (full per-thread paths; hover highlights peer IO when both clusters are visible; <b>Reveal Reference</b> opens the destination cluster).

Agents propose <b>in-cluster</b> layouts after edit bursts and may invoke the <b>forma-backed glyph skill</b> when new symbols need visuals. Normative rules: <a href="docs/CLUSTER_LAYOUT.md"><code>CLUSTER_LAYOUT.md</code></a>. Users drag whole clusters via 3OS telekinesis; micro layout inside a cluster is automated.

<i>(Placeholder — <code>.3vpl</code> multiplicity fields, MCP bulk cluster launch, accessibility sizing.)</i>

</details>
</blockquote>

---

<blockquote>
<details>
<summary><b>🔍 Execution visualization in the field</b></summary>
<hr style="border: 1px solid gray;">

Connectors and nodes should <b>pulse</b> with runtime activity so developers diagnose flows without reading text at microscope zoom—execution-as-MRI metaphor from 3OS’s VPL narrative. Execution ties to the **center exec hubs** on each pole of the hull; data edges use halo ring ports (see <a href="docs/NODE_VISUAL_MODEL.md">node visual model</a>).

When a <b>method invocation</b> runs, the callee <b>glyph glows</b> and a <b>line renderer</b> highlights active paths from that invocation’s <b>top inner</b> input to each wired output on the bottom — <b>outer</b> halo for official returns and/or <b>inner</b> halo for side-effect outputs (one highlight per connected port, same frame batch as telemetry).

Telemetry arrives from host agents and WASM runtimes (see Architecture).

<i>(Placeholder — color language, filtering, time scrubbing.)</i>

</details>
</blockquote>

---

<blockquote>
<details>
<summary><b>🛠️ Manual overrides (power users)</b></summary>
<hr style="border: 1px solid gray;">

Snap overrides, forced grid spacing, and direct glyph transforms remain available when teaching, presenting, or correcting an agent layout.

<i>(Placeholder — gesture bindings TBD; inherit 3OS combos where possible.)</i>

</details>
</blockquote>

</details>

<hr style="border: 1px solid gray;">

<a id="getting-started"></a>
<details>
<summary><b>🚀 Getting Started</b></summary>
<hr style="border: 1px solid gray;">

<blockquote>
<details>
<summary><b>📂 Repository layout</b></summary>
<hr style="border: 1px solid gray;">

```text
Atomic/
├── README.md          ← you are here
├── legacy/            ← Unity MR prototype (historical reference)
```

<i>(Placeholder — add <code>src/</code>, <code>compiler/</code>, <code>editor/</code>, <code>tools/forma/</code> as they appear.)</i>

</details>
</blockquote>

---

<blockquote>
<details>
<summary><b>🖥️ Deployment hardware (3OS Server + Atomic)</b></summary>
<hr style="border: 1px solid gray;">

Atomic rides on the same <b>3OS Server</b> stack as volume managers and Windows app VMs.

<details>
<summary style="font-size: 1.15em; display: list-item;">
<span style="display: inline-flex; justify-content: space-between; align-items: baseline; gap: 1.5rem; width: calc(100% - 1.25em); vertical-align: top;"><span style="font-weight: 600;">Prototype (now)</span></span>
</summary>

<ul>
<li><b>Hardware:</b> developer <b>RTX 3070 laptop</b>.</li>
</ul>

Two <b>minimal Windows VMs</b> to exercise basic <b>OpenUSD</b> bridges from Blender, Unreal, Unity, and peers. <b>Most Atomic / volume-manager work runs in Docker</b> on the host because VRAM cannot yet host a full farm.

<b>Early priority:</b> validate in-headset on <b>Quest 2</b> before CloudXR via the <a href="IMPLEMENTATION_PLAN.md#quest-testing-ladder">pre-CloudXR testing ladder</a> (sideloaded glyph/graph APKs → 3OS Quest harness → optional Air Link/ALVR). <b>CloudXR</b> to Quest is a Phase <b>0.7</b> task; <b>v1.0.0</b> still requires that stream in the full prototype gate.

</details>

<details>
<summary style="font-size: 1.15em; display: list-item;">
<span style="display: inline-flex; justify-content: space-between; align-items: baseline; gap: 1.5rem; width: calc(100% - 1.25em); vertical-align: top;"><span style="font-weight: 600;">MVP 3OS Server</span></span>
</summary>

<ul>
<li><b>Hardware:</b> <b>Puget Systems</b> workstation — <b>3× NVIDIA Ada 5000</b> + <b>1× Ada 6000</b>.</li>
</ul>

<b>One volume manager</b> on the Ada 6000 compositing a <b>shared scene graph</b> to <b>up to three HMD</b> streams; three Ada 5000 GPUs for <b>per-seat DCC</b> (Windows guests / passthrough per runbook); up to <b>three dual-monitor</b> desks on one tower—first multi-seat Puget MVP, not just a bigger single-user box.

</details>

<details>
<summary style="font-size: 1.15em; display: list-item;">
<span style="display: inline-flex; justify-content: space-between; align-items: baseline; gap: 1.5rem; width: calc(100% - 1.25em); vertical-align: top;"><span style="font-weight: 600;">Full 3OS Bay</span></span>
</summary>

<ul>
<li><b>Hardware:</b> <b>AMD EPYC 9004</b> + <b>NVIDIA Pro 6000 Blackwell</b>.</li>
</ul>

Enterprise room-scale spec described in the <a href="https://github.com/scifiuiguy/3OS">3OS README</a>—multi-seat streaming, larger VM count, production dogfooding.

</details>

<i>(Placeholder — VM images, GPU passthrough layout on Puget, Docker compose for volume manager + forma sidecar.)</i>

</details>
</blockquote>

---

<blockquote>
<details>
<summary><b>👩‍💻 For programmers</b></summary>
<hr style="border: 1px solid gray;">

<p><b>Pre-alpha:</b> Atomic does not yet have a released build available for testing on <b>Meta Quest</b> (or other HMDs). A sideloadable Quest build aligned with the 3OS + CloudXR prototype path is <b>coming soon</b>.</p>

<p>Version roadmap <b>v0.0.1 → v1.0.0</b> (CloudXR to Quest 2 in Phase <b>0.7</b>; full RTX 3070 prototype at <b>v1.0.0</b>): <a href="IMPLEMENTATION_PLAN.md"><code>IMPLEMENTATION_PLAN.md</code></a>.</p>

Toolchain <b>not yet wired</b> at repo root. Target flow (draft):

```bash
git clone https://github.com/scifiuiguy/atomic.git
cd atomic
# build steps TBD — compiler, IR, wasm backend, 3OS plugin, forma glyph tool
```

On the <b>laptop prototype</b>, expect day-to-day iteration inside the <b>volume-manager container</b> (graphs, IR, glyph skill) with <b>two lightweight VMs</b> only for host-app smoke tests—not full production DCC load.

<p>Build: see <a href="docs/BUILD.md"><code>docs/BUILD.md</code></a> (Cargo workspace + CMake; <code>third_party/3OS</code> submodule pinned in <code>docs/COMPAT.md</code>).</p>

</details>
</blockquote>

---

<blockquote>
<details>
<summary><b>🎨 For spatial authors &amp; tech artists</b></summary>
<hr style="border: 1px solid gray;">

<ol>
<li>Stand up a <b><a href="https://github.com/scifiuiguy/3OS">3OS</a></b> workspace when available in your environment.</li>
<li>Open or create a <code>.3vplproj</code> beside your <code>.3vpl</code> graph (see <code>examples/</code> locally for draft JSON).</li>
<li>Bind targets through the 3OS bridge when attaching scripts to selections in host apps.</li>
</ol>

<i>(Placeholder — designer-facing docs, icon sheet, sample graphs.)</i>

</details>
</blockquote>

---


</details>

<hr style="border: 1px solid gray;">

