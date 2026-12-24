#version 440
// A glass island: what is underneath, blurred and bent at the edge, with the theme tint and light from top-left.
layout(location = 0) in vec2 qt_TexCoord0;
layout(location = 0) out vec4 fragColor;
layout(std140, binding = 0) uniform buf {
    mat4 qt_Matrix; float qt_Opacity; float radio; vec2 zone; vec4 dye; vec4 blade; float has; float night;
};
layout(binding = 1) uniform sampler2D beneath;
float box(vec2 p, vec2 m, float r) { vec2 q = abs(p) - m + r; return min(max(q.x, q.y), 0.0) + length(max(q, 0.0)) - r; }
void main() {
    vec2 m = zone * 0.5, p = qt_TexCoord0 * zone - m;
    float r = min(radio, min(m.x, m.y)), d = box(p, m, r);
    float inside = clamp(0.5 - d, 0.0, 1.0);
    vec2 e = vec2(1.0, 0.0);
    vec2 n = normalize(vec2(box(p + e.xy, m, r) - box(p - e.xy, m, r), box(p + e.yx, m, r) - box(p - e.yx, m, r)) + 1e-5);
    vec3 color = dye.rgb;
    if (has > 0.5) {
        float edge = exp(d / 5.0);
        vec2 uv = qt_TexCoord0 - n * edge * 14.0 / zone;
        vec2 t = 7.0 / zone;
        vec3 s = texture(beneath, uv).rgb * 4.0;
        for (int i = 0; i < 8; i++) { float g = 0.7853982 * float(i); s += texture(beneath, uv + vec2(cos(g), sin(g)) * t).rgb * 2.0; s += texture(beneath, uv + vec2(cos(g + 0.39), sin(g + 0.39)) * t * 2.1).rgb; }
        color = mix(s / 28.0, dye.rgb, dye.a);
    }
    float glow = dot(n, normalize(vec2(-0.5, -0.85)));
    float line = smoothstep(-1.8, -0.6, d) * inside;
    color = mix(color, vec3(1.0), line * (night > 0.5 ? 0.10 + 0.28 * max(glow, 0.0) : 0.35 + 0.6 * max(glow, 0.0)));
    color = mix(color, blade.rgb, line * blade.a * max(-glow, 0.0));
    fragColor = vec4(color, 1.0) * inside * qt_Opacity;
}
