#version 440
// The wave crossing the desktop: three layers of water, edge foam, and flying droplets. Measured in pixels from bottom-left.
// `level` uses the same math as `level` in Wave.qml, so Nako rides right on top.
layout(location = 0) in vec2 qt_TexCoord0;
layout(location = 0) out vec4 fragColor;
layout(std140, binding = 0) uniform buf {
    mat4 qt_Matrix;
    float qt_Opacity;
    float waveHeight;        // height of the wave
    float toward;       // 1 to the right, -1 to the left
    float forehead;      // where it is now
    float time;
    float remains;       // 1, dropping to 0 as it recedes
    vec2 measures;         // width and height of the visible area
};
const vec3 abyss = vec3(.055, .420, .520), media = vec3(.150, .640, .700), pale = vec3(.560, .905, .880), foam = vec3(.975, .995, 1.0);
vec4 o = vec4(0);
void paints(vec3 c, float a) { float t = a + o.a * (1.0 - a); o.rgb = t > .0001 ? mix(o.rgb, c, a / t) : c; o.a = t; }
float chance(float n) { return fract(sin(n * 12.9898) * 43758.547); }
float chance(vec2 p) { return fract(sin(dot(p, vec2(12.9898, 78.233))) * 43758.547); }
float noise(vec2 p) { vec2 i = floor(p), f = fract(p); f = f * f * (3.0 - 2.0 * f); return mix(mix(chance(i), chance(i + vec2(1, 0)), f.x), mix(chance(i + vec2(0, 1)), chance(i + vec2(1, 1)), f.x), f.y); }
float level(float x, float A, float fr) {
    float u = (fr - x) * toward / A; if (u <= 0.0) return 0.0;
    float k = (u - .7) / .95, h = smoothstep(0.0, .6, u) * (.36 * exp(-max(u - .7, 0.0) / 4.5) + .64 * exp(-k * k)) * remains;
    return A * (h + .018 * sin(x / A * 5.1 - time * 2.6) * min(1.0, h * 3.0));
}
// The crest leans farther forward the taller it gets
float dump(float y, float A) { return toward * .40 * A * pow(clamp(y / A, 0.0, 1.3), 2.2); }
float une(float a, float b, float k) { float h = max(k - abs(a - b), 0.0) / k; return min(a, b) - h * h * k * .25; }
void plate(vec2 p, float A, float fr, vec3 down, vec3 up, float ve, float seed, float white) {
    float x = p.x - dump(p.y, A), h = level(x, A, fr), u = (fr - x) * toward / A;
    if (u < -1.2) return;
    float pend = (level(x + 2.0, A, fr) - level(x - 2.0, A, fr)) * .25, d = (p.y - h) / sqrt(1.0 + pend * pend), a = clamp(.5 - d, 0.0, 1.0);
    float crest = exp(-(u - .55) * (u - .55) / .55), deep = clamp((h - p.y) / A, 0.0, 1.0);
    if (a > 0.0 && h > .6) {
        vec3 c = mix(up, down, smoothstep(0.0, .66, deep + .06 * sin(x / A * 3.0 + time)));
        c = mix(c, pale, crest * smoothstep(.50, 0.0, deep) * .60);                                  // light passes through the top
        // streaks rising up the face and combing toward the crest
        float v = noise(vec2(u * 3.4 + seed + deep * 1.5, deep * 7.0 + time * 1.5)), thread = smoothstep(.075, .0, abs(v - .5));
        c = mix(c, foam, thread * (.06 + .50 * crest) * smoothstep(.85, .15, deep) * white);
        c = mix(c, foam, smoothstep(-4.5, -.5, d) * .55 * white);                                    // the rim, lit up
        paints(c, a * ve * smoothstep(.6, 6.0, h));
    }
    // Breaking foam: blobs clinging to the wave face, from crest to foot, boiling and merging into one another
    float e = 1e4;
    if (abs(u) < 2.2) for (int i = 0; i < 13; i++) {
        float k = float(i) / 12.0, n = float(i) + seed, uc = mix(.80, -.06, k) + .05 * sin(n * 2.4 + time * 2.1), hc = level(fr - toward * uc * A, A, fr);
        float r = A * remains * (.080 + .085 * chance(n) + .025 * k) * (1.0 + .16 * sin(time * (5.0 + 3.0 * chance(n + 3.0)) + n * 1.9));
        hc = max(hc, r * .5); vec2 g = vec2(fr - toward * uc * A + dump(hc, A) + toward * r * .25, hc - r * .30);
        e = une(e, length(p - g) - r, A * .10);
    }
    // and the foam trailing behind, small and scattered
    float stride = A * .15, base = floor(x / stride);
    if (h > A * .06) for (int j = -1; j <= 1; j++) { float id = base + float(j), r1 = chance(id + seed); float cx = (id + .5 + (chance(id * 1.7 + seed) - .5) * .6) * stride, uc = (fr - cx) * toward / A; if (uc < .8 || r1 < .52) continue;
        float hc = level(cx, A, fr), r = stride * (.10 + .42 * (r1 - .5)) * exp(-(uc - .8) / 1.6); e = min(e, length(p - vec2(cx + dump(hc, A), hc)) - r); }
    float f = clamp(.5 - e, 0.0, 1.0) * white;
    paints(mix(foam, mix(pale, media, .25), smoothstep(A * .02, A * .20, -e + (h - p.y) * .16 * step(p.y, h)) * .62), f);
}
void main() {
    vec2 p = vec2(qt_TexCoord0.x * measures.x, (1.0 - qt_TexCoord0.y) * measures.y);
    float A = waveHeight;
    if (p.y > A * 1.75 || (forehead - p.x) * toward < -A * 1.9) { fragColor = vec4(0); return; }
    plate(p, A * .84, forehead - toward * A * .95, abyss * .80, mix(abyss, media, .7), .66, 3.0, .45);
    plate(p, A, forehead, abyss, media, .80, 41.0, 1.0);
    plate(p, A * .42, forehead + toward * A * .20, media, pale, .56, 87.0, 1.0);
    if (abs(p.x - forehead) < A * 2.0) for (int i = 0; i < 18; i++) {      // droplets: fly off the crest and arc through the air
        float n = float(i), v = time / (.62 + .4 * chance(n + 5.0)) + chance(n), k = fract(v), s = floor(v), a = chance(n + s * 7.0), b = chance(n * 3.1 + s);
        vec2 g = vec2(forehead + toward * A * (-.35 + k * (.35 + .75 * a)), A * remains * (.72 + (.9 + .9 * b) * k - 2.3 * k * k));
        float r = A * (.010 + .020 * a * a) * (1.0 - .4 * k);
        paints(mix(foam, pale, b * .6), clamp(.5 - (length(p - g) - r), 0.0, 1.0) * remains * smoothstep(0.0, .08, k) * smoothstep(1.0, .85, k) * step(0.0, g.y));
    }
    fragColor = vec4(o.rgb * o.a, o.a) * qt_Opacity;
}
