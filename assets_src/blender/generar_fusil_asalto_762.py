"""
Script regenerador de Blender (bpy) para el fusil de asalto 7.62 estilo bloque.
Permite regenerar el archivo .glb en cualquier momento sin guardar binarios pesados en Git.

Uso (headless en servidor o GitHub Actions):
    blender -b -P assets_src/blender/generar_fusil_asalto_762.py -- --out android/app/src/main/assets/models/fusil_asalto_762.glb
Si existe el .glb previo exportado por Sculta, este script lo importa, aplica escala,
ajusta materiales PBR para Vulkan 1.1, crea el anclaje de boca de cañón ("muzzle") y re-exporta.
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


def ensure_material(name: str, rgba: tuple, metallic: float, roughness: float):
    mat = bpy.data.materials.get(name) or bpy.data.materials.new(name=name)
    mat.use_nodes = True
    bsdf = mat.node_tree.nodes.get("Principled BSDF")
    if bsdf:
        bsdf.inputs["Base Color"].default_value = rgba
        bsdf.inputs["Metallic"].default_value = metallic
        bsdf.inputs["Roughness"].default_value = roughness
    return mat


def add_box(name: str, size: tuple, loc: tuple, rot_deg: tuple, mat):
    bpy.ops.mesh.primitive_cube_add(size=1.0, location=loc)
    obj = bpy.context.active_object
    obj.name = name
    obj.scale = size
    obj.rotation_euler = tuple(r * 3.14159265 / 180.0 for r in rot_deg)
    bpy.ops.object.transform_apply(location=False, rotation=True, scale=True)
    obj.data.materials.append(mat)
    return obj


def build_procedural_rifle():
    steel = ensure_material("acero_pavonado", (0.14, 0.15, 0.17, 1.0), 0.88, 0.34)
    dark = ensure_material("acero_oscuro", (0.08, 0.09, 0.10, 1.0), 0.92, 0.40)
    wood = ensure_material("madera_nogal", (0.43, 0.21, 0.09, 1.0), 0.0, 0.74)
    mag_mat = ensure_material("polimero_cargador", (0.24, 0.17, 0.12, 1.0), 0.0, 0.58)
    brass = ensure_material("mira_laton", (0.76, 0.62, 0.28, 1.0), 0.90, 0.28)

    add_box("cajon_inferior", (0.26, 0.044, 0.068), (0.0, 0.0, 0.0), (0, 0, 0), steel)
    add_box("tapa_superior", (0.245, 0.040, 0.028), (-0.005, 0.0, 0.046), (0, 0, 0), dark)
    add_box("culata_cuello", (0.078, 0.038, 0.056), (-0.165, 0.0, -0.008), (0, 8, 0), wood)
    add_box("culata_cuerpo", (0.195, 0.038, 0.090), (-0.285, 0.0, -0.032), (0, 7, 0), wood)
    add_box("cantonera", (0.018, 0.040, 0.100), (-0.382, 0.0, -0.046), (0, 7, 0), dark)
    add_box("empunadura", (0.042, 0.032, 0.118), (-0.095, 0.0, -0.080), (0, 18, 0), wood)
    add_box("guardamanos_inf", (0.175, 0.044, 0.044), (0.214, 0.0, 0.0), (0, 0, 0), wood)
    add_box("guardamanos_sup", (0.132, 0.036, 0.028), (0.206, 0.0, 0.046), (0, 0, 0), wood)
    add_box("canon_principal", (0.320, 0.020, 0.020), (0.390, 0.0, 0.008), (0, 0, 0), steel)
    add_box("tubo_gases", (0.195, 0.018, 0.018), (0.312, 0.0, 0.044), (0, 0, 0), dark)
    add_box("freno_boca", (0.048, 0.025, 0.025), (0.566, 0.0, 0.008), (0, 0, 0), dark)
    add_box("alza_trasera", (0.052, 0.030, 0.024), (0.118, 0.0, 0.066), (0, 0, 0), dark)
    add_box("punto_mira_base", (0.026, 0.024, 0.062), (0.506, 0.0, 0.042), (0, 0, 0), dark)
    add_box("punto_mira_poste", (0.006, 0.006, 0.022), (0.506, 0.0, 0.072), (0, 0, 0), brass)

    # Cargador curvo en tres segmentos integrados para compatibilidad con Vulkan 1.1
    add_box("cargador_sup", (0.066, 0.030, 0.075), (0.066, 0.0, -0.064), (0, -14, 0), mag_mat)
    add_box("cargador_med", (0.064, 0.030, 0.075), (0.088, 0.0, -0.128), (0, -24, 0), mag_mat)
    add_box("cargador_inf", (0.062, 0.030, 0.075), (0.122, 0.0, -0.186), (0, -34, 0), mag_mat)


def main():
    out_glb = parse_arg("--out", "android/app/src/main/assets/models/fusil_asalto_762.glb")
    sculta_glb = parse_arg("--from-sculta", "")

    clear_scene()
    if sculta_glb and os.path.exists(sculta_glb):
        bpy.ops.import_scene.gltf(filepath=sculta_glb)
    else:
        build_procedural_rifle()

    # Anclaje vacío usado por Rust/Vulkan para fogonazo, trazadoras y casquillos
    bpy.ops.object.empty_add(type="PLAIN_AXES", location=(0.59, 0.0, 0.008))
    bpy.context.active_object.name = "muzzle_anchor"

    os.makedirs(os.path.dirname(out_glb), exist_ok=True)
    bpy.ops.export_scene.gltf(
        filepath=out_glb,
        export_format="GLB",
        export_apply=True,
        export_yup=True,
        export_materials="EXPORT",
    )
    print(f"[Blender] Exportado: {out_glb}")


if __name__ == "__main__":
    main()
