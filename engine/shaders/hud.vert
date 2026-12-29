#version 450
// Vertex shader 2D para el HUD tactil de combate dibujado directamente en Vulkan 1.1.
// Usa coordenadas normalizadas NDC (-1..1) para latencia tactil minima sin cruzar JNI.

layout(location = 0) in vec2 inPos;
layout(location = 1) in vec4 inColor;

layout(location = 0) out vec4 outColor;

void main() {
    gl_Position = vec4(inPos, 0.0, 1.0);
    outColor = inColor;
}
