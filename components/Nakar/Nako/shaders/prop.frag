#version 440
// Nako's props that it does not wear: surfboard, umbrella, fishing rod, and what it catches or buries. In two layers, like sand:
// behind it, board and umbrella; in front, everything else. Same units as crab.frag: ground is at y = 50.
layout(location = 0) in vec2 qt_TexCoord0;
layout(location = 0) out vec4 fragColor;
layout(std140, binding = 0) uniform buf {
    mat4 qt_Matrix;
    float qt_Opacity;
    float stride;        // units per screen pixel
    float grid;        // 0: smooth. Otherwise, units per pixel block
    float plane;        // 0 behind Nako, 1 in front
    vec4 zone;         // x, y, width, and height of the visible area
    vec4 shade;         // Nako's color
    vec4 parasol;    // how open it is, which side, unused, unused
    vec4 table;        // x, y, tilt, visibility
    vec4 rod;         // x, y of hand, angle, visibility
    vec4 load;        // x, y, angle, and kind: 0 nothing (bobber), 1 envelope, 2 sheet, 5 boot, 6 bottle; over 100, Treasure.qml draws it on top
    vec4 extra;        // payload size, whether hanging from the line, whether clipped at the ground, how much the rod bends
};
const float PI = 3.14159265;
const vec3 cream = vec3(.995, .965, .905), wood = vec3(.62, .43, .29), shadow = vec3(.20, .12, .12);
float AA;
mat2 J;            // from pixels to units, to know which way each piece points up
vec4 o = vec4(0);
float ve = 1.0;    // visibility of the piece currently being drawn
mat2 turns(float a) { float s = sin(a), c = cos(a); return mat2(c, -s, s, c); }
float stick(vec2 p, vec2 a, vec2 b, float r) { vec2 q = p - a, s = b - a; return length(q - s * clamp(dot(q, s) / max(dot(s, s), .001), 0.0, 1.0)) - r; }
float cone(vec2 p, vec3 a, vec3 b) { vec2 q = p - a.xy, s = b.xy - a.xy; float k = clamp(dot(q, s) / max(dot(s, s), .001), 0.0, 1.0); return length(q - s * k) - mix(a.z, b.z, k); }
float box(vec2 p, vec2 m, float r) { vec2 q = abs(p) - m + r; return min(max(q.x, q.y), 0.0) + length(max(q, 0.0)) - r; }
float oval(vec2 p, vec2 r) { float a = length(p / r), b = length(p / (r * r)); return a * (a - 1.0) / max(b, .0001); }
float une(float a, float b, float k) { float h = max(k - abs(a - b), 0.0) / k; return min(a, b) - h * h * k * .25; }
float chance(vec2 p) { return fract(sin(dot(p, vec2(127.1, 311.7))) * 43758.5453); }
float noise(vec2 p) { vec2 i = floor(p), f = fract(p); f = f * f * (3.0 - 2.0 * f); return mix(mix(chance(i), chance(i + vec2(1, 0)), f.x), mix(chance(i + vec2(0, 1)), chance(i + vec2(1)), f.x), f.y); }
float lid(float d) { return clamp(.5 - d / AA, 0.0, 1.0); }
void paints(vec3 c, float a) { a *= ve; if (grid > 0.0) c = floor(c * 9.0 + .5) / 9.0; float t = a + o.a * (1.0 - a); o.rgb = t > .0001 ? mix(o.rgb, c, a / t) : c; o.a = t; }
// Same lighting as crab.frag: `d` silhouette, `r` thickness, `h` relief, `lustre` glossiness
void piece(vec3 c, float d, float r, float h, float lustre) {
    float t = clamp(-d / r, 0.0, 1.0), a = lid(d), height = r * sqrt(max(.0001, t * (2.0 - t))) * .92 + h;
    vec2 g = grid > 0.0 ? vec2(0) : vec2(dFdx(height), dFdy(height)) * J; g *= min(1.0, 2.2 / max(length(g), .001));
    vec3 n = normalize(vec3(-g, 1.0)), l = normalize(vec3(-.48, -.76, .68)); float f = dot(n, l); if (grid > 0.0) f = mix(.25, .85, t);
    if (grid <= 0.0) { paints(shadow, smoothstep(2.6, -.5, d) * (1.0 - a) * .16); o.rgb *= 1.0 - .25 * smoothstep(4.0, -.5, d) * (1.0 - a) * ve; }
    vec3 s = c * mix(vec3(.50, .36, .52), vec3(.74, .62, .74), smoothstep(-.7, .3, f)), k = mix(s, c, smoothstep(-.05, .58, f)); k = mix(k, mix(c, vec3(1.0, .96, .86), .32), smoothstep(.55, 1.0, f));
    k += vec3(1.0, .82, .64) * .11 * max(0.0, dot(n, normalize(vec3(.35, .9, .1)))); float v = max(0.0, reflect(-l, n).z); if (grid <= 0.0) k += vec3(1.0, .98, .94) * (pow(v, 20.0) * .5 + pow(v, 80.0) * .7) * lustre;
    paints(k, a);
}
void glow(vec2 p, vec2 r, float a) { o.rgb = mix(o.rgb, vec3(1), smoothstep(1.0, .5, length(p / r)) * a * ve * (grid > 0.0 ? .6 : 1.0)); }
void surf(vec2 p) {
    if (table.w < .01) return;
    vec2 q = turns(-table.z) * (p - table.xy) / table.w; q.y += q.x * q.x * .0013;         // tips, upward
    float d = oval(q, vec2(72, 7.6)), x = abs(q.x); vec3 k = mix(cream, shade.rgb, lid(abs(q.y + 1.0 - q.x * .02) - 1.5)); k = mix(k, vec3(.12, .54, .58), lid(abs(x - 50.0 + q.y * .5) - 3.4)); k = mix(k, mix(shade.rgb, cream, .25), lid(abs(x - 43.0 + q.y * .5) - 1.2));
    piece(mix(vec3(.12, .46, .52), vec3(0), .1), cone(q, vec3(-46, 4, 4.2), vec3(-54, 12, 1.2)), 2.6, 0.0, .5); piece(k, d, 6.0, 0.0, .55);
    if (grid <= 0.0) { glow(q - vec2(-14, -4.4), vec2(34, 1.0), .75); glow(q - vec2(32, -4.0), vec2(8, .8), .55); }
}
void awning(vec2 p) {
    float ab = parasol.x, l = parasol.y; if (ab < .02) return;
    p.x *= l; vec2 foot = vec2(70, 54), height = vec2(30, -92); height = mix(foot + vec2(0, -30), height, min(1.0, ab * 1.6));
    paints(shadow, smoothstep(1.0, .2, length((p - vec2(2, 53)) / vec2(80, 7))) * .13 * ab * (grid > 0.0 ? 0.0 : 1.0));
    ve = step(p.y, 52.0); piece(vec3(.84, .64, .44), stick(p, foot, height, 2.1), 2.1, (noise(p * vec2(1.2, .15)) - .5) * .5, .3); ve = 1.0;
    vec2 axis = normalize(height - foot), q = p - height; q = vec2(dot(q, vec2(-axis.y, axis.x)), -dot(q, axis));     // y, downward along the pole
    float a = clamp((ab - .3) / .7, 0.0, 1.2), W = mix(7.0, 68.0, a), H = mix(48.0, 33.0, a), as = asin(clamp(q.x / W, -1.0, 1.0));
    float edge = H - 1.0 - 4.0 * abs(sin((as / PI + .5) * 6.0 * PI)) * a, k = sqrt(max(.02, 1.0 - pow(clamp((H - q.y) / H, 0.0, 1.0), 2.0))), g = (asin(clamp(q.x / (W * k), -1.0, 1.0)) / PI + .5) * 6.0;
    vec3 c = mod(floor(g), 2.0) < .5 ? shade.rgb : cream; float dome = oval(q - vec2(0, H), vec2(W, H)), swells = sqrt(max(0.0, 1.0 - pow(fract(g) * 2.0 - 1.0, 2.0))) * 4.2 * k;
    if (a > .1) piece(shade.rgb * vec3(.48, .42, .54), oval(q - vec2(0, H - 2.0), vec2(W - 3.0, 6.0 * a)), 3.0, 0.0, 0.0);
    // skirt: a row of fringes under the seam
    piece(c, max(dome, q.y - edge + .5), 26.0, swells - smoothstep(1.6, 0.0, abs(q.y - edge + 7.0)) * 1.0 * a + (noise(q * 1.6) - .5) * .25, .12);
    piece(vec3(.96, .74, .36), min(length(q - vec2(0, -3.0)) - 3.0, oval(q - vec2(0, .5), vec2(6.5, 2.0))), 3.0, 0.0, .9);
}
void thing(vec2 p) {
    float z = extra.x; if (z < .02) return;
    vec2 q = turns(-load.z) * (p - load.xy) / z; float has = ve, d; ve *= extra.z > .5 ? step(p.y, 51.0) : 1.0; AA /= z;
    if (load.w < .5) {              // fishing bobber
        piece(cream, length(q) - 4.4, 4.4, 0.0, .9); piece(shade.rgb, max(length(q) - 4.5, q.y), 4.4, 0.0, .9); piece(vec3(.30, .26, .34), cone(q, vec3(0, -4, 1.0), vec3(0, -8, .8)), 1.0, 0.0, .4);
    } else if (load.w < 1.5) {      // paper envelope, with its wax seal
        d = box(q, vec2(19, 13.5), 2.2); float x = abs(q.x), sun = q.y + 13.5 - (19.0 - x) * .80, low = -(q.y - 13.5) - (19.0 - x) * .72, grain = (noise(q * 1.4) - .5) * .35; piece(vec3(.95, .89, .80), d, 2.4, grain, 0.0); piece(vec3(.99, .95, .88), max(d + .1, low * .78), 1.6, grain, 0.0); piece(vec3(1.0, .97, .91), max(d + .1, sun * .78), 2.0, grain, 0.0);
        vec2 e = q - vec2(0, 1.5); float a = atan(e.y, e.x); piece(shade.rgb * vec3(.94, .82, .86), length(e) - 4.8 - .5 * sin(a * 5.0 + 1.0) - .3 * sin(a * 8.0), 2.4, -smoothstep(1.0, 0.0, abs(length(e) - 2.9)) * .9, .8);
    } else if (load.w < 2.5) {      // sheet with folded corner
        float e = (q.x - q.y) - 21.0; d = max(box(q, vec2(13, 17), 1.6), e * .7071); piece(vec3(.96, .96, 1.0), d, 1.6, sin(q.x * .16 + q.y * .1) * 1.2 + (noise(q * 1.3) - .5) * .25, 0.0);
        for (int i = 0; i < 4; i++) { float y = -4.0 + float(i) * 5.0; paints(i == 0 ? mix(shade.rgb, vec3(.4, .3, .5), .15) : vec3(.62, .66, .78), lid(stick(q, vec2(-8, y + sin(q.x * 1.3 + y) * .3), vec2(i == 3 ? 1.0 : i == 0 ? 3.0 : 8.0, y), i == 0 ? 1.2 : .75))); }
        piece(vec3(.82, .86, .95), max(max(q.x - 12.6, -q.y - 16.6), -(e + 9.0) * .7071), 2.6, 0.0, .1);
    } else if (load.w > 6.5) {
    } else if (load.w > 5.5) {      // bottle with its letter
        vec2 c = q - vec2(0, 5); d = une(box(c, vec2(12.5, 18), 8.5), box(c - vec2(0, -25), vec2(4.4, 9), 2.0), 8.0); piece(vec3(.76, .54, .36), cone(c, vec3(0, -34, 3.2), vec3(0, -38, 3.8)), 3.2, (noise(c * 1.4) - .5) * .9, .1); piece(vec3(.36, .76, .67), d, 11.0, 0.0, .9);
        vec2 r = turns(.16) * (c - vec2(0, 1)); piece(vec3(.99, .93, .80), box(r, vec2(5.8, 13), 1.8), 5.2, 0.0, 0.0); paints(vec3(.74, .62, .50), lid(oval(r - vec2(0, -12.2), vec2(4.0, 1.4)))); piece(shade.rgb, box(r, vec2(6.2, 2.0), .6), 2.0, 0.0, .3); paints(vec3(.34, .74, .64), lid(d) * .20);
        piece(vec3(.36, .76, .67), box(c - vec2(0, -33), vec2(5.6, 1.8), 1.6), 1.8, 0.0, .9); glow(c - vec2(-8.4, -2), vec2(1.9, 11), .85); glow(c - vec2(8.8, 7), vec2(1.3, 5), .45); glow(c - vec2(-2.4, -24), vec2(1.1, 6), .7);
    } else {                         // rubber boot, with its sole
        d = une(cone(q, vec3(-4, -17, 8.0), vec3(-4, 7, 7.2)), cone(q, vec3(-3, 7.5, 6.8), vec3(10, 8.5, 6.0)), 6.0); d = max(d, -18.0 - q.y); vec3 k = vec3(.40, .58, .34); piece(k, d, 7.0, sin(q.y * .9 + q.x * .2) * .5 * smoothstep(-8.0, 2.0, q.y) * smoothstep(8.0, 2.0, q.y), .7);
        piece(vec3(.22, .24, .22), box(q - vec2(2.6, 14.4), vec2(14.6, 2.3), 1.8), 2.2, sin(q.x * 1.6) * .5, .2); piece(vec3(.66, .76, .48), box(q - vec2(-4, -17), vec2(8.8, 2.8), 2.2), 2.6, 0.0, .6); paints(vec3(.12, .16, .14), lid(oval(q - vec2(-4, -18.6), vec2(7.0, 1.5)))); glow(q - vec2(-8, -5), vec2(1.3, 7), .5);
    }
    AA *= z; ve = has;
}
void fishing(vec2 p) {
    ve = rod.w; if (ve < .02) { ve = 1.0; thing(p); return; }
    float l = sign(load.x - rod.x + .01), e = 1e4, cut = 1.0; vec2 m = rod.xy, d = vec2(sin(rod.z), -cos(rod.z)), c = m + d * 58.0, t = m + d * 98.0 + vec2(l * 10.0, 34.0) * extra.w, g = t;
    if (extra.y > .01) {             // line: taut if pulling, slack otherwise
        vec2 f = load.xy - vec2(0, load.w > .5 ? 12.0 * extra.x : 0.0), h = (t + f) * .5 + vec2(0, 13.0 * (1.0 - extra.w));
        for (int i = 1; i <= 8; i++) { float k = float(i) / 8.0; vec2 n = mix(mix(t, h, k), mix(h, f, k), k); e = min(e, stick(p, g, n, .55)); g = n; }
        paints(vec3(.45, .55, .60), lid(e - .7) * .25 * extra.y); paints(vec3(.93, .96, .98), lid(e) * extra.y);
    }
    thing(p);
    e = 1e4; g = m - d * 14.0; float span = dot(p - m, d); vec2 side = vec2(-d.y, d.x);
    for (int i = 1; i <= 8; i++) { float k = float(i) / 8.0; vec2 n = mix(mix(m - d * 14.0, c, k), mix(c, t, k), k); e = min(e, cone(p, vec3(g, mix(2.3, .8, k - .125)), vec3(n, mix(2.3, .8, k)))); g = n; }
    vec3 k = mix(vec3(.80, .56, .34), shade.rgb, lid(abs(abs(span - 40.0) - 14.0) - 1.6)); piece(k, e, 2.0, 0.0, .7); piece(vec3(.78, .58, .40), stick(p, m - d * 15.0, m + d * 7.0, 3.3), 3.3, (noise(p * 1.5) - .5) * .7, .05);     // cork handle
    vec2 r = p - m - d * 13.0 - side * 4.6; piece(vec3(.34, .38, .48), length(r) - 5.4, 3.0, 0.0, .8); piece(vec3(.88, .90, .95), length(r) - 3.0, 2.0, -smoothstep(.8, 0.0, abs(length(r) - 1.5)) * .6, .9); piece(vec3(.95, .72, .32), min(cone(r, vec3(0, 0, .9), vec3(4.5, 3.5, .9)), length(r - vec2(5, 4)) - 1.8), 1.5, 0.0, .9);
    ve = 1.0;
}
void main() {
    vec2 p = zone.xy + qt_TexCoord0 * zone.zw; AA = stride * 1.15; J = inverse(mat2(dFdx(p), dFdy(p)));
    if (grid > 0.0) { p = (floor(p / grid) + .5) * grid; AA = .02; }
    if (plane < .5) { awning(p); surf(p); } else fishing(p);
    fragColor = vec4(o.rgb * o.a, o.a) * qt_Opacity;
}
