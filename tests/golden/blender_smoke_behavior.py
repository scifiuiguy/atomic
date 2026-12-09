# Atomic python_bpy transpile (Phase 0.4)
# graph: blender_smoke v0.3.0
# project: blender_smoke.3vpl
# blender: 4.3 (catalog 0.1.0)

import bpy

_PING_PONG_INTERVAL = 0.5
_CP_SIGN = "atomic_ping_pong_sign"
_CP_INTERVAL = "atomic_ping_pong_interval_s"
_DEFAULT_OBJECT = "Cube"

def _atomic_ensure_custom_props(obj):
    if _CP_SIGN not in obj:
        obj[_CP_SIGN] = 1.0
    if _CP_INTERVAL not in obj:
        obj[_CP_INTERVAL] = _PING_PONG_INTERVAL

def _atomic_get_object():
    obj = bpy.data.objects.get(_DEFAULT_OBJECT)
    if obj is None:
        obj = bpy.context.view_layer.objects.active
    if obj is None:
        raise RuntimeError("atomic: no target object")
    _atomic_ensure_custom_props(obj)
    return obj

def _atomic_tick_ping_pong_sign(obj):
    # Main-thread only (see HOST_THREADING.md). Flip sign on interval.
    _atomic_ensure_custom_props(obj)
    import time
    now = time.time()
    last = obj.get("_atomic_last_flip_ts", 0.0)
    interval = float(obj.get(_CP_INTERVAL, _PING_PONG_INTERVAL))
    if now - last >= interval:
        sign = float(obj.get(_CP_SIGN, 1.0))
        obj[_CP_SIGN] = -sign if sign >= 0 else 1.0
        obj["_atomic_last_flip_ts"] = now

def _atomic_apply_uniform_ping_pong_scale(obj, amplitude):
    _atomic_ensure_custom_props(obj)
    sign = float(obj.get(_CP_SIGN, 1.0))
    amp = float(amplitude)
    factor = 1.0 + sign * amp
    obj.scale = (factor, factor, factor)
    try:
        obj.update_tag()
    except Exception:
        pass

def _atomic_log(message):
    print(f"[atomic] {message}")

_ATOMIC_ENV = {}

def _atomic_resolve_slot(node_id, port_id, env):
    key = f"{node_id}.{port_id}"
    if key in env:
        return env[key]
    raise KeyError(f"atomic: missing data {key}")

_ATOMIC_ENV["amplitude.amplitude_out"] = 0.12

def _atomic_on_tick():
    env = dict(_ATOMIC_ENV)
    object = _atomic_get_object()
    env["get_object.get_object_out"] = object
    env["ping.ping_object_in"] = _atomic_resolve_slot("get_object", "get_object_out", env)
    _atomic_tick_ping_pong_sign(_atomic_resolve_slot("ping", "ping_object_in", env))
    env["scale.scale_object_in"] = _atomic_resolve_slot("get_object", "get_object_out", env)
    env["scale.scale_amplitude_in"] = _atomic_resolve_slot("amplitude", "amplitude_out", env)
    _atomic_apply_uniform_ping_pong_scale(_atomic_resolve_slot("scale", "scale_object_in", env), _atomic_resolve_slot("scale", "scale_amplitude_in", env))
    _atomic_log("ping-pong tick")
    return _PING_PONG_INTERVAL

_atomic_timer = None

def atomic_register_tick():
    global _atomic_timer
    if _atomic_timer is not None:
        bpy.app.timers.unregister(_atomic_timer)
    _atomic_timer = bpy.app.timers.register(_atomic_on_tick, first_interval=0.1)

def atomic_unregister_tick():
    global _atomic_timer
    if _atomic_timer is not None:
        bpy.app.timers.unregister(_atomic_timer)
        _atomic_timer = None

if __name__ == "__main__":
    atomic_register_tick()