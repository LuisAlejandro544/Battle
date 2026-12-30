"""
Script maestro para regenerar TODOS los archivos .glb desde sus recetas .sculta y .py.
Pensado para ejecutarse en GitHub Actions o cualquier entorno con Sculta + Blender.
"""

import os
import subprocess
import sys

ROOT = os.path.abspath(os.path.join(os.path.dirname(__file__), "..", ".."))
OUT_MODELS = os.path.join(ROOT, "android", "app", "src", "main", "assets", "models")
OUT_RENDERS = os.path.join(ROOT, "src", "assets", "renders")


def run(cmd: list[str]) -> None:
    print(">>", " ".join(cmd))
    subprocess.run(cmd, check=True, cwd=ROOT)


def main() -> None:
    os.makedirs(OUT_MODELS, exist_ok=True)
    os.makedirs(OUT_RENDERS, exist_ok=True)

    sculta_bin = os.environ.get("SCULTA_BIN", "sculta")
    blender_bin = os.environ.get("BLENDER_BIN", "blender")

    jobs = [
        ("fusil_asalto_762_piezas.sculta", "fusil_asalto_762.glb", "fusil_asalto_762_iso.png", "iso"),
        ("manos_fps.sculta", "manos_fps.glb", "manos_fps_iso.png", "iso"),
        ("fogonazo_762.sculta", "fogonazo_762.glb", "fogonazo_762_iso.png", "iso"),
        ("casa_bosque_modulos.sculta", "casa_bosque_modulos.glb", "casa_bosque_modulos_iso.png", "iso"),
        ("personaje_bloque_piezas.sculta", "soldado_bloque_alpha.glb", "soldado_bloque_quad.png", "quad"),
        ("arbol_pino_destructible.sculta", "arbol_pino_destructible.glb", "arbol_pino_iso.png", "iso"),
        ("arbol_pino_danado.sculta", "arbol_pino_danado.glb", "arbol_pino_danado_iso.png", "iso"),
        ("bosque_tactico_5v5.sculta", "bosque_tactico_5v5.glb", "bosque_tactico_5v5_iso.png", "iso"),
    ]

    for src, glb, png, view in jobs:
        run([
            sculta_bin, "eval", "--scene", "--no-strict",
            "--out", os.path.join(OUT_MODELS, glb),
            "--render", os.path.join(OUT_RENDERS, png),
            "--view", view, "--aa", "--size", "960",
            os.path.join(ROOT, "assets_src", "sculta", src),
        ])

    # Render ortográfico cuádruple adicional del fogonazo para inspección de pétalos y gases.
    run([
        sculta_bin, "eval", "--scene", "--no-strict",
        "--render", os.path.join(OUT_RENDERS, "fogonazo_762_quad.png"),
        "--view", "quad", "--aa", "--size", "960",
        os.path.join(ROOT, "assets_src", "sculta", "fogonazo_762.sculta"),
    ])

    if os.environ.get("SKIP_BLENDER", "0") != "1":
        run([blender_bin, "-b", "--python-exit-code", "1", "-P", os.path.join(ROOT, "assets_src", "blender", "generar_fusil_asalto_762.py"), "--", "--from-sculta", os.path.join(OUT_MODELS, "fusil_asalto_762.glb"), "--out", os.path.join(OUT_MODELS, "fusil_asalto_762.glb")])
        run([blender_bin, "-b", "--python-exit-code", "1", "-P", os.path.join(ROOT, "assets_src", "blender", "generar_soldado_bloque.py"), "--", "--team", "bravo", "--from-sculta", os.path.join(OUT_MODELS, "soldado_bloque_alpha.glb"), "--out", os.path.join(OUT_MODELS, "soldado_bloque_bravo.glb")])
        run([blender_bin, "-b", "--python-exit-code", "1", "-P", os.path.join(ROOT, "assets_src", "blender", "generar_mapa_bosque.py"), "--", "--cabin-glb", os.path.join(OUT_MODELS, "casa_bosque_modulos.glb"), "--out", os.path.join(OUT_MODELS, "mapa_bosque_5v5.glb")])
        run([blender_bin, "-b", "--python-exit-code", "1", "-P", os.path.join(ROOT, "assets_src", "blender", "generar_fogonazo_animado.py"), "--", "--from-sculta", os.path.join(OUT_MODELS, "fogonazo_762.glb"), "--out", os.path.join(OUT_MODELS, "fogonazo_762.glb")])
        run([blender_bin, "-b", "--python-exit-code", "1", "-P", os.path.join(ROOT, "assets_src", "blender", "generar_animaciones_combate.py"), "--", "--weapon-in", os.path.join(OUT_MODELS, "fusil_asalto_762.glb"), "--weapon-out", os.path.join(OUT_MODELS, "fusil_asalto_762.glb"), "--soldier-in", os.path.join(OUT_MODELS, "soldado_bloque_alpha.glb"), "--soldier-out", os.path.join(OUT_MODELS, "soldado_bloque_alpha.glb")])

    print("Regeneración completa.")


if __name__ == "__main__":
    try:
        main()
    except Exception as exc:
        print(f"Error regenerando assets: {exc}", file=sys.stderr)
        sys.exit(1)
