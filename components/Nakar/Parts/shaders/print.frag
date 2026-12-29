#version 440
// A fingerprint inside a drop of nacre glass: fine ridges in relief, that light up from the core outwards. Used by Fingerprint.qml and by the lock screen.
// The same drawing as in rune/finger/finger.wgsl.
layout(location = 0) in vec2 qt_TexCoord0;
layout(location = 0) out vec4 fragColor;
layout(std140, binding = 0) uniform buf {
    mat4 qt_Matrix;
    float qt_Opacity;
    float side;     // its size, in pixels of the screen
    float dark;
    float much;     // how much of it is known
    float rest;     // how much the ridges that are not yet known are seen
    float gone;     // from 0 to 1, the wave of a touch
    float wrong;
    float lit;      // the pointer is over it
    float sweep;    // from 0 to 1, a light that goes down it once
    vec2 light;     // where the pointer is, from 0 to 1
    vec4 ink;
    vec4 own;
    vec4 bad;
};
const float TAU = 6.2831853;

float turnAt(vec2 p, vec2 m) { return atan(p.y - m.y, p.x - m.x) / TAU; }
/// Which ridge, counted from the core. Around each of the points a ridge begins or ends, as in a real finger.
float ridge(vec2 p, float many) {
    vec2 q = p + vec2(0.02, 0.12);
    q += 0.035 * vec2(sin(q.y * 5.0 + 0.8) + 0.5 * sin(q.y * 11.0 + q.x * 4.0), sin(q.x * 4.5 + q.y * 2.0));
    float low = smoothstep(-0.1, 0.9, q.y);
    float r = length(vec2(q.x * mix(1.22, 0.92, low), q.y * mix(1.0, 0.70, low)));
    float f = r * many + turnAt(q, vec2(0.0));
    f += turnAt(p, vec2(0.34, -0.42)) - turnAt(p, vec2(-0.40, -0.30));
    f += turnAt(p, vec2(-0.30, 0.34)) - turnAt(p, vec2(0.42, 0.22));
    f += turnAt(p, vec2(0.12, 0.62)) - turnAt(p, vec2(-0.10, -0.66));
    return f;
}
/// Peach, lilac and lagoon, as the background of the windows; `deep`, to be read on something light.
vec3 nacre(float k, float deep) {
    float k3 = fract(k) * 3.0, s = smoothstep(0.0, 1.0, fract(k3));
    vec3 a = mix(vec3(1.0, 0.78, 0.66), vec3(0.88, 0.33, 0.20), deep), b = mix(vec3(0.80, 0.74, 1.0), vec3(0.42, 0.32, 0.80), deep), c = mix(vec3(0.58, 0.92, 0.89), vec3(0.03, 0.47, 0.48), deep);
    return k3 < 1.0 ? mix(a, b, s) : k3 < 2.0 ? mix(b, c, s) : mix(c, a, s);
}
vec4 lay(vec3 top, float a, vec4 under) { return vec4(top * a, a) + under * (1.0 - a); }

