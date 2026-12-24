#version 440
// Window background: the surface color with very soft nacre reflections, livelier at the top.
layout(location = 0) in vec2 qt_TexCoord0;
layout(location = 0) out vec4 fragColor;
layout(std140, binding = 0) uniform buf {
    mat4 qt_Matrix; float qt_Opacity; float strength; vec2 zone; vec4 base; vec4 one; vec4 two; vec4 three;
};
float noise(vec2 p) { return fract(52.9829189 * fract(dot(p, vec2(0.06711056, 0.00583715)))); }
void main() {
    vec2 p = qt_TexCoord0 * zone / 900.0;
    // long folds bending into each other, like a shell
    float a = p.x * 1.1 + p.y * 1.7 + 0.35 * sin(p.x * 2.1 - p.y * 1.3 + 0.8);
    float b = p.x * 0.8 - p.y * 1.2 + 0.45 * sin(a * 1.6 + 1.1);
    float c = sin(a * 1.7 + 0.6 * sin(b * 2.2)), d = sin(b * 2.3 + 1.7 + 0.5 * c);
    vec3 color = base.rgb;
    float height = mix(1.0, 0.45, smoothstep(0.0, 1.0, qt_TexCoord0.y));
    color = mix(color, one.rgb, strength * height * smoothstep(0.15, 1.0, c));
    color = mix(color, two.rgb, strength * height * smoothstep(0.05, 1.0, -c));
    color = mix(color, three.rgb, strength * 0.8 * height * smoothstep(0.2, 1.0, d));
    color += (noise(gl_FragCoord.xy) - 0.5) / 160.0;
    fragColor = vec4(color, 1.0) * qt_Opacity;
}
