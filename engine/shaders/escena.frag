#version 450
// Fragment shader principal 3D de Bosque Tactico 5vs5 (Vulkan 1.1).
// Calcula iluminacion hemisferica de bosque, sol direccional, luz de borde (rim),
// brillo especular leve, emisivo (fogonazo 7.62 / trazadoras), niebla y correccion sRGB.

layout(location = 0) in vec3 inWorldPos;
layout(location = 1) in vec3 inWorldNormal;
layout(location = 2) in vec4 inColor;
layout(location = 3) in float inEmissive;
layout(location = 4) in float inIsViewmodel;

layout(set = 0, binding = 0) uniform SceneUbo {
    mat4 viewProj;
    vec4 sunDirIntensity;
    vec4 cameraPosTime;
    vec4 fogColorGamma;
    vec4 fogParams;
} uScene;

layout(push_constant) uniform DrawPush {
    mat4 model;
    vec4 tint;
    vec4 params; // x = boost emisivo, y = flash dano, z = override alpha, w = viewmodel
} uPush;

layout(location = 0) out vec4 outFragColor;

vec3 toSrgbIfNeeded(vec3 linearCol) {
    vec3 mapped = linearCol / (linearCol + vec3(1.0));
    // Re-exposicion suave para que los modelos Sculta tengan colores vivos en pantalla movil.
    mapped = clamp(linearCol * 1.18 / (linearCol * 0.65 + vec3(1.0)), 0.0, 1.0);
    if (uScene.fogColorGamma.w > 0.5) {
        return pow(mapped, vec3(1.0 / 2.2));
    }
    return mapped;
}

void main() {
    vec3 N = normalize(inWorldNormal);
    vec3 L = normalize(uScene.sunDirIntensity.xyz);
    vec3 V = normalize(uScene.cameraPosTime.xyz - inWorldPos);
    vec3 H = normalize(L + V);

    vec3 baseCol = inColor.rgb;

    // Luz emisiva pura para fogonazo 7.62 y trazadoras balisticas.
    if (inEmissive > 0.5) {
        vec3 glow = baseCol * max(inEmissive, 1.0);
        outFragColor = vec4(toSrgbIfNeeded(glow), clamp(inColor.a, 0.0, 1.0));
        return;
    }

    // Ambiente hemisferico: cielo despejado arriba, musgo calido abajo.
    float hemi = clamp(N.y * 0.5 + 0.5, 0.0, 1.0);
    vec3 ambientSky = vec3(0.30, 0.39, 0.46);
    vec3 ambientGround = vec3(0.14, 0.13, 0.09);
    vec3 ambient = mix(ambientGround, ambientSky, hemi);

    // Sol calido principal + rebote contrario suave para legibilidad de bloques.
    float ndl = max(dot(N, L), 0.0);
    vec3 sunCol = vec3(1.0, 0.94, 0.80) * uScene.sunDirIntensity.w;
    float fill = max(dot(N, normalize(vec3(-L.x, 0.35, -L.z))), 0.0) * 0.28;
    vec3 fillCol = vec3(0.45, 0.56, 0.68);

    // Especular sutil y rim light para que soldados/fusiles resalten en el bosque.
    float spec = pow(max(dot(N, H), 0.0), 28.0) * 0.22;
    float rim = pow(1.0 - max(dot(N, V), 0.0), 3.0) * 0.18;

    vec3 color = baseCol * (ambient + sunCol * ndl + fillCol * fill)
               + sunCol * spec
               + vec3(0.62, 0.72, 0.78) * rim;

    // Flash breve rojo/blanco al recibir impacto.
    if (uPush.params.y > 0.001) {
        color = mix(color, vec3(1.4, 0.22, 0.14), clamp(uPush.params.y, 0.0, 0.85));
    }

    // Niebla atmosferica solo para geometria del mundo (no para el fusil en primera persona).
    if (inIsViewmodel < 0.5) {
        float dist = length(uScene.cameraPosTime.xyz - inWorldPos);
        float fogFactor = clamp(
            (dist - uScene.fogParams.x) / max(uScene.fogParams.y - uScene.fogParams.x, 0.001),
            0.0,
            1.0
        );
        color = mix(color, uScene.fogColorGamma.rgb, fogFactor * 0.85);
    }

    outFragColor = vec4(toSrgbIfNeeded(color), clamp(inColor.a, 0.0, 1.0));
}
