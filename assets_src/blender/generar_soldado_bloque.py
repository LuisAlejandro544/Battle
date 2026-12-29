"""
Script regenerador de Blender (bpy) para los soldados bloque 5vs5 (Alpha y Bravo).
Añade esqueleto básico (Armature) con huesos para cabeza, torso, brazos y piernas
so el motor Rust + Vulkan 1.1 puede animar caminar, apuntar, recargar y retroceso.
"""

import os
import sys
import bpy


def parse_arg(flag: str, default: str) -> str:
    if "--" in sys.argv:
        args = sys.argv[sys.argv.index("--") + 1 :]
        if flag in args:
            idx = args.index(flag)
            if idx + 1 < len(args):
                return args[idx + 1]
    return default


def clear_scene() -> None:
    bpy.ops.object.select_all(action="SELECT")
    bpy.ops.object.delete()


def add_rig_bones():
    bpy.ops.object.armature_add(enter_editmode=True, location=(0.0, 0.0, 0.0))
    arm = bpy.context.active_object
    arm.name = "esqueleto_soldado"
    eb = arm.data.edit_bones
    eb[0].name = "raiz"
    eb[0].head = (0, 0, 0)
    eb[0].tail = (0, 0, 0.74)

    specs = [
        ("torso", (0, 0, 0.74), (0, 0, 1.36), "raiz"),
        ("cabeza", (0, 0, 1.36), (0, 0, 1.80), "torso"),
        ("brazo_izq", (-0.36, 0, 1.34), (-0.36, 0, 0.74), "torso"),
        ("brazo_der", (0.36, 0, 1.34), (0.36, -0.45, 1.24), "torso"),
        ("pierna_izq", (-0.12, 0, 0.74), (-0.12, 0, 0.0), "raiz"),
        ("pierna_der", (0.12, 0, 0.74), (0.12, 0, 0.0), "raiz"),
    ]
    for name, head, tail, parent in specs:
        bone = eb.new(name)
        bone.head = head
        bone.tail = tail
        bone.parent = eb[parent]

    bpy.ops.object.mode_set(mode="OBJECT")
    return arm


def recolor_team(team: str) -> None:
    uniform_rgb = (0.20, 0.36, 0.48, 1.0) if team == "alpha" else (0.50, 0.24, 0.18, 1.0)
    helmet_rgb = (0.15, 0.27, 0.38, 1.0) if team == "alpha" else (0.38, 0.17, 0.14, 1.0)
    for mat in bpy.data.materials:
        if not mat.use_nodes:
            continue
        bsdf = mat.node_tree.nodes.get("Principled BSDF")
        if not bsdf:
            continue
        if "uniforme" in mat.name:
            bsdf.inputs["Base Color"].default_value = uniform_rgb
        elif "casco" in mat.name:
            bsdf.inputs["Base Color"].default_value = helmet_rgb


def main():
    team = parse_arg("--team", "alpha")
    sculta_glb = parse_arg("--from-sculta", "android/app/src/main/assets/models/soldado_bloque_alpha.glb")
    out_glb = parse_arg("--out", f"android/app/src/main/assets/models/soldado_bloque_{team}.glb")

    clear_scene()
    if os.path.exists(sculta_glb):
        bpy.ops.import_scene.gltf(filepath=sculta_glb)
    recolor_team(team)
    add_rig_bones()

    os.makedirs(os.path.dirname(out_glb), exist_ok=True)
    bpy.ops.export_scene.gltf(
        filepath=out_glb,
        export_format="GLB",
        export_apply=True,
        export_yup=True,
        export_materials="EXPORT",
    )
    print(f"[Blender] Soldado {team} exportado: {out_glb}")


if __name__ == "__main__":
    main()