void main() {
    vec3 hue = mix(own.rgb, bad.rgb, wrong);
    vec2 p = (qt_TexCoord0 * 2.0 - 1.0) * 1.24;
    float px = 2.48 / side, r = length(p);
    vec2 to = light * 2.48 - 1.24, away = p - to;
    float near = exp(-dot(away, away) * 3.0) * lit;
    float wave = exp(-pow(abs(r - gone * 1.25) * 6.0, 2.0)) * (1.0 - gone) * step(0.001, gone);
    float beam = exp(-pow((p.y - (sweep * 2.8 - 1.4)) * 4.5, 2.0)) * step(0.001, sweep) * step(sweep, 0.999);

    // Its own light around it, and its shadow
    float out1 = max(r - 1.0, 0.0);
    vec4 o = lay(vec3(0.02, 0.06, 0.10), exp(-max(length(p - vec2(0.0, 0.07)) - 0.97, 0.0) * 13.0) * mix(0.13, 0.0, dark), vec4(0.0));
    o = lay(mix(nacre(turnAt(p, vec2(0.0)) + 0.1, 0.25), hue, max(much, wrong)), exp(-out1 * mix(11.0, 9.0, dark)) * (0.20 + 0.28 * much + 0.25 * wave) * (1.0 - smoothstep(1.12, 1.24, r)), o);

    // The drop: thicker in the middle, so that it bends what is under it
    float inside = 1.0 - smoothstep(1.0 - px, 1.0 + px, r);
    float z = sqrt(max(1.0 - r * r, 0.0));
    vec3 n = normalize(vec3(p * 0.9, z + 0.25));
    vec3 sun = normalize(vec3(mix(vec2(-0.45, -0.75), to - p * 0.2, lit * 0.6), 0.75));
    float rim = pow(1.0 - z, 2.2);
    vec3 glass = mix(vec3(0.985, 0.99, 1.0), vec3(0.085, 0.09, 0.105), dark);
    vec3 c = mix(glass, nacre(p.x * 0.22 + p.y * 0.34 + near * 0.25 + 0.05, 0.0), mix(0.34, 0.10, dark) + rim * mix(0.55, 0.42, dark));
    c = mix(c, hue, much * mix(0.10, 0.16, dark) * (1.0 - rim) + beam * 0.12);
    c *= 1.0 - max(dot(n.xy, vec2(0.4, 0.8)), 0.0) * mix(0.10, 0.25, dark);

    // The ridges, in relief
    float many = side < 110.0 ? 8.5 : 11.0;
    vec2 at = p - normalize(p + 1e-4) * wave * 0.045 - away * near * 0.06;
    vec2 q = at / vec2(0.70, 0.84);
    float f = ridge(q, many), e = 0.012;
    vec2 slope = vec2(sin(TAU * ridge(q + vec2(e, 0.0), many)) - sin(TAU * f), sin(TAU * ridge(q + vec2(0.0, e), many)) - sin(TAU * f));
    float aa = clamp(many * px * 2.6, 0.10, 0.9);
    float line = smoothstep(-aa, aa, sin(TAU * f) + 0.10);
    float far = length(q);
    float mask = 1.0 - smoothstep(0.90, 1.02, far + 0.03 * sin(f * 9.0));
    float reach = much <= 0.0 ? 0.0 : 1.0 - smoothstep(much * 1.25 - 0.16, much * 1.25, far + 0.02);
    float front = reach * (1.0 - reach) * 4.0 * (1.0 - step(0.999, much));
    vec3 pearl = mix(ink.rgb, nacre(p.y * 0.42 - p.x * 0.25 + 0.02 * f + near * 0.3, 1.0 - dark), mix(0.62, 0.70, dark));
    vec3 body = mix(pearl, hue, clamp(reach + wrong, 0.0, 1.0));
    float shine = clamp(dot(slope, sun.xy) * 0.9, -1.0, 1.0);
    body += vec3(1.0) * (max(shine, 0.0) * mix(0.26, 0.34, dark) + near * 0.16 + (beam + front) * mix(0.35, 0.5, dark)) - max(-shine, 0.0) * 0.14;
    float seen = line * mask * clamp(rest + reach + wave + beam + near * 0.35, 0.0, 1.0);
    // A groove under each ridge
    float under = smoothstep(-aa, aa, sin(TAU * (f - 0.10)) + 0.10) * mask * (1.0 - line);
    c *= 1.0 - under * mix(0.07, 0.35, dark) * rest;
    c = mix(c, clamp(body, 0.0, 1.0), seen);

    // What shines on the glass
    float top = 1.0 - smoothstep(0.0, 0.62, length((p - vec2(-0.16, -0.66)) / vec2(1.15, 0.50)));
    c += top * mix(0.30, 0.10, dark) + pow(max(dot(n, sun), 0.0), 60.0) * mix(0.35, 0.30, dark) + near * 0.05;
    c = mix(c, vec3(1.0), smoothstep(0.93, 0.985, r) * max(dot(p, vec2(-0.45, -0.89)), 0.0) * mix(0.75, 0.38, dark));
    o = lay(clamp(c, 0.0, 1.0), inside * mix(0.94, 0.90, dark), o);

    // How much, around it
    float turn = fract(atan(p.x, -p.y) / TAU + 1.0), band = 1.0 - smoothstep(0.020, 0.020 + px * 1.5, abs(r - 1.0));
    o = lay(ink.rgb, band * mix(0.07, 0.14, dark), o);
    o = lay(hue, band * (much >= 0.999 ? 1.0 : 1.0 - smoothstep(much - 0.004, much + 0.004, turn)) * step(0.001, much), o);
    fragColor = o * qt_Opacity;
}
