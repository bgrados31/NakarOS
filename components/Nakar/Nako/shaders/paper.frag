#version 440
// Paper for letters in a bottle: handmade, with fiber, curl marks from being rolled up, and a footer illustration per kind.
layout(location = 0) in vec2 qt_TexCoord0;
layout(location = 0) out vec4 fragColor;
layout(std140, binding = 0) uniform buf {
    mat4 qt_Matrix;
    float qt_Opacity;
    float paper;       // 0 arena, 1 mar, 2 noche, 3 coral
    float density;    // screen pixels per pixel
    vec2 side;         // size in pixels, including shadow margin
};
const float M = 10.0;
float chance(vec2 p) { return fract(sin(dot(p, vec2(127.1, 311.7))) * 43758.5453); }
float noise(vec2 p) { vec2 i = floor(p), f = fract(p); f = f * f * (3.0 - 2.0 * f); return mix(mix(chance(i), chance(i + vec2(1, 0)), f.x), mix(chance(i + vec2(0, 1)), chance(i + vec2(1)), f.x), f.y); }
float stick(vec2 p, vec2 a, vec2 b, float r) { vec2 q = p - a, s = b - a; return length(q - s * clamp(dot(q, s) / max(dot(s, s), .001), 0.0, 1.0)) - r; }
float lid(float d) { return clamp(.5 - d * density, 0.0, 1.0); }
float sheet(vec2 p) { vec2 q = abs(p - side * .5) - side * .5 + M + 7.0; return min(max(q.x, q.y), 0.0) + length(max(q, 0.0)) - 7.0 + (noise(p * .06) - .5) * 3.4 + (noise(p * .22) - .5) * 1.5 + (noise(p * .8) - .5) * .7; }
void main() {
    vec2 p = qt_TexCoord0 * side; float d = sheet(p), a = lid(d);
    vec3 c = paper < .5 ? vec3(.988, .945, .860) : paper < 1.5 ? vec3(.865, .950, .945) : paper < 2.5 ? vec3(.135, .155, .300) : vec3(.995, .905, .870);
    vec3 t = paper < .5 ? vec3(.80, .62, .40) : paper < 1.5 ? vec3(.10, .52, .58) : paper < 2.5 ? vec3(.98, .90, .66) : vec3(.93, .42, .36); float nightfall = paper > 1.5 && paper < 2.5 ? 1.0 : 0.0;
    // fiber and flecks
    float g = noise(p * vec2(.9, 1.7)) * .5 + noise(p * 2.3) * .3 + noise(p * vec2(.12, .5)) * .4; c *= 1.0 + (g - .6) * .055; c = mix(c, t, smoothstep(.985, 1.0, chance(floor(p * .8))) * .16);
    // creases from being rolled up: very soft shadows
    float o = sin(p.x / side.x * 9.4 + 1.0) * .5 + sin(p.x / side.x * 23.0) * .22; c *= 1.0 + o * .022; c = mix(c, c * mix(vec3(.86, .74, .60), vec3(.7), nightfall), smoothstep(-26.0, 0.0, d + (noise(p * .05) - .5) * 14.0) * .34);
    // footer illustration
    vec2 q = p - vec2(0, side.y - M); float k = 0.0;
    if (paper < .5) {            // crab tracks and a shell
        for (int i = 0; i < 2; i++) { vec2 h = q - vec2(0, -24.0 + float(i) * 11.0 + sin(p.x * .022) * 7.0); h.x = mod(h.x + float(i) * 11.0, 22.0) - 11.0; k = max(k, lid(length(h * vec2(1, 1.5)) - 2.3 - noise(p * .2)) * .5 * smoothstep(side.x - 90.0, side.x - 130.0, p.x)); }
        vec2 s = q - vec2(side.x - 56.0, -18.0); float r = length(s), an = atan(s.x, -s.y); float f = max(r - 24.0 - 1.4 * cos(an * 11.0), (abs(an) - 1.15) * 14.0); k = max(k, max(lid(abs(f) - .8), lid(max(f, abs(sin(an * 5.5)) * r * .18 - .5))) * .75);
    } else if (paper < 1.5) {    // tres olas
        for (int i = 0; i < 3; i++) { float f = float(i), y = -36.0 + f * 10.0 + sin(p.x * .045 + f * 1.9) * (6.0 - f) + sin(p.x * .021 + f) * 3.0; c = mix(c, t, lid(y - q.y) * .11); k = max(k, lid(abs(q.y - y) - .8) * (.75 - .2 * f)); }
    } else if (paper < 2.5) {    // moon and stars
        vec2 l = p - vec2(side.x - 54.0, 50.0); k = lid(max(length(l) - 17.0, 15.5 - length(l - vec2(7.5, -4.5)))) * .95; c += vec3(.30, .30, .22) * exp(-length(l) * .035) * .45;
        vec2 i = floor(p / 30.0), e = fract(p / 30.0) * 30.0 - 15.0 - (vec2(chance(i), chance(i + 9.3)) - .5) * 18.0; float s = chance(i + 4.7); if (s > .74) { float r = (s - .74) * 9.0 + .7; k = max(k, lid(min(length(e) - r * .55, (pow(abs(e.x), .55) + pow(abs(e.y), .55)) * 1.4 - r * 1.9)) * .5); }
        float y = -17.0 + sin(p.x * .04) * 5.0; c = mix(c, vec3(.10, .32, .44), lid(y - q.y) * .55); k = max(k, lid(abs(q.y - y) - .7) * .35);
    } else {                     // coral branches in both corners
        for (int i = 0; i < 2; i++) { vec2 r = i == 0 ? q - vec2(M + 26.0, 0) : vec2(side.x - M - 34.0 - q.x, q.y); float z = i == 0 ? 1.0 : 1.35; r /= z; float f = stick(r, vec2(0, 2), vec2(1, -20), 2.6); f = min(f, stick(r, vec2(1, -18), vec2(-10, -34), 2.1)); f = min(f, stick(r, vec2(1, -18), vec2(9, -38), 2.2)); f = min(f, stick(r, vec2(5, -28), vec2(17, -33), 1.8)); f = min(f, stick(r, vec2(-6, -27), vec2(-17, -27), 1.7)); f = min(f, stick(r, vec2(8, -34), vec2(4, -46), 1.7)); k = max(k, lid((f + (noise(r * .4) - .5) * 1.4) * z) * (.62 - .16 * float(i))); }
        vec2 b = q - vec2(76.0, -30.0); k = max(k, max(lid(abs(length(b) - 4.0) - .7), lid(abs(length(b - vec2(9, -13)) - 2.6) - .6)) * .5);
    }
    c = mix(c, t, k * .72);
    c += vec3(1.0, .98, .92) * smoothstep(1.6, .2, abs(d + 1.6)) * .10 * (1.0 - nightfall * .5);     // the edge catches the light
    float s = (1.0 - smoothstep(-3.0, 9.0, sheet(p - vec2(0, 3.0)))) * .26 * (1.0 - a);
    fragColor = vec4(c * a + vec3(.16, .10, .12) * s, a + s) * qt_Opacity;
}
