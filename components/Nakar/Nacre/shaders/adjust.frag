#version 440
// Live photo adjustments. Same math, in the same order, as `nakar photo adjust`.
layout(location = 0) in vec2 qt_TexCoord0;
layout(location = 0) out vec4 fragColor;
layout(std140, binding = 0) uniform buf {
    mat4 qt_Matrix; float qt_Opacity;
    float light; float contrast; float high; float shade; float sat; float warm; float tint; float fade; float vig;
    float before;             // how far the original reaches, from left to right (compare)
    vec4 cut;              // the crop, so the vignette lands on it
};
layout(binding = 1) uniform sampler2D photo;
float luma(vec3 c) { return dot(c, vec3(0.2126, 0.7152, 0.0722)); }
void main() {
    vec4 t = texture(photo, qt_TexCoord0);
    vec3 c = t.a > 0.0 ? t.rgb / t.a : t.rgb;
    if (qt_TexCoord0.x >= before) {
        c *= exp2(light);
        c *= vec3(1.0 + 0.22 * warm, 1.0 - 0.12 * tint, 1.0 - 0.22 * warm);
        float l = clamp(luma(c), 0.0, 1.0);
        c *= 1.0 + 0.8 * shade * (1.0 - l) * (1.0 - l);
        c += 0.35 * high * l * l;
        c = (c - 0.5) * (1.0 + 0.6 * contrast) + 0.5;
        c = mix(vec3(luma(c)), c, 1.0 + sat);
        c = c * (1.0 - 0.25 * fade) + 0.16 * fade;
        vec2 uv = (qt_TexCoord0 - cut.xy) / cut.zw;
        c *= 1.0 - 0.75 * vig * smoothstep(0.35, 1.0, length(uv - 0.5) * 1.41421356);
        c = clamp(c, 0.0, 1.0);
    }
    fragColor = vec4(c * t.a, t.a) * qt_Opacity;
}
