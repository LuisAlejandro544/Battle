"""
Generador Blender (bpy) de animaciones de combate para el fusil 7.62 y el soldado bloque.
Crea acciones NLA claveadas a 60 FPS sin depender de rigs externos ni licencias copyleft:
  - Fusil: arma_reposo, arma_disparo_retroceso, arma_ciclo_cerrojo, arma_recarga.
  - Soldado: soldado_idle, soldado_caminar, soldado_apuntar, soldado_agacharse,
             soldado_retroceso_hombro, soldado_caido.
Exporta archivos GLB compatibles con glTF 2.0 y Vulkan 1.1.
"""

import argparse
import math
import os
import sys


def parse_args() -> argparse.Namespace:
    argv = sys.argv[sys.argv.index("--") + 1 :] if "--" in sys.argv else []
    parser = argparse.ArgumentParser(description="Genera acciones de combate en GLB")
    parser.add_argument("--weapon-in", dest="weapon_in", default="", help="GLB base del fusil 7.62")
    parser.add_argument("--weapon-out", dest="weapon_out", default="", help="GLB animado del fusil")
    parser.add_argument("--soldier-in", dest="soldier_in", default="", help="GLB base del soldado")
    parser.add_argument("--soldier-out", dest="soldier_out", default="", help="GLB animado del soldado")
    parser.add_argument("--fps", type=int, default=60, help="Cuadros por segundo")
    return parser.parse_args(argv)


def agregar_accion_nla(bpy_mod, obj, nombre: str, claves) -> None:
    """Inserta claves (frame, pos_xyz, rot_deg_xyz, scale_xyz) y registra la pista NLA."""
    if obj.animation_data is None:
        obj.animation_data_create()
    action = bpy_mod.data.actions.new(name=nombre)
    obj.animation_data.action = action
    obj.rotation_mode = "XYZ"

    for frame, loc, rot_deg, scale in claves:
        obj.location = loc
        obj.rotation_euler = tuple(math.radians(a) for a in rot_deg)
        obj.scale = scale
        obj.keyframe_insert(data_path="location", frame=frame)
        obj.keyframe_insert(data_path="rotation_euler", frame=frame)
        obj.keyframe_insert(data_path="scale", frame=frame)

    track = obj.animation_data.nla_tracks.new()
    track.name = nombre
    track.strips.new(action.name, int(action.frame_range[0]), action)


def construir_pivote_maestro(bpy_mod, nombre: str, glb_in: str):
    bpy_mod.ops.wm.read_factory_settings(use_empty=True)
    if glb_in and os.path.exists(glb_in):
        bpy_mod.ops.import_scene.gltf(filepath=glb_in)
        mallas = [o for o in bpy_mod.context.scene.objects if o.type == "MESH"]
    else:
        bpy_mod.ops.mesh.primitive_cube_add(size=0.4, location=(0.0, 0.0, 0.2))
        mallas = [bpy_mod.context.active_object]

    bpy_mod.ops.object.empty_add(type="PLAIN_AXES", location=(0.0, 0.0, 0.0))
    raiz = bpy_mod.context.active_object
    raiz.name = nombre
    for obj in mallas:
        if obj.parent is None and obj is not raiz:
            obj.parent = raiz
    return raiz


def exportar_fusil(bpy_mod, glb_in: str, glb_out: str, fps: int) -> None:
    raiz = construir_pivote_maestro(bpy_mod, "fusil_762_raiz", glb_in)
    bpy_mod.context.scene.render.fps = fps

    agregar_accion_nla(bpy_mod, raiz, "arma_reposo", [
        (1, (0.0, 0.0, 0.0), (0.0, 0.0, 0.0), (1.0, 1.0, 1.0)),
        (60, (0.0, 0.0, 0.006), (0.0, -0.4, 0.0), (1.0, 1.0, 1.0)),
        (120, (0.0, 0.0, 0.0), (0.0, 0.0, 0.0), (1.0, 1.0, 1.0)),
    ])

    agregar_accion_nla(bpy_mod, raiz, "arma_disparo_retroceso", [
        (1, (0.0, 0.0, 0.0), (0.0, 0.0, 0.0), (1.0, 1.0, 1.0)),
        (3, (-0.055, 0.0, 0.012), (0.0, -6.5, 0.8), (1.0, 1.0, 1.0)),
        (7, (-0.022, 0.0, 0.005), (0.0, -2.4, 0.2), (1.0, 1.0, 1.0)),
        (11, (0.0, 0.0, 0.0), (0.0, 0.0, 0.0), (1.0, 1.0, 1.0)),
    ])

    agregar_accion_nla(bpy_mod, raiz, "arma_ciclo_cerrojo", [
        (1, (0.0, 0.0, 0.0), (0.0, 0.0, 0.0), (1.0, 1.0, 1.0)),
        (3, (-0.042, 0.002, 0.003), (1.2, -1.5, 0.0), (1.0, 1.0, 1.0)),
        (6, (0.0, 0.0, 0.0), (0.0, 0.0, 0.0), (1.0, 1.0, 1.0)),
    ])

    agregar_accion_nla(bpy_mod, raiz, "arma_recarga", [
        (1, (0.0, 0.0, 0.0), (0.0, 0.0, 0.0), (1.0, 1.0, 1.0)),
        (20, (0.0, -0.04, -0.06), (22.0, -14.0, 8.0), (1.0, 1.0, 1.0)),
        (58, (0.02, -0.03, -0.04), (18.0, -10.0, 6.0), (1.0, 1.0, 1.0)),
        (82, (-0.015, 0.0, 0.015), (4.0, -4.0, 0.0), (1.0, 1.0, 1.0)),
        (114, (0.0, 0.0, 0.0), (0.0, 0.0, 0.0), (1.0, 1.0, 1.0)),
    ])

    os.makedirs(os.path.dirname(os.path.abspath(glb_out)), exist_ok=True)
    bpy_mod.ops.export_scene.gltf(
        filepath=glb_out, export_format="GLB", export_animations=True, export_nla_strips=True,
    )
    print(f"Fusil animado exportado en: {glb_out}")


