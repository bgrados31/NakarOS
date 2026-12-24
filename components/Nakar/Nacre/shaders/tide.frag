#version 440
// Tide: the water rises as the song progresses, colored like the cover art, with two waves and a foam line.
layout(location = 0) in vec2 qt_TexCoord0;
layout(location = 0) out vec4 fragColor;
layout(std140, binding = 0) uniform buf {
    mat4 qt_Matrix; float qt_Opacity; float waterLevel; float time; float strength; vec2 zone; vec4 one; vec4 two; vec4 three;
};
float noise(vec2 p) { return fract(52.9829189 * fract(dot(p, vec2(0.06711056, 0.00583715)))); }
float wave(float x, float t) { return sin(x * 5.1 + t * 0.9) * 0.6 + sin(x * 11.3 - t * 1.3 + 1.7) * 0.28 + sin(x * 2.3 + t * 0.37) * 0.5; }
void main() {
    vec2 p = qt_TexCoord0 * zone;
    float x = p.x / 900.0, height = 7.0;
    float top = zone.y * (1.0 - waterLevel);
    float behind = top - 9.0 + height * 1.3 * wave(x + 3.7, time * 0.7), ahead = top + height * wave(x, time);
    // the cover art's light, in the air
    vec2 c = qt_TexCoord0;
    vec3 air = mix(one.rgb, three.rgb, smoothstep(0.0, 1.0, c.x + 0.25 * sin(c.y * 3.0 + time * 0.12)));
    float va = strength * 0.55 * (1.0 - 0.6 * c.y);
    float deep = clamp((p.y - ahead) / max(1.0, zone.y), 0.0, 1.0);
    vec3 water = mix(two.rgb, one.rgb, clamp(deep * 1.4 + 0.18 * sin(x * 3.0 + deep * 6.0 + time * 0.25), 0.0, 1.0));
    float a2 = smoothstep(-0.8, 0.8, p.y - behind), a1 = smoothstep(-0.8, 0.8, p.y - ahead);
    vec3 color = mix(air, two.rgb, a2);
    float alpha = mix(va, strength * 0.6, a2);
    color = mix(color, water, a1); alpha = mix(alpha, strength, a1);
    float foam = (1.0 - smoothstep(0.6, 1.9, abs(p.y - ahead))) * 0.5;
    color = mix(color, vec3(1.0), foam); alpha = max(alpha, foam * 0.8);
    alpha = clamp(alpha + (noise(gl_FragCoord.xy) - 0.5) / 140.0, 0.0, 1.0);
    fragColor = vec4(color * alpha, alpha) * qt_Opacity;
}
