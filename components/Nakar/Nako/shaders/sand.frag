#version 440
// Nako's sand: a mound with its hole, flying grains, and a castle. Drawn in two layers, one behind it and one in front,
// so it visibly sinks in for real. Same units as crab.frag: ground is at y = 50.
layout(location = 0) in vec2 qt_TexCoord0;
layout(location = 0) out vec4 fragColor;
layout(std140, binding = 0) uniform buf {
    mat4 qt_Matrix;
    float qt_Opacity;
    float stride;        // units per screen pixel
    float grid;        // 0: smooth. Otherwise, units per pixel block
    float plane;        // 0 behind Nako, 1 in front
    vec4 zone;         // x, y, width, and height of the visible area
    vec4 heap;       // height (0 to 1), open hole (0 to 1), trail direction (-1 to 1), time
    vec4 grains;       // progress (0 to 1), force, direction, seed
    vec4 castle;     // build progress (0 to 1), collapse (0 to 1), x position, flag (0 to 1)
    vec4 place;        // mound x position, scale (1 fits Nako), whether splashes are water, unused
};
const vec3 pale = vec3(.985, .905, .755), media = vec3(.930, .800, .620), abyss = vec3(.765, .600, .430), background = vec3(.42, .295, .215);
float AA;
vec4 o = vec4(0);
float lid(float d) { return clamp(.5 - d / AA, 0.0, 1.0); }
void paints(vec3 c, float a) { if (grid > 0.0) c = floor(c * 9.0 + .5) / 9.0; float t = a + o.a * (1.0 - a); o.rgb = t > .0001 ? mix(o.rgb, c, a / t) : c; o.a = t; }
float chance(vec2 p) { return fract(sin(dot(p, vec2(12.9898, 78.233))) * 43758.547); }
float une(float a, float b, float k) { float h = max(k - abs(a - b), 0.0) / k; return min(a, b) - h * h * k * .25; }
float stick(vec2 p, vec2 a, vec2 b, float r) { vec2 q = p - a, s = b - a; return length(q - s * clamp(dot(q, s) / max(dot(s, s), .001), 0.0, 1.0)) - r; }
float box(vec2 p, vec2 m, float r) { vec2 q = abs(p) - m + r; return min(max(q.x, q.y), 0.0) + length(max(q, 0.0)) - r; }
vec3 tint(vec2 p, float glow) {        // lighter at top-left, with flecks
    vec3 c = glow > .5 ? mix(media, pale, (glow - .5) * 2.0) : mix(abyss, media, glow * 2.0);
    float g = chance(floor(p * .9)), h = chance(floor(p * .9) + 7.0);
    return grid > 0.0 ? c : mix(mix(c, abyss, step(.93, g) * .30), vec3(1), step(.965, h) * .30);
}
void mount(vec2 p) {
    p = vec2(p.x - place.x, 52.0 + (p.y - 52.0)) / vec2(place.y) + vec2(0, 52.0 - 52.0 / place.y);
    float a = heap.x; if (a < .015) return;
    float width = sqrt(a), queue = 1.0 + abs(heap.z) * .85 * step(p.x * heap.z, 0.0);        // where it passed, it stays wider
    vec2 q = vec2(p.x / queue, p.y - 52.0);
    float bump = 1.0 + .055 * sin(q.x * .21 + 1.3) + .035 * sin(q.x * .47 + heap.w * 5.0 * abs(heap.z));
    vec2 r = vec2(74.0 * width, (q.y < 0.0 ? 19.0 * a : 5.0 * width) * bump) + .01;
    float k = length(q / r), d = k * (k - 1.0) / max(length(q / (r * r)), .0001);
    vec2 c = vec2(0, -10.5 * a), hr = vec2(53.0 * width, 5.8 * a) * heap.y + .01, h = q - c;      // the hole
    float e = length(h / hr), arco = c.y + hr.y * sqrt(max(0.0, 1.0 - h.x * h.x / (hr.x * hr.x)));
    if (plane > .5 && (q.y < c.y || (abs(h.x) < hr.x && q.y < arco))) return;                         // only the front rim goes in front
    float glow = clamp(.62 - q.x / r.x * .30 - (q.y / r.y) * .26 - smoothstep(1.35, 1.0, e) * .0, 0.0, 1.0);
    if (heap.y > .1) glow += smoothstep(1.28, 1.02, e) * step(1.0, e) * (h.y > 0.0 ? .30 : .10);      // hole rim, raised
    if (plane < .5) paints(vec3(.05, .06, .09), smoothstep(1.5, .75, length(vec2(p.x / queue, p.y - 54.0) / vec2(84.0 * width, 8.0 * width))) * .16 * min(1.0, a * 2.0) * (grid > 0.0 ? 0.0 : 1.0));
    paints(tint(p, clamp(glow, 0.0, 1.0)), lid(d));
    if (plane < .5 && heap.y > .1) paints(mix(background, abyss, clamp(.35 + h.y / hr.y * .5, 0.0, 1.0)), lid((e - 1.0) * hr.y) * lid(d));
}
void jumps(vec2 p) {        // grains: fly out of the hole, arc through the air, and roll a little on landing
    float t = grains.x, f = grains.y; if (t <= 0.0 || t >= 1.0 || f < .02) return;
    bool water = place.z > .5; p.x -= place.x;
    int n = int(12.0 + 26.0 * f);
    for (int i = 0; i < 38; i++) {
        if (i >= n) break;
        float a = chance(vec2(float(i), grains.w)), b = chance(vec2(float(i) + 31.0, grains.w)), c = chance(vec2(float(i) + 67.0, grains.w));
        if ((plane > .5) != (c > .32)) continue;
        float s = clamp(t * (1.35 + a * .5) - b * .34, 0.0, 1.0); if (s <= 0.0 || s >= 1.0) continue;
        float vx = (b - .5) * 190.0 * (.45 + f * .55) + grains.z * 80.0 * f, height = (34.0 + a * 74.0) * f, x0 = (chance(vec2(float(i) + 91.0, grains.w)) - .5) * 84.0;
        float y = (water ? 14.0 + 26.0 * b : 46.0) - 4.0 * height * s * (1.0 - s), dy = -4.0 * height * (1.0 - 2.0 * s);
        vec2 g = vec2(x0 + vx * s, y), v = vec2(vx, dy) * .010, size = vec2(.75 + c * c * 1.9);
        float d = stick(p, g, g - v, size.x * (1.0 - s * .35));
        paints(water ? mix(vec3(.93, .99, 1.0), vec3(.42, .82, .90), a) : mix(c > .6 ? pale : media, abyss, a * .7), lid(d) * smoothstep(1.0, .82, s));
    }
    if (plane < .5 && grid <= 0.0 && !water) {     // the dust
        for (int i = 0; i < 3; i++) { float l = float(i) - 1.0, s = t; vec2 g = vec2(l * (24.0 + 46.0 * s) + grains.z * 20.0 * s, 44.0 - 16.0 * s * f); paints(pale, smoothstep(1.0, .2, length((p - g) / (vec2(20, 11) * (.5 + s)))) * .20 * f * (1.0 - s) * smoothstep(0.0, .1, s)); }
    }
}
void tower(vec2 p, float width, float height, float g, float broken) {       // an overturned sand bucket, with battlements
    height *= g * (1.0 - broken * .82); if (height < 1.5) return;
    width *= 1.0 + broken * .55; p.x += sin(p.y * .5) * broken * 1.6;
    float k = 1.0 + (p.y + height) * .010, d = box(vec2(p.x / k, p.y + height * .5), vec2(width, height * .5), 1.8);
    if (g > .8) { float m = width * .8; float x = mod(p.x + m * 1.5, m) - m * .5; d = min(d, max(box(vec2(x, p.y + height + 1.6), vec2(m * .27, 3.0 * (1.0 - broken)), .8), abs(p.x) - width)); }
    paints(abyss, lid(d - 1.3) * .55);
    paints(tint(p, clamp(.62 - p.x / width * .30 - (p.y + height) * .004, 0.0, 1.0)), lid(d));
}
void work(vec2 p) {
    float g = castle.x; if (g < .01) return;
    float broken = castle.y, l = sign(castle.z); vec2 q = vec2((p.x - castle.z) * l, p.y - 53.0);
    float base = length(q / vec2(38.0 * min(1.0, g * 3.0) + 8.0 * broken + .01, (q.y < 0.0 ? 7.0 + broken * 8.0 : 3.5))) - 1.0;
    paints(tint(p, .58 - q.x * .006), lid(base * 6.0));
    tower(q - vec2(-17, -2), 7.6, 22.0, smoothstep(.20, .42, g), broken); tower(q - vec2(18, -2), 7.0, 18.0, smoothstep(.42, .62, g), broken); tower(q - vec2(0, -2), 11.5, 37.0, smoothstep(.62, .88, g), broken);
    if (g > .9 && broken < .4) { float y = -2.0 - 37.0 * (1.0 - broken * .82); paints(background, lid(max(box(q - vec2(0, -6.0), vec2(3.6, 6.4), 3.4), q.y + 2.0))); paints(background, lid(box(q - vec2(0, y + 13.0), vec2(1.5, 2.6), 1.4))); }
    if (castle.w > .01) { float falls = broken * 1.4, y = -40.0 * (1.0 - broken * .75); vec2 b = q - vec2(0, y); float s = sin(falls), c = cos(falls); b = mat2(c, -s, s, c) * b; float w = castle.w;
        paints(vec3(.55, .36, .24), lid(stick(b, vec2(0, 2), vec2(0, -17.0 * w), 1.0))); vec2 f = b - vec2(1.0, -13.0 * w - 1.0); f.y += sin(f.x * .5 - heap.w * 7.0) * .9 * smoothstep(0.0, 6.0, f.x); paints(vec3(1.0, .42, .36), lid(max(abs(f.y) - 4.2 * (1.0 - f.x / 13.0), max(-f.x, f.x - 13.0 * w)))); }
}
void main() {
    vec2 p = zone.xy + qt_TexCoord0 * zone.zw; AA = stride * 1.15;
    if (grid > 0.0) { p = (floor(p / grid) + .5) * grid; AA = .02; }
    mount(p); if (plane < .5) work(p); jumps(p);
    fragColor = vec4(o.rgb * o.a, o.a) * qt_Opacity;
}
