#version 450
// Vertex shader principal 3D de Bosque Tactico 5vs5 (Vulkan 1.1).
// Recibe geometria .glb con color lineal embebido por vertice y aplica la matriz
// de modelo por push constants (96 bytes, dentro del minimo garantizado de 128 bytes).

layout(location = 0) in vec3 inPos;
layout(location = 1) in vec3 inNormal;
layout(location = 2) in vec4 inColor;
layout(location = 3) in float inEmissive;

layout(set = 0, binding = 0) uniform SceneUbo {
    mat4 viewProj;
    vec4 sunDirIntensity;   // xyz = direccion hacia el sol (normalizada), w = intensidad
    vec4 cameraPosTime;     // xyz = posicion de camara, w = tiempo en segundos
    vec4 fogColorGamma;     // rgb = color de niebla/cielo lineal, w = 1.0 si swapchain UNORM
    vec4 fogParams;         // x = inicio niebla, y = fin niebla, z = flags, w = reservado
} uScene;

layout(push_constant) uniform DrawPush {
    mat4 model;
    vec4 tint;              // rgb = multiplicador de color, a = mezcla de tinte
    vec4 params;            // x = boost emisivo, y = flash de dano, z = override alpha (0=usar vertice), w = flag viewmodel (1=sin niebla)
} uPush;

layout(location = 0) out vec3 outWorldPos;
layout(location = 1) out vec3 outWorldNormal;
layout(location = 2) out vec4 outColor;
layout(location = 3) out float outEmissive;
layout(location = 4) out float outIsViewmodel;

void main() {
    vec4 worldPos = uPush.model * vec4(inPos, 1.0);
    gl_Position = uScene.viewProj * worldPos;

    mat3 normalMat = mat3(uPush.model);
    // Evita division por cero en escalas cero del fogonazo.
    vec3 n = normalMat * inNormal;
    float nLen = length(n);
    outWorldNormal = (nLen > 0.0001) ? (n / nLen) : vec3(0.0, 1.0, 0.0);

    outWorldPos = worldPos.xyz;
    vec3 tinted = mix(inColor.rgb, inColor.rgb * uPush.tint.rgb, uPush.tint.a);
    float finalAlpha = (uPush.params.z > 0.001) ? uPush.params.z : inColor.a;
    outColor = vec4(tinted, finalAlpha);
    outEmissive = inEmissive + uPush.params.x;
    outIsViewmodel = uPush.params.w;
}
