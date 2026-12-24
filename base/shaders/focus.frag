#version 440
// The tour: everything dimmed except a lit hole. The hole moves and resizes; this file only draws it.
layout(location = 0) in vec2 qt_TexCoord0;
layout(location = 0) out vec4 fragColor;
layout(std140, binding = 0) uniform buf {
    mat4 qt_Matrix;
    float qt_Opacity;
    float dark;      // how dark it gets, from 0 to 1
    float lighting;         // how open the hole is
    float curve;       // its corner radius
    float late;        // the attention ring, from 0 to 1 as it expands
    vec2 measure;       // the screen, in points
    vec4 hole;        // x, y, width, and height
    vec4 shade;         // ring color
};
void main() {
    vec2 p = qt_TexCoord0 * measure, m = hole.zw * .5;
    vec2 q = abs(p - hole.xy - m) - m + min(curve, min(m.x, m.y));
    float d = min(max(q.x, q.y), 0.0) + length(max(q, 0.0)) - min(curve, min(m.x, m.y));
    float outside = mix(1.0, smoothstep(-.75, .75, d), lighting);
    // near the light the shadow is softer, and the screen corners are deeper
    float near = exp(-max(d, 0.0) / 150.0) * lighting, far = length((p - measure * .5) / measure);
    float a = dark * outside * (1.0 - .22 * near) * (.92 + .2 * far);
    vec3 c = vec3(.008, .020, .030) * a;
    float ring = (1.0 - smoothstep(.6, 1.6, abs(d - 1.5))) * lighting * .95;
    ring = max(ring, (1.0 - smoothstep(0.0, 2.4, abs(d - 3.0 - late * 26.0))) * lighting * (1.0 - late) * step(.001, late) * .8);
    float halo = exp(-max(d, 0.0) / 16.0) * outside * lighting * .28;
    float t = clamp(ring + halo * (1.0 - ring), 0.0, 1.0);
    fragColor = vec4(mix(c, shade.rgb, t), a + t * (1.0 - a)) * qt_Opacity;
}