def exportar_soldado(bpy_mod, glb_in: str, glb_out: str, fps: int) -> None:
    raiz = construir_pivote_maestro(bpy_mod, "soldado_bloque_raiz", glb_in)
    bpy_mod.context.scene.render.fps = fps

    agregar_accion_nla(bpy_mod, raiz, "soldado_idle", [
        (1, (0.0, 0.0, 0.0), (0.0, 0.0, 0.0), (1.0, 1.0, 1.0)),
        (45, (0.0, 0.0, 0.018), (0.0, 0.0, 0.0), (1.0, 1.0, 1.015)),
        (90, (0.0, 0.0, 0.0), (0.0, 0.0, 0.0), (1.0, 1.0, 1.0)),
    ])

    agregar_accion_nla(bpy_mod, raiz, "soldado_caminar", [
        (1, (0.0, 0.0, 0.0), (2.0, 0.0, 0.0), (1.0, 1.0, 1.0)),
        (15, (0.0, 0.0, 0.045), (3.5, 2.5, 0.0), (1.0, 1.0, 1.0)),
        (30, (0.0, 0.0, 0.0), (2.0, 0.0, 0.0), (1.0, 1.0, 1.0)),
        (45, (0.0, 0.0, 0.045), (3.5, -2.5, 0.0), (1.0, 1.0, 1.0)),
        (60, (0.0, 0.0, 0.0), (2.0, 0.0, 0.0), (1.0, 1.0, 1.0)),
    ])

    agregar_accion_nla(bpy_mod, raiz, "soldado_apuntar", [
        (1, (0.0, 0.0, -0.02), (6.0, 0.0, -8.0), (1.0, 1.0, 1.0)),
        (30, (0.0, 0.0, -0.02), (6.0, 0.0, -8.0), (1.0, 1.0, 1.0)),
    ])

    agregar_accion_nla(bpy_mod, raiz, "soldado_agacharse", [
        (1, (0.0, 0.0, 0.0), (0.0, 0.0, 0.0), (1.0, 1.0, 1.0)),
        (14, (0.0, 0.0, -0.32), (10.0, 0.0, 0.0), (1.0, 1.0, 0.78)),
    ])

    agregar_accion_nla(bpy_mod, raiz, "soldado_retroceso_hombro", [
        (1, (0.0, 0.0, 0.0), (0.0, 0.0, 0.0), (1.0, 1.0, 1.0)),
        (4, (-0.04, 0.0, 0.0), (-5.5, 0.0, 2.0), (1.0, 1.0, 1.0)),
        (12, (0.0, 0.0, 0.0), (0.0, 0.0, 0.0), (1.0, 1.0, 1.0)),
    ])

    agregar_accion_nla(bpy_mod, raiz, "soldado_caido", [
        (1, (0.0, 0.0, 0.0), (0.0, 0.0, 0.0), (1.0, 1.0, 1.0)),
        (18, (0.0, 0.0, 0.08), (-52.0, 8.0, 0.0), (1.0, 1.0, 1.0)),
        (32, (0.0, 0.0, 0.14), (-88.0, 12.0, 0.0), (1.0, 1.0, 1.0)),
    ])

    os.makedirs(os.path.dirname(os.path.abspath(glb_out)), exist_ok=True)
    bpy_mod.ops.export_scene.gltf(
        filepath=glb_out, export_format="GLB", export_animations=True, export_nla_strips=True,
    )
    print(f"Soldado animado exportado en: {glb_out}")


def main() -> None:
    args = parse_args()
    import bpy  # type: ignore

    if args.weapon_out:
        exportar_fusil(bpy, args.weapon_in, args.weapon_out, args.fps)
    if args.soldier_out:
        exportar_soldado(bpy, args.soldier_in, args.soldier_out, args.fps)


if __name__ == "__main__":
    main()
