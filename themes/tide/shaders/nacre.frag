#version 440
#extension GL_GOOGLE_include_directive : require
// Frame of the capture picker: what stays out sinks into the sea; what is chosen stays untouched to the last pixel.
layout(location = 0) in vec2 qt_TexCoord0;
layout(location = 0) out vec4 fragColor;
layout(std140, binding = 0) uniform buf {
    mat4 qt_Matrix;
    float qt_Opacity;
    float marked;      // 1: there is something chosen
    float pearls;      // 1: its corners can be dragged
    float live;        // 1: it will be a video
    float veil;
    vec2 zone;
    vec4 cut;          // x, y, width, height
};
#include "nacre.glsl"

float box(vec2 p, vec2 half_, float r) {
    vec2 q = abs(p) - half_ + r;
    return min(max(q.x, q.y), 0.0) + length(max(q, 0.0)) - r;
}
vec4 over(vec4 top, vec4 under) { return top + under * (1.0 - top.a); }

void main() {
    vec2 p = qt_TexCoord0 * zone;
    vec3 sea = vec3(.008, .075, .10);
    vec4 c = vec4(sea, 1.0) * veil;
    if (marked > .5) {
        vec2 size = cut.zw * .5, q = p - cut.xy - size;
        vec2 inside = step(abs(q), size);
        float chosen = inside.x * inside.y;
        const float gap = 5.0;                              // the line goes around, not over
        float r = 14.0;
        float d = box(q, size + gap, r);
        c *= 1.0 - .30 * exp(-max(d, 0.0) / 22.0);          // clearer water next to it
        c *= 1.0 - chosen;
        float turn = dot(q, vec2(.0015, .0010)) + .15;
        vec3 tint = nacre(turn, live);
        // light spilled outside, a thin shadow so it shows over white, and the line
        float glow = .20 * exp(-max(d, 0.0) / 6.0) * step(0.0, d);
        c = over(vec4(tint, 1.0) * glow, c);
        float edge = (1.0 - smoothstep(1.6, 3.4, abs(d))) * .38 * (1.0 - chosen);
        c = over(vec4(sea, 1.0) * edge, c);
        float line = 1.0 - smoothstep(.9, 1.9, abs(d));
        vec2 n = normalize(q / max(size, 1.0) + 1e-4);
        c = over(vec4(min(tint * (.93 + .16 * dot(n, vec2(-.55, -.83))), 1.0), 1.0) * line, c);
        if (pearls > .5) {
            // on the curve of each corner
            vec2 corner = size + gap - r * .2929;
            vec2 k = q - corner * vec2(q.x < 0.0 ? -1.0 : 1.0, q.y < 0.0 ? -1.0 : 1.0);
            float shade = .42 * exp(-max(length(k - vec2(0.0, 1.5)) - 6.0, 0.0) / 2.6);
            c = over(vec4(sea, 1.0) * shade, c);
            vec4 ball = pearl(k, 7.0, live);
            c = over(vec4(ball.rgb, 1.0) * ball.a, c);
        }
    }
    fragColor = c * qt_Opacity;
}
