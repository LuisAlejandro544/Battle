"""
Generador Blender (bpy) del fogonazo animado del fusil 7.62 (fogonazo_762.glb).
Importa la malla base exportada por Sculta (o genera un reemplazo equivalente si no se pasa
--from-sculta), añade la acción de animación `fogonazo_disparo` a 60 FPS (~83 ms):
  - Explosión de escala 0.0 -> 1.28 -> 0.82 -> 0.0
  - Rotación axial (roll) aleatoria/base sobre el eje +X
  - Parpadeo emisivo en los materiales incandescentes
Exporta un GLB con las curvas de animación listas para Vulkan 1.1 / glTF 2.0.
"""

import argparse
import math
import os
import sys


def parse_args() -> argparse.Namespace:
    argv = sys.argv[sys.argv.index("--") + 1 :] if "--" in sys.argv else []
    parser = argparse.ArgumentParser(description="Hornea animación del fogonazo 7.62 en GLB")
    parser.add_argument("--from-sculta", dest="from_sculta", default="", help="Ruta al GLB base de Sculta")
    parser.add_argument("--out", required=True, help="Ruta de salida del GLB animado")
    parser.add_argument("--fps", type=int, default=60, help="Cuadros por segundo de la animación")
    return parser.parse_args(argv)


def crear_malla_fallback(bpy_mod):
    """Construye un cono simple si no se proporcionó --from-sculta."""
    bpy_mod.ops.mesh.primitive_cone_add(
        vertices=8, radius1=0.088, radius2=0.008, depth=0.40,
        location=(0.20, 0.0, 0.0), rotation=(0.0, math.radians(90.0), 0.0),
    )
    obj = bpy_mod.context.active_object
    obj.name = "fogonazo_nucleo_fallback"
    return [obj]


def animar_fogonazo(bpy_mod, objetos, fps: int) -> None:
    scene = bpy_mod.context.scene
    scene.render.fps = fps
    scene.frame_start = 1
    scene.frame_end = 5  # ~83 ms a 60 FPS

    # Pivote maestro en el origen (se ancla a muzzle_anchor del fusil).
    bpy_mod.ops.object.empty_add(type="PLAIN_AXES", location=(0.0, 0.0, 0.0))
    raiz = bpy_mod.context.active_object
    raiz.name = "fogonazo_raiz"
    raiz.rotation_mode = "XYZ"

    for obj in objetos:
        if obj.parent is None and obj is not raiz:
            obj.parent = raiz

    # Curva de explosión: fotograma -> (escala_xyz, roll_grados_en_x)
    claves = [
        (1, (0.01, 0.01, 0.01), 0.0),
        (2, (1.28, 1.15, 1.15), 14.0),
        (3, (0.94, 0.86, 0.86), 31.0),
        (4, (0.58, 0.48, 0.48), 49.0),
        (5, (0.01, 0.01, 0.01), 62.0),
    ]

    raiz.animation_data_create()
    action = bpy_mod.data.actions.new(name="fogonazo_disparo")
    raiz.animation_data.action = action

    for frame, escala, roll_deg in claves:
        raiz.scale = escala
        raiz.rotation_euler = (math.radians(roll_deg), 0.0, 0.0)
        raiz.keyframe_insert(data_path="scale", frame=frame)
        raiz.keyframe_insert(data_path="rotation_euler", frame=frame)

    # Parpadeo de intensidad emisiva en todos los materiales del fogonazo.
    energias = [(1, 0.0), (2, 8.5), (3, 5.2), (4, 2.4), (5, 0.0)]
    materiales_vistos = set()
    for obj in objetos:
        if not obj.data or not hasattr(obj.data, "materials"):
            continue
        for mat in obj.data.materials:
            if mat is None or mat.name in materiales_vistos or not mat.use_nodes:
                continue
            materiales_vistos.add(mat.name)
            bsdf = next((n for n in mat.node_tree.nodes if n.type == "BSDF_PRINCIPLED"), None)
            if bsdf and "Emission Strength" in bsdf.inputs:
                inp = bsdf.inputs["Emission Strength"]
                for frame, val in energias:
                    inp.default_value = val
                    inp.keyframe_insert(data_path="default_value", frame=frame)

    # Guarda la acción en una pista NLA para que el exportador glTF la incluya siempre.
    track = raiz.animation_data.nla_tracks.new()
    track.name = "fogonazo_disparo"
    track.strips.new(action.name, int(action.frame_range[0]), action)


def main() -> None:
    args = parse_args()
    import bpy  # type: ignore

    bpy.ops.wm.read_factory_settings(use_empty=True)
    if args.from_sculta and os.path.exists(args.from_sculta):
        bpy.ops.import_scene.gltf(filepath=args.from_sculta)
        objetos = [obj for obj in bpy.context.scene.objects if obj.type == "MESH"]
    else:
        objetos = crear_malla_fallback(bpy)

    animar_fogonazo(bpy, objetos, args.fps)

    os.makedirs(os.path.dirname(os.path.abspath(args.out)), exist_ok=True)
    bpy.ops.export_scene.gltf(
        filepath=args.out,
        export_format="GLB",
        export_apply=False,
        export_animations=True,
        export_nla_strips=True,
        export_materials="EXPORT",
    )
    print(f"Fogonazo animado exportado en: {args.out}")


if __name__ == "__main__":
    main()
