# Atomic Host add-on (Phase 0.4) — load transpiled behavior on main thread via bpy.app.timers.

bl_info = {
    "name": "Atomic Host (Phase 0.4)",
    "author": "Atomic",
    "version": (0, 4, 0),
    "blender": (4, 3, 0),
    "location": "View3D > Sidebar > Atomic",
    "description": "Load atomic transpiled *_behavior.py and register tick timers",
    "category": "Development",
}

import importlib.util
import os
from pathlib import Path

import bpy

_behavior_module = None
_behavior_path = ""


def _load_behavior(path: str):
    global _behavior_module, _behavior_path
    path = os.path.abspath(path)
    if not os.path.isfile(path):
        raise FileNotFoundError(path)
    spec = importlib.util.spec_from_file_location("atomic_behavior", path)
    if spec is None or spec.loader is None:
        raise RuntimeError(f"cannot load {path}")
    mod = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(mod)
    _behavior_module = mod
    _behavior_path = path
    return mod


class ATOMIC_OT_load_run(bpy.types.Operator):
    bl_idname = "atomic.load_run_behavior"
    bl_label = "Load & Run"
    bl_description = "Import behavior script and register bpy.app.timers tick"

    def execute(self, context):
        path = context.scene.atomic_behavior_path
        try:
            mod = _load_behavior(path)
        except Exception as exc:
            self.report({"ERROR"}, str(exc))
            return {"CANCELLED"}
        if hasattr(mod, "atomic_unregister_tick"):
            mod.atomic_unregister_tick()
        if hasattr(mod, "atomic_register_tick"):
            mod.atomic_register_tick()
            self.report({"INFO"}, f"Running {path}")
            return {"FINISHED"}
        self.report({"ERROR"}, "Script missing atomic_register_tick()")
        return {"CANCELLED"}


class ATOMIC_OT_stop(bpy.types.Operator):
    bl_idname = "atomic.stop_behavior"
    bl_label = "Stop"

    def execute(self, context):
        global _behavior_module
        if _behavior_module and hasattr(_behavior_module, "atomic_unregister_tick"):
            _behavior_module.atomic_unregister_tick()
            self.report({"INFO"}, "Timer stopped")
        return {"FINISHED"}


class ATOMIC_PT_panel(bpy.types.Panel):
    bl_label = "Atomic"
    bl_idname = "ATOMIC_PT_panel"
    bl_space_type = "VIEW_3D"
    bl_region_type = "UI"
    bl_category = "Atomic"

    def draw(self, context):
        layout = self.layout
        layout.prop(context.scene, "atomic_behavior_path", text="Behavior script")
        layout.operator("atomic.load_run_behavior")
        layout.operator("atomic.stop_behavior")


classes = (
    ATOMIC_OT_load_run,
    ATOMIC_OT_stop,
    ATOMIC_PT_panel,
)


def register():
    for cls in classes:
        bpy.utils.register_class(cls)
    bpy.types.Scene.atomic_behavior_path = bpy.props.StringProperty(
        name="Behavior script",
        subtype="FILE_PATH",
        default="",
    )


def unregister():
    global _behavior_module
    if _behavior_module and hasattr(_behavior_module, "atomic_unregister_tick"):
        try:
            _behavior_module.atomic_unregister_tick()
        except Exception:
            pass
    del bpy.types.Scene.atomic_behavior_path
    for cls in reversed(classes):
        bpy.utils.unregister_class(cls)


if __name__ == "__main__":
    register()