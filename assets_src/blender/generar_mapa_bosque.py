"""
Script regenerador de Blender (bpy) para el mapa completo Bosque Táctico 5vs5.
Genera el terreno ondulado, la cabaña destructible por paneles, pinos con ramas/copas
separadas para física de caída, rocas de cobertura y marcadores de despliegue (Alpha/Bravo).
Además renderiza una vista previa en PNG cuando se pasa --render.
"""

import math
import os
import random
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


def mat_pbr(name: str, rgba: tuple, roughness: float = 0.9, metallic: float = 0.0):
    m = bpy.data.materials.get(name) or bpy.data.materials.new(name=name)
    m.use_nodes = True
    bsdf = m.node_tree.nodes.get("Principled BSDF")
    if bsdf:
        bsdf.inputs["Base Color"].default_value = rgba
        bsdf.inputs["Roughness"].default_value = roughness
        bsdf.inputs["Metallic"].default_value = metallic
    return m


def terrain_height(x: float, y: float) -> float:
    dist_center = math.hypot(x, y)
    # Claro plano cerca de la cabaña central para juego limpio
    flatten = max(0.0, min(1.0, (dist_center - 8.5) / 14.0))
    return flatten * (math.sin(x * 0.14) * math.cos(y * 0.13) * 1.45)


def build_terrain():
    bpy.ops.mesh.primitive_grid_add(x_subdivisions=32, y_subdivisions=32, size=84.0)
    obj = bpy.context.active_object
    obj.name = "terreno_bosque"
    for v in obj.data.vertices:
        v.co.z = terrain_height(v.co.x, v.co.y)
    obj.data.materials.append(mat_pbr("suelo_bosque", (0.21, 0.34, 0.15, 1.0), 0.96))
    return obj


def spawn_destructible_pine(idx: int, x: float, y: float, bark, dark_leaf, light_leaf):
    z0 = terrain_height(x, y)
    scale = random.uniform(0.85, 1.25)

    bpy.ops.mesh.primitive_cone_add(vertices=8, radius1=0.38 * scale, radius2=0.10 * scale, depth=5.2 * scale, location=(x, y, z0 + 2.6 * scale))
    trunk = bpy.context.active_object
    trunk.name = f"arbol_{idx}_tronco"
    trunk.data.materials.append(bark)

    for tier, (r1, r2, h, z_off, mat) in enumerate([
        (2.0, 0.50, 2.2, 2.9, dark_leaf),
        (1.45, 0.36, 1.9, 4.3, light_leaf),
        (0.90, 0.05, 1.7, 5.6, light_leaf),
    ]):
        bpy.ops.mesh.primitive_cone_add(vertices=8, radius1=r1 * scale, radius2=r2 * scale, depth=h * scale, location=(x, y, z0 + z_off * scale))
        crown = bpy.context.active_object
        crown.name = f"arbol_{idx}_copa_{tier}"
        crown.rotation_euler.z = tier * 0.45
        crown.data.materials.append(mat)


def build_spawns():
    # 5 puntos Alpha (sur) y 5 puntos Bravo (norte)
    for i in range(5):
        bpy.ops.object.empty_add(type="ARROWS", location=(-6.0 + i * 3.0, -22.0, terrain_height(-6.0 + i * 3.0, -22.0)))
        bpy.context.active_object.name = f"spawn_alpha_{i}"
        bpy.ops.object.empty_add(type="ARROWS", location=(-6.0 + i * 3.0, 22.0, terrain_height(-6.0 + i * 3.0, 22.0)))
        bpy.context.active_object.name = f"spawn_bravo_{i}"


def main():
    random.seed(762)
    out_glb = parse_arg("--out", "android/app/src/main/assets/models/mapa_bosque_5v5.glb")
    cabin_glb = parse_arg("--cabin-glb", "android/app/src/main/assets/models/casa_bosque_modulos.glb")
    render_png = parse_arg("--render", "")

    clear_scene()
    build_terrain()

    if os.path.exists(cabin_glb):
        bpy.ops.import_scene.gltf(filepath=cabin_glb)

    bark = mat_pbr("corteza_pino", (0.28, 0.19, 0.11, 1.0), 0.92)
    dark_leaf = mat_pbr("follaje_oscuro", (0.11, 0.27, 0.13, 1.0), 0.88)
    light_leaf = mat_pbr("follaje_claro", (0.17, 0.37, 0.18, 1.0), 0.85)

    for idx in range(28):
        angle = idx * (2.0 * math.pi / 28.0) + random.uniform(-0.15, 0.15)
        radius = random.uniform(11.5, 34.0)
        spawn_destructible_pine(idx, math.cos(angle) * radius, math.sin(angle) * radius, bark, dark_leaf, light_leaf)

    build_spawns()

    os.makedirs(os.path.dirname(out_glb), exist_ok=True)
    bpy.ops.export_scene.gltf(
        filepath=out_glb,
        export_format="GLB",
        export_apply=True,
        export_yup=True,
        export_materials="EXPORT",
    )
    print(f"[Blender] Mapa 5vs5 exportado: {out_glb}")

    if render_png:
        scene = bpy.context.scene
        scene.render.engine = "BLENDER_EEVEE_NEXT" if "BLENDER_EEVEE_NEXT" in bpy.types.RenderSettings.bl_rna.properties["engine"].enum_items else "BLENDER_WORKBENCH"
        scene.render.resolution_x = 1280
        scene.render.resolution_y = 720
        scene.render.filepath = render_png
        bpy.ops.render.render(write_still=True)


if __name__ == "__main__":
    main()
