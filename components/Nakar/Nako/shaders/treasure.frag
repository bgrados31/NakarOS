#version 440
// Nako's treasures and what it places on its beach, each modeled here. From -50 to 50 on both axes; ground at y = 46.
// Each piece is a silhouette with height: height gives each point's normal, which drives light, shadow, and sheen. Colors
// in shadow shift violet and sunlit ones shift cream, just like its body.
layout(location = 0) in vec2 qt_TexCoord0;
layout(location = 0) out vec4 fragColor;
layout(std140, binding = 0) uniform buf {
    mat4 qt_Matrix;
    float qt_Opacity;
    float stride;        // units per screen pixel
    float what;         // which one (Treasures.qml)
    float silhouette;     // 1: not yet found, shape only
    float nightfall;       // 1: at night, with lantern and lighthouse lit
    vec4 ownShade;         // Nako's color; in silhouette mode, the silhouette color
};
const float PI = 3.14159265;
const vec3 cream = vec3(1.0, .965, .89), wood = vec3(.66, .43, .27), green = vec3(.24, .60, .40), gold = vec3(.98, .74, .28), red = vec3(.93, .33, .27), gray = vec3(.58, .65, .72);
float AA; vec4 o = vec4(0); mat2 J;
mat2 turns(float a) { float s = sin(a), c = cos(a); return mat2(c, -s, s, c); }
float chance(vec2 p) { return fract(sin(dot(p, vec2(127.1, 311.7))) * 43758.5453); }
float noise(vec2 p) { vec2 i = floor(p), f = fract(p); f = f * f * (3.0 - 2.0 * f); return mix(mix(chance(i), chance(i + vec2(1, 0)), f.x), mix(chance(i + vec2(0, 1)), chance(i + vec2(1)), f.x), f.y); }
float veins(vec2 p) { return noise(p) * .6 + noise(p * 2.3 + 7.0) * .3 + noise(p * 5.1) * .1; }
float stick(vec2 p, vec2 a, vec2 b, float r) { vec2 q = p - a, s = b - a; return length(q - s * clamp(dot(q, s) / max(dot(s, s), .001), 0.0, 1.0)) - r; }
float cone(vec2 p, vec3 a, vec3 b) { vec2 q = p - a.xy, s = b.xy - a.xy; float k = clamp(dot(q, s) / max(dot(s, s), .001), 0.0, 1.0); return length(q - s * k) - mix(a.z, b.z, k); }
float box(vec2 p, vec2 m, float r) { vec2 q = abs(p) - m + r; return min(max(q.x, q.y), 0.0) + length(max(q, 0.0)) - r; }
float oval(vec2 p, vec2 r) { float a = length(p / r), b = length(p / (r * r)); return a * (a - 1.0) / max(b, .0001); }
float une(float a, float b, float k) { float h = max(k - abs(a - b), 0.0) / k; return min(a, b) - h * h * k * .25; }
float removes(float a, float b, float k) { return -une(-a, b, k); }
float lid(float d) { return clamp(.5 - d / AA, 0.0, 1.0); }
void paints(vec3 c, float a) { if (silhouette > .5) c = ownShade.rgb; float t = a + o.a * (1.0 - a); o.rgb = t > .0001 ? mix(o.rgb, c, a / t) : c; o.a = t; }
vec2 low(float h) { return clamp(vec2(dFdx(h), dFdy(h)) * J, vec2(-6), vec2(6)); }        // slope of the height toward each side
// Lighting for a piece: `d` silhouette, `r` thickness, `h` surface relief, `lustre` glossiness
void piece(vec3 c, float d, float r, float h, float lustre) {
    if (silhouette > .5) { paints(c, lid(d)); return; }
    float t = clamp(-d / r, 0.0, 1.0), height = r * sqrt(max(.0001, t * (2.0 - t))) * .92 + h; vec2 g = low(height); g *= min(1.0, 2.4 / max(length(g), .001));
    vec3 n = normalize(vec3(-g, 1.0)), l = normalize(vec3(-.52, -.74, .72)); float f = dot(n, l);
    o.rgb *= 1.0 - .42 * smoothstep(4.5, -.5, d) * (1.0 - lid(d));                           // shadow cast onto what is behind
    vec3 s = c * mix(vec3(.50, .36, .52), vec3(.74, .62, .74), smoothstep(-.7, .3, f)), m = mix(c, vec3(1.0, .95, .82), .30), k = mix(s, c, smoothstep(-.05, .58, f)); k = mix(k, m, smoothstep(.55, 1.0, f));
    k += vec3(1.0, .80, .60) * .13 * max(0.0, dot(n, normalize(vec3(.35, .9, .1))));          // bounce light from the sand
    vec3 v = reflect(-l, n); k += vec3(1.0, .98, .94) * (pow(max(0.0, v.z), 22.0) * .55 + pow(max(0.0, v.z), 90.0) * .75) * lustre;
    paints(k, lid(d));
}
void line(vec3 c, float d, float a) { if (silhouette < .5) paints(c, lid(d) * a * step(.01, o.a)); }
void groove(float d, float width, float a) { if (silhouette < .5) o.rgb = mix(o.rgb, o.rgb * vec3(.60, .46, .56), smoothstep(width, .0, abs(d)) * a); }      // a groove
void glow(vec2 p, vec2 r, float a) { if (silhouette < .5) o.rgb = mix(o.rgb, vec3(1), smoothstep(1.0, .55, length(p / r)) * a * o.a); }
vec2 hand(vec2 p) { return p + (vec2(noise(p * .11), noise(p * .11 + 9.0)) - .5) * 2.2; }          // no edge looks ruler-straight

void seashell(vec2 p) {
    vec2 c = p - vec2(0, 33); float r = length(c), a = atan(c.x, -c.y), R = 65.0 - 9.0 * a * a, ripple = cos(a * 17.0);
    float d = max(r - R - 1.8 * ripple, (abs(a) - .84 + .16 * smoothstep(30.0, 60.0, r)) * r * .85), ear = une(cone(p, vec3(-13, 31, 5), vec3(13, 31, 5)), length(p - vec2(0, 34)) - 7.0, 4.0);
    piece(vec3(.96, .56, .52), ear, 6.0, sin(p.x * 1.3) * .5, .3); vec3 k = mix(vec3(1.0, .80, .72), vec3(.98, .47, .47), smoothstep(62.0, 8.0, r)); k = mix(k, vec3(1.0, .90, .82), smoothstep(.45, .55, fract(r * .055 + .1)) * smoothstep(.75, .55, fract(r * .055 + .1)) * .5);
    piece(k, d, 17.0, ripple * 2.0 * smoothstep(6.0, 34.0, r) + sin(r * .9) * .16, .35);
}
void conch(vec2 p) {
    vec2 q = turns(-.62) * p + vec2(2, 1); vec3 c = vec3(.98, .76, .52);
    for (int i = 5; i >= 0; i--) { float k = float(i) / 5.0; vec2 m = vec2(sin(float(i) * 2.2) * 1.4, mix(16.0, -43.0, pow(k, .80))), s = vec2(mix(27.0, 4.0, pow(k, .82)), mix(20.0, 5.0, k)); vec2 u = q - m; float strip = smoothstep(.0, .5, sin(u.y / s.y * 5.0 + u.x / s.x * 1.4)); vec3 b = mix(c, vec3(.80, .44, .32), strip * .55 + .12 * veins(q * .3)); piece(b, oval(turns(-.14) * u, s), s.y * .95, sin(u.x * .75 + u.y * .2) * .22, .55); }
    vec2 b = turns(.42) * (q - vec2(8, 21)); piece(vec3(1.0, .80, .70), oval(b, vec2(11.5, 18.5)), 5.0, 0.0, .7); line(vec3(.88, .42, .40), oval(b - vec2(1.5, 1), vec2(7.5, 14)), 1.0); line(vec3(.42, .16, .22), oval(b - vec2(3, 2.5), vec2(4.4, 10)), .85);
}
void star(vec2 p) {
    vec2 q = turns(.20) * hand(p) - vec2(0, 1); float a = atan(q.x, -q.y), r = length(q), b = mod(a + PI * .2, PI * .4) - PI * .2; vec2 f = r * vec2(sin(b), cos(b)); f.x += sin(f.y * .09 + floor((a + PI * .2) / (PI * .4)) * 2.0) * 1.6 * smoothstep(10.0, 40.0, f.y);
    float d = cone(vec2(abs(f.x), f.y), vec3(0, 0, 14.5), vec3(0, 40, 4.0)); d = une(d, r - 17.0, 7.0); float g = 0.0; vec2 z = vec2(mod(f.x + 2.6, 5.2) - 2.6, mod(f.y + floor((f.x + 2.6) / 5.2) * 2.6, 5.2) - 2.6); g = smoothstep(2.0, .4, length(z)) * smoothstep(.0, -3.0, d) * (abs(f.x) < 2.6 ? 1.5 : .75);
    piece(mix(vec3(.97, .52, .22), vec3(1.0, .70, .30), smoothstep(8.0, 0.0, abs(f.x)) * .8 + .2 * veins(q * .2)) + vec3(.10, .12, .10) * g, d, 13.0, g * 1.2, .25);
}
void clam(vec2 p) {
    float a; vec3 lilac = vec3(.66, .57, .82); vec2 c = p - vec2(0, 11);
    float d = max(oval(c, vec2(44, 27)), -c.y - 3.0 + c.x * c.x * .004); piece(mix(lilac * .92, vec3(.95, .86, .92), smoothstep(.40, .50, fract(oval(c, vec2(44, 27)) * .16)) * .35), d, 16.0, cos(oval(c, vec2(44, 27)) * 1.05) * .45, .4);
    line(vec3(.26, .12, .20), max(oval(p - vec2(0, 8), vec2(41, 9)), 0.0), 1.0); d = oval(p - vec2(2, 12), vec2(31, 6.5)); piece(vec3(1.0, .66, .64), d, 5.0, sin(p.x * .6) * .5, .9);
    piece(vec3(.97, .97, 1.0), length(p - vec2(-13, 7.5)) - 6.0, 6.0, 0.0, 1.2);
    vec2 q = turns(.13) * (p - vec2(0, 1)); float e = oval(q - vec2(0, 2), vec2(45, 34)); d = max(e, q.y - q.x * q.x * .0035 + .0); vec2 u = q - vec2(0, 2); a = atan(u.x, -u.y); piece(mix(lilac, vec3(.97, .88, .94), smoothstep(.40, .50, fract(e * .15)) * .4), d, 17.0, cos(e * .95) * .55 + cos(a * 22.0) * .25, .45);
}
void stone(vec2 p) {
    vec2 q = hand(p); float d = une(oval(q - vec2(-7, 13), vec2(33, 25)), oval(q - vec2(13, 16), vec2(27, 21)), 16.0), v = veins(p * .16 + 3.0), band = abs(p.y - 12.0 - sin(p.x * .09) * 5.0 + p.x * .22 + (v - .5) * 9.0);
    vec3 c = mix(vec3(.55, .59, .64), vec3(.74, .76, .77), v); c *= .94 + .12 * step(.72, noise(p * .9)); c = mix(c, vec3(.95, .94, .90), smoothstep(3.4, 2.2, band)); c = mix(c, vec3(.95, .94, .90), smoothstep(1.5, .7, abs(band - 6.0)) * .8); piece(c, d, 22.0, (v - .5) * 1.4, .30);
}
void seaweed(vec2 p) {
    for (int i = 0; i < 5; i++) {
        float f = float(i), x = (i == 0 ? -9.0 : i == 1 ? 10.0 : i == 2 ? -20.0 : i == 3 ? 21.0 : 0.0), h = i == 4 ? 88.0 : i < 2 ? 70.0 : 48.0, t = clamp((45.0 - p.y) / h, 0.0, 1.0), curve = sin(t * 5.4 + f * 1.9) * 7.5 * t + x * .35 * t, w = (5.0 + 3.6 * sin(t * PI)) * sqrt(max(0.0, 1.0 - pow(t, 3.0))), curl = sin(t * h * .52 + f) * 1.7 * smoothstep(.02, .2, t) * (1.0 - t);
        float u = p.x - x - curve, d = max(abs(u + curl * .3) - w - curl * sign(u), max(p.y - 46.0, 45.0 - h - p.y)) * .82; vec3 c = mix(vec3(.13, .42, .32), vec3(.52, .78, .38), t * .75 + .12 * sin(f * 3.0)); piece(c, d, 6.5, sin(t * h * .52 + f + u * .35) * .8 - smoothstep(1.6, 0.0, abs(u)) * 1.1, .55);
    }
}
void boot(vec2 p) {
    vec2 q = hand(p); float rod = cone(vec2(q.x, q.y), vec3(-11, -26, 15), vec3(-9, 14, 14.5)), foot = une(oval(q - vec2(-7, 26), vec2(18, 15)), oval(q - vec2(17, 29), vec2(20, 13)), 12.0), d = une(rod, foot, 12.0); d = max(d, -30.0 - q.y + q.x * .05); vec3 c = mix(vec3(.30, .47, .29), vec3(.45, .60, .34), veins(p * .12));
    float fold = sin((q.y - q.x * .35) * .55) * smoothstep(20.0, 4.0, abs(q.y - 8.0)) * smoothstep(12.0, -14.0, q.x) * 1.1; piece(c, d, 14.0, fold, .85);
    piece(vec3(.20, .23, .20), max(box(q - vec2(5, 41), vec2(33, 5.5), 4.5), -99.0), 5.0, step(.5, fract(p.x * .11)) * .0, .2); for (int i = 0; i < 6; i++) groove(stick(p, vec2(-22.0 + float(i) * 11.0, 42), vec2(-22.0 + float(i) * 11.0, 47), 0.0), 1.8, .8);
    vec2 b = q - vec2(-11.5, -31); piece(vec3(.60, .73, .42), cone(b, vec3(-14, 0, 5.4), vec3(14, 1, 5.4)), 5.4, 0.0, .6); line(vec3(.13, .18, .13), oval(b - vec2(0, -3.4), vec2(14, 2.6)), .9);
    b = turns(.22) * (q - vec2(-9, -4)); piece(vec3(.86, .52, .36), box(b, vec2(8, 7.2), 2.4), 2.0, 0.0, .1); for (int i = 0; i < 4; i++) { float s = float(i) * 5.0 - 7.5; line(cream, min(stick(b, vec2(s, -9.2), vec2(s, -5.6), .7), stick(b, vec2(s, 9.2), vec2(s, 5.6), .7)), .95); }
}
void glass(vec2 p) {
    vec2 q = turns(.30) * (hand(p) - vec2(0, 10)); float d = une(oval(q - vec2(-9, 2), vec2(24, 17)), oval(q - vec2(13, -4), vec2(20, 16)), 14.0); d = une(d, oval(q - vec2(4, -13), vec2(12, 9)), 10.0); float v = veins(p * .10); vec3 c = mix(vec3(.22, .66, .62), vec3(.52, .88, .78), v);
    piece(c, d, 15.0, (v - .5) * 2.0, .5); if (silhouette < .5) { float inside = smoothstep(-2.0, -14.0, d); o.rgb = mix(o.rgb, vec3(.80, 1.0, .93), inside * smoothstep(-12.0, 16.0, q.y + q.x * .4) * .55); o.rgb += (chance(floor(p * 3.0)) - .5) * .05; for (int i = 0; i < 4; i++) { float f = float(i); glow(q - vec2(-12.0 + 9.0 * f, 4.0 - 6.0 * mod(f, 2.0)), vec2(1.9 - .25 * f), .55); } o.a *= mix(1.0, .90, inside); } glow(turns(.25) * (q - vec2(-9, -8)), vec2(10, 2.6), .75);
}
void urchin(vec2 p) {
    vec2 c = p - vec2(0, 13); float r = length(c), a = atan(c.x, -c.y); vec3 m = vec3(.36, .22, .52);
    for (int k = 0; k < 2; k++) { float n = k == 0 ? 15.0 : 12.0, s = a / PI * n + (k == 0 ? .5 : 0.0), id = floor(s), w = (fract(s) - .5) / n * PI * r, span = (k == 0 ? 43.0 : 36.0) + 5.0 * chance(vec2(id, 3.0 + float(k))), g = mix(3.6, .5, clamp((r - 16.0) / (span - 16.0), 0.0, 1.0)); float d = max(abs(w) - g, r - span); if (c.y > 0.0) d = max(d, c.y - 33.0); piece(mix(m, vec3(.70, .50, .80), smoothstep(20.0, 44.0, r) * .8 + .15 * float(k)), d, 2.6, 0.0, .35); }
    piece(mix(vec3(.46, .30, .62), vec3(.60, .42, .74), veins(p * .2)), r - 23.0, 23.0, smoothstep(1.7, .4, length(vec2(mod(c.x + 3.5, 7.0) - 3.5, mod(c.y + 3.5, 7.0) - 3.5))) * .8, .25);
    for (int i = 0; i < 2; i++) { vec2 e = c - vec2(i == 0 ? -8.0 : 8.0, -3); piece(vec3(.99, .98, .96), length(e) - 6.4, 6.4, 0.0, .3); line(vec3(.12, .07, .12), length(e - vec2(.8, .8)) - 3.7, 1.0); glow(e - vec2(-.6, -.8), vec2(1.7), 1.0); } line(vec3(.16, .08, .18), max(abs(length(c - vec2(0, 5)) - 4.6) - .9, 6.0 - c.y), 1.0);
}
void coral(vec2 p) {
    vec2 q = hand(p); float d = cone(q, vec3(1, 45, 8.5), vec3(-2, 14, 6.6)); d = une(d, cone(q, vec3(-2, 16, 6.4), vec3(-17, -12, 5.2)), 6.0); d = une(d, cone(q, vec3(-17, -12, 5.2), vec3(-21, -36, 4.6)), 5.0); d = une(d, cone(q, vec3(-2, 14, 6.4), vec3(14, -12, 5.2)), 6.0); d = une(d, cone(q, vec3(14, -12, 5.2), vec3(10, -40, 4.8)), 5.0); d = une(d, cone(q, vec3(13, -8, 4.6), vec3(33, -22, 4.4)), 6.0); d = une(d, cone(q, vec3(-13, -4, 4.6), vec3(-35, -14, 4.2)), 6.0); d = une(d, cone(q, vec3(-1, 26, 5.0), vec3(24, 11, 4.4)), 7.0); d = une(d, cone(q, vec3(-2, 30, 4.8), vec3(-24, 18, 4.2)), 7.0); d = une(d, cone(q, vec3(-1, 4, 4.4), vec3(-3, -20, 4.0)), 7.0);
    vec2 z = vec2(mod(q.x + step(4.0, mod(q.y, 8.0)) * 4.0, 8.0) - 4.0, mod(q.y, 4.0) - 2.0); float g = smoothstep(1.5, .3, length(z)) * smoothstep(0.0, -2.0, d); piece(mix(ownShade.rgb, vec3(1.0, .72, .62), smoothstep(20.0, -44.0, p.y) * .55) + g * .22, d, 6.0, g * .9 + (veins(p * .4) - .5), .30);
}
void key(vec2 p) {
    vec2 q = turns(-.72) * p; vec3 c = mix(vec3(.78, .55, .28), vec3(.36, .60, .52), smoothstep(.50, .72, veins(p * .11 + 4.0)) * .75); float t = 1e4; for (int i = 0; i < 3; i++) { float a = float(i) * 2.094 + PI; t = une(t, abs(length(q - vec2(0, -27) - vec2(sin(a), cos(a)) * 9.0) - 7.4) - 2.9, 3.0); }
    float d = une(t, cone(q, vec3(0, -14, 3.6), vec3(0, 41, 3.2)), 3.0); d = une(d, min(box(q - vec2(8, 36), vec2(7.5, 3.4), 1.4), box(q - vec2(6.5, 26), vec2(6, 3.0), 1.4)), 2.0); d = removes(d, length(q - vec2(11, 31.0)) - 2.2, 1.0); piece(c, d, 3.8, (veins(p * .5) - .5) * .8, .9); piece(c, box(q - vec2(0, -10), vec2(6.4, 2.4), 2.2), 2.4, 0.0, .9); piece(c, box(q - vec2(0, 16), vec2(5.2, 2.0), 1.8), 2.0, 0.0, .9);
}
void coin(vec2 p) {
    vec2 q = turns(-.12) * p; float r = length(q) + (veins(p * .12) - .5) * 1.6; piece(gold * vec3(.72, .60, .52), length(p - vec2(3.4, 4.6)) - 36.5, 6.0, step(.5, fract(atan(p.y, p.x) * 11.0)) * .6, .4); float b = mod(atan(q.x, -q.y) + PI * .2, PI * .4) - PI * .2; vec2 f = length(q) * vec2(sin(b), cos(b)); float star = cone(vec2(abs(f.x), f.y), vec3(0, 0, 8.0), vec3(0, 17, 1.5)), pearls = length(vec2(r - 29.0, (fract(atan(q.x, q.y) / PI * 15.0) - .5) * 6.1)) - 1.6;
    float h = smoothstep(-2.0, 0.0, r - 34.0) * 2.4 + smoothstep(1.2, -2.5, star) * 3.0 + smoothstep(.8, -1.0, pearls) * 1.4 + (veins(p * .35) - .5) * .9; vec3 c = mix(gold, vec3(.70, .46, .22), smoothstep(2.0, -.5, abs(star)) * .35 + smoothstep(.55, .75, veins(p * .09)) * .35); piece(c, r - 36.5, 3.0, h, 1.0);
}
void pearl(vec2 p, bool black) {
    vec2 c = p - vec2(0, 15); float a = atan(c.x, c.y), ripple = cos(a * 15.0), e = oval(c, vec2(46, 28)), d = max(e - ripple * 1.0, -c.y - 1.0); vec3 outside = black ? vec3(.33, .33, .47) : vec3(.96, .72, .66); piece(mix(outside, outside * 1.15 + .06, smoothstep(.4, .5, fract(e * .14)) * .6), d, 17.0, ripple * 1.1 * smoothstep(.0, .8, length(c) / 40.0) + cos(e * .9) * .3, .35);
    d = oval(c - vec2(0, -1), vec2(46, 10.5)) - ripple * .5 * step(0.0, c.y); piece(black ? vec3(.50, .50, .68) : vec3(1.0, .88, .82), d, 4.0, 0.0, .3); d = oval(c - vec2(0, 0), vec2(39, 7.6)); if (silhouette < .5) { vec3 i = .5 + .5 * cos(6.283 * (c.x * .018 + c.y * .05 + vec3(0, .33, .67))); paints(mix(black ? vec3(.24, .24, .38) : vec3(.98, .80, .78), i, .24), lid(d)); o.rgb *= 1.0 - .40 * smoothstep(1.0, .3, length((c - vec2(2, 1)) / vec2(29, 7))); }
    vec2 q = p - vec2(0, -7); float r = length(q); d = r - 23.0; piece(black ? vec3(.21, .22, .33) : vec3(.96, .94, .95), d, 23.0, 0.0, black ? 1.0 : .8);
    if (silhouette < .5) { float z = clamp(r / 23.0, 0.0, 1.0); vec3 i = .5 + .5 * cos(6.283 * (z * z * .9 - q.y * .012 + q.x * .008 + vec3(.05, .36, .70))); o.rgb = mix(o.rgb, o.rgb * .55 + i * (black ? .45 : .60), lid(d) * (black ? .50 : .30) * smoothstep(.15, .85, z)); o.rgb += (black ? vec3(.30, .36, .60) : vec3(.40, .24, .20)) * lid(d) * smoothstep(.72, .98, z) * smoothstep(-2.0, 20.0, q.y) * .55; } glow(turns(-.6) * (q - vec2(-8.5, -9.5)), vec2(6.5, 4.2), .95); glow(q - vec2(-1.5, -14.5), vec2(1.8), .7);
}
void seahorse(vec2 p) {
    // faces left: snout, arched neck, ringed chest, and curled tail
    const vec3 v[14] = vec3[14](vec3(6, -29, 9.6), vec3(12, -20, 8.2), vec3(12, -10, 9.4), vec3(7, 0, 11.8), vec3(3, 9, 11.6), vec3(3, 18, 9.2), vec3(7, 26, 6.8), vec3(10, 33, 5.4), vec3(9, 40, 4.4), vec3(2, 44, 3.7), vec3(-6, 42, 3.1), vec3(-9, 35.5, 2.6), vec3(-4.5, 31.5, 2.2), vec3(-.5, 35, 1.8));
    vec3 c = vec3(1.0, .72, .28), belly = vec3(1.0, .90, .62), aleta = vec3(1.0, .50, .34); float d = 1e4, s = 0.0, near = 1e4, side = 0.0;
    for (int i = 0; i < 13; i++) { vec2 a = v[i].xy, b = v[i + 1].xy, t = b - a; float k = clamp(dot(p - a, t) / dot(t, t), 0.0, 1.0), e = length(p - a - t * k) - mix(v[i].z, v[i + 1].z, k); if (e < near) { near = e; s = float(i) + k; side = dot(p - a - t * k, normalize(vec2(t.y, -t.x))) / mix(v[i].z, v[i + 1].z, k); } d = une(d, e, 3.0); }
    // dorsal fin, with its rays
    vec2 q = p - vec2(14, 3); float an = atan(q.y, q.x), ra = length(q); float al = max(max(ra - 20.0 - 1.4 * cos(an * 13.0), -q.x), abs(q.y + 1.0) - 13.0 + q.x * .12); piece(aleta, al, 4.0, cos(an * 13.0) * 1.2, .4);
    // crest: droplets merging into the nape
    float cr = cone(p, vec3(2, -36, 4.6), vec3(-1, -44, 2.2)); cr = une(cr, cone(p, vec3(8, -37, 4.6), vec3(8, -47, 2.2)), 3.0); cr = une(cr, cone(p, vec3(13, -34, 4.4), vec3(18, -42, 2.0)), 3.0); cr = une(cr, cone(p, vec3(16, -27, 4.0), vec3(23, -32, 1.8)), 3.0); cr = une(cr, cone(p, vec3(18, -19, 3.6), vec3(24, -21, 1.6)), 3.0); piece(aleta, cr, 4.0, 0.0, .5);
    float head = une(length(p - vec2(4, -28)) - 10.6, cone(p, vec3(-1, -25, 6.4), vec3(-19, -17.5, 3.5)), 6.0); head = une(head, length(p - vec2(-21, -16.8)) - 4.3, 3.0); head = une(head, length(p - vec2(5, -21)) - 8.0, 5.0); float all = une(d, head, 5.0), body = smoothstep(1.0, 2.0, s);
    float ring = cos((s < 6.0 ? s * 1.35 : 8.1 + (s - 6.0) * 1.9) * 2.0 * PI) * body * step(head, 900.0) * smoothstep(-1.0, 4.0, head); vec3 k = mix(c, belly, smoothstep(.05, .75, side) * body * smoothstep(8.0, 5.0, s)); k = mix(k, c * vec3(.94, .74, .60), smoothstep(-.2, -.95, side) * .5); k = mix(k, k * vec3(.86, .66, .56), smoothstep(-.35, -1.0, ring) * .55);
    piece(k, all, 9.5, ring * .85 + (veins(p * .4) - .5) * .4, .55);
    for (int i = 0; i < 5; i++) { float f = float(i); line(vec3(1.0, .88, .58), length(p - vec2(13.0 - abs(f - 1.5) * 1.6 - step(2.5, f) * (f - 2.0) * 2.0, -12.0 + f * 7.6)) - 1.25, .85); }
    vec2 g = turns(-.5) * (p - vec2(9, -15)); float ag = max(oval(g, vec2(6.8, 3.9)) - .5 * cos(g.y * 4.0), -g.x - 5.0); piece(aleta * vec3(1.0, 1.12, 1.1), ag, 2.6, cos(g.y * 3.2) * .5, .4);
    vec2 e = p - vec2(1.5, -29.5); piece(vec3(1.0, .97, .90), length(e) - 5.4, 5.4, 0.0, .2); line(vec3(.13, .07, .10), length(e - vec2(-.8, .3)) - 4.1, 1.0); glow(e - vec2(-2.3, -1.4), vec2(1.7), 1.0); glow(e - vec2(.7, 1.8), vec2(.9), .8); groove(stick(p, vec2(-24.5, -15.6), vec2(-19.5, -15.4), 0.0), 1.2, .8); glow((p - vec2(-3, -20.0)) , vec2(0.01), 0.0); if (silhouette < .5) o.rgb = mix(o.rgb, vec3(1.0, .46, .40), smoothstep(4.6, 1.0, length((p - vec2(-3.5, -21.5)) * vec2(1, 1.3))) * .45);
}
void anchor(vec2 p) {
    vec3 c = mix(gray, vec3(.62, .40, .30), smoothstep(.48, .74, veins(p * .10 + 2.0)) * .75); float d = cone(p, vec3(0, -24, 4.0), vec3(0, 33, 5.6)), r = length(p - vec2(0, 3)); float arco = max(abs(r - 33.0) - mix(6.0, 3.4, clamp(abs(p.x) / 34.0, 0.0, 1.0)), 13.0 - p.y); d = une(d, arco, 6.0);
    for (int i = 0; i < 2; i++) { float s = i == 0 ? -1.0 : 1.0; vec2 q = vec2(p.x * s, p.y) - vec2(33, 13); d = une(d, max(max(-q.y * .6 - q.x * .8 - 6.0, q.x * .95 - q.y * .3 - 8.5), q.y * .9 + q.x * .1 - 8.0 + abs(q.x) * .2), 2.5); }
    piece(c, abs(length(p - vec2(0, -35)) - 8.0) - 3.0, 3.0, 0.0, .8); piece(c, d, 5.5, (veins(p * .4) - .5) * 1.3, .7); piece(wood, cone(p, vec3(-18, -18, 3.4), vec3(18, -18, 3.4)), 3.4, (veins(p * vec2(.2, 1.2)) - .5) * .9, .3); piece(c, min(length(p - vec2(-20, -18)), length(p - vec2(20, -18))) - 4.4, 4.4, 0.0, .8);
    float u = clamp((p.y + 30.0) / 66.0, 0.0, 1.0), x = 9.5 * sin(u * 10.0 + .4), so = max(abs(p.x - x) - 2.4, abs(p.y - 3.0) - 31.0) * .72, ahead = step(0.0, cos(u * 10.0 + .4)); if (silhouette > .5) return; if (ahead > .5) piece(vec3(.93, .84, .66), so, 2.4, sin((p.x + p.y) * 1.7) * .5, .1);
}
void towel(vec2 p) {
    vec2 q = vec2(p.x + (p.y - 36.0) * .62, p.y - sin(p.x * .13) * 1.0); float d = box(q - vec2(0, 37), vec2(40, 9), 2.4), f = min(abs(q.x + 40.0), abs(q.x - 40.0)); for (int i = 0; i < 7; i++) { float y = 29.5 + float(i) * 2.6; piece(cream, min(stick(q, vec2(-43.5, y), vec2(-39, y), .8), stick(q, vec2(43.5, y), vec2(39, y), .8)), 1.0, 0.0, 0.0); }
    vec3 c = mix(ownShade.rgb, cream, smoothstep(.45, .55, abs(fract(q.x / 20.0 + .25) - .5) * 2.0)); piece(c, d, 3.0, sin(p.x * .13) * 2.4 + (noise(p * 1.4) - .5) * .7, .0); float e = box(q - vec2(33, 32.0), vec2(10.5, 6.0), 4.0); piece(cream, e, 5.5, sin(q.x * .5) * .4 + (noise(p * 1.4) - .5) * .5, .0); line(ownShade.rgb, max(e + .4, abs(q.x - 33.0) - 2.2), .85);
}
void castle(vec2 p) {
    vec3 c = mix(vec3(.90, .72, .45), vec3(.98, .84, .58), veins(p * .14)); c *= .95 + .10 * noise(p * 2.2); vec2 q = hand(p); float g = (noise(p * .9) - .5) * .8;
    piece(c * vec3(.95, .92, .90), oval(p - vec2(0, 45), vec2(47, 5.5)), 5.0, g, 0.0); float d = box(q - vec2(0, 30), vec2(31, 17), 2.0); d = min(d, max(abs(mod(q.x + 4.5, 9.0) - 4.5) - 2.6, max(8.0 - q.y, q.y - 16.0) )); d = max(d, abs(q.x) - 31.0); piece(c, d, 7.0, g, 0.0);
    for (int i = 0; i < 2; i++) { float s = i == 0 ? -1.0 : 1.0; vec2 m = vec2(q.x * s - 28.0, q.y); d = max(abs(m.x) - mix(9.0, 13.0, clamp((m.y + 12.0) / 58.0, 0.0, 1.0)), max(-12.0 - m.y, m.y - 46.0)) - .8; piece(c, d, 11.0, g + smoothstep(1.2, 0.0, abs(m.y - 4.0)) * 1.2, 0.0); d = cone(vec2(m.x, m.y), vec3(0, -12, 11.5), vec3(0, -29, .8)); d = max(d, m.y + 9.0); piece(mix(c, ownShade.rgb, .10) * vec3(1.02, .97, .93), d, 10.0, g + sin(m.y * 1.3) * .4, 0.0); line(vec3(.42, .25, .18), min(box(m - vec2(0, 14), vec2(2.3, 4.0), 2.2), 99.0), .9); }
    d = max(abs(q.x) - mix(11.0, 14.0, clamp((q.y + 24.0) / 60.0, 0.0, 1.0)), max(-22.0 - q.y, q.y - 30.0)) - .8; piece(c, d, 13.0, g + smoothstep(1.4, 0.0, abs(q.y + 6.0)) * 1.3, 0.0); d = max(cone(q, vec3(0, -21, 14.0), vec3(0, -39, 1.0)), q.y + 18.0); piece(c * vec3(1.02, .97, .92), d, 12.0, g + sin(q.y * 1.2) * .4, 0.0);
    line(vec3(.42, .25, .18), min(box(q - vec2(0, -11), vec2(2.8, 4.6), 2.6), 99.0), .9); line(vec3(.36, .20, .16), max(oval(q - vec2(0, 39), vec2(8.6, 14)), q.y - 46.0), 1.0); if (silhouette < .5) for (int i = 0; i < 5; i++) { vec2 m = vec2(-20.0 + float(i) * 10.0, 33.0 - 2.0 * mod(float(i), 2.0)); if (i != 2 && i != 0 && i != 4) piece(i == 1 ? vec3(1.0, .64, .60) : cream, oval(p - m, vec2(3.0, 2.4)), 2.2, 0.0, .5); }
    piece(wood, stick(p, vec2(0, -36), vec2(0, -49), 1.0), 1.0, 0.0, 0.0); vec2 b = p - vec2(1, -45); d = max(max(b.x - 14.0 + abs(b.y - sin(b.x * .4) * 1.2) * .7, -b.x), abs(b.y - sin(b.x * .4) * 1.2) - 4.4); piece(ownShade.rgb, d, 2.0, sin(b.x * .5) * 1.0, .2);
}
void palm(vec2 p) {
    float t = clamp((46.0 - p.y) / 64.0, 0.0, 1.0); vec2 q = p - vec2(-12.0 + 17.0 * t * t, 0); float an = fract(t * 11.0), w = mix(6.6, 3.6, t) + 1.2 * an; piece(mix(wood * vec3(.86, .82, .80), wood * vec3(1.18, 1.14, 1.10), an), max(abs(q.x) - w, max(p.y - 46.0, -20.0 - p.y)), 6.0, an * 1.6 + (veins(p * vec2(1.0, .3)) - .5) * .8, .1);
    piece(vec3(.90, .76, .50), oval(p - vec2(-12, 46), vec2(17, 4)), 3.6, (noise(p) - .5) * .6, 0.0); vec2 c = p - vec2(5, -20);
    for (int i = 0; i < 9; i++) {
        float f = float(i), a = i < 4 ? mix(-2.35, 2.35, f / 3.0) : mix(-1.75, 1.75, (f - 4.0) / 4.0), l = i < 4 ? 40.0 : 37.0 - 7.0 * abs(cos(a * .9)) * step(abs(a), .5), falls = i < 4 ? 25.0 : 15.0; vec2 e = vec2(sin(a), -cos(a) * .72); float best = 1e4, k = 0.0, u = 0.0; vec2 z = vec2(0);
        for (int j = 1; j <= 9; j++) { float h = float(j) / 9.0; vec2 y = e * h * l + vec2(0, h * h * falls), s = y - z; float g = clamp(dot(c - z, s) / dot(s, s), 0.0, 1.0); vec2 v = c - z - s * g; float m = length(v); if (m < best) { best = m; k = (float(j) - 1.0 + g) / 9.0; u = (s.x * v.y - s.y * v.x) / max(length(s), .01); } z = y; }
        float teeth = abs(fract(k * 11.0 + abs(u) * .07) - .5) * 2.0, width = (1.0 + 8.2 * pow(sin(PI * clamp(k * .92 + .06, 0.0, 1.0)), .8)) * (.72 + .28 * teeth); vec3 v = mix(vec3(.12, .42, .30), vec3(.44, .74, .36), i < 4 ? .22 : .55 + .20 * sin(f * 2.0)); piece(mix(v, v * vec3(1.25, 1.15, .8), k * .5), (best - width) * .8, 3.6, teeth * .7 - smoothstep(1.1, 0.0, abs(u)) * 1.0, .30);
    }
    for (int i = 0; i < 3; i++) piece(vec3(.52, .33, .22), length(c - vec2(float(i) * 6.0 - 6.5, i == 1 ? 7.0 : 3.8)) - 4.9, 4.9, (veins(p * .7) - .5) * .8, .35);
}
void parasol(vec2 p) {
    piece(wood * 1.15, stick(p, vec2(6, 46), vec2(-4, -36), 1.9), 1.9, (veins(p * vec2(1.2, .2)) - .5) * .6, .3); piece(vec3(.92, .78, .52), oval(p - vec2(6, 46), vec2(13, 3.4)), 3.0, (noise(p) - .5) * .6, 0.0); vec2 q = turns(-.12) * (p - vec2(-3, -6)); float W = 46.0, H = 34.0, g = asin(clamp(q.x / W, -1.0, 1.0)) / PI + .5;
    float inside = oval(q - vec2(0, 1), vec2(W - 1.5, 6.0)); piece(ownShade.rgb * vec3(.58, .48, .56), inside, 3.0, 0.0, 0.0); float k = sqrt(max(.02, 1.0 - pow(clamp(-q.y / H, 0.0, 1.0), 2.0))), m = asin(clamp(q.x / (W * k), -1.0, 1.0)) / PI + .5, n = m * 7.0, b = abs(sin(asin(clamp(q.x / W, -1.0, 1.0)) * 3.5 + 3.5 * PI * .5)) * 4.0;
    float d = max(oval(q, vec2(W, H)), q.y - b + .5); vec3 c = mod(floor(n), 2.0) < .5 ? ownShade.rgb : cream; piece(c, d, 26.0, sqrt(max(0.0, 1.0 - pow(fract(n) * 2.0 - 1.0, 2.0))) * 3.2 * k, .12); groove((fract(n + .5) - .5) * W * k * .42, 1.1, .5); piece(cream, length(q - vec2(0, -34.5)) - 2.8, 2.8, 0.0, .5);
}
void lantern(vec2 p) {
    vec3 h = vec3(.27, .36, .42); if (silhouette < .5) { float r = length((p - vec2(0, 12)) * vec2(1.05, .9)); o = vec4(1.0, .80, .40, smoothstep(48.0, 6.0, r) * .42 * nightfall); }
    piece(h, abs(length((p - vec2(0, -27)) * vec2(1.0, .86)) - 13.0) - 1.4, 1.5, 0.0, .8); piece(h, box(p - vec2(0, 41), vec2(19, 5.5), 3.4), 5.0, 0.0, .6); float d = une(oval(p - vec2(0, 11), vec2(18.5, 25)), box(p - vec2(0, 14), vec2(15, 21), 9.0), 8.0); vec3 v = mix(vec3(.66, .84, .84), vec3(1.0, .82, .42), nightfall); piece(v, d, 17.0, 0.0, 1.0); if (silhouette < .5) o.a = max(o.a, lid(d));
    if (silhouette < .5) { float a = lid(d + 1.0); o.rgb = mix(o.rgb, mix(vec3(.80, .93, .92), vec3(1.0, .93, .62), nightfall), smoothstep(22.0, 3.0, length((p - vec2(0, 16)) * vec2(1.1, .8))) * a * (.35 + .5 * nightfall)); }
    piece(cream, box(p - vec2(0, 30), vec2(5.5, 7), 2.0), 5.5, sin(p.x * 1.2) * .3, .2); float f = une(length(p - vec2(0, 16.5)) - 4.6, cone(p, vec3(0, 14, 3.4), vec3(1.2, 2, .4)), 4.0); line(vec3(1.0, .52, .16), f, .25 + .75 * nightfall); line(vec3(1.0, .93, .62), une(length(p - vec2(0, 18)) - 2.6, cone(p, vec3(0, 16, 1.8), vec3(.4, 10, .3)), 2.0), nightfall); line(vec3(.20, .14, .12), stick(p, vec2(0, 24), vec2(0, 19.5), .7), 1.0);
    for (int i = 0; i < 2; i++) { float s = i == 0 ? -1.0 : 1.0; piece(h, max(abs(length((p - vec2(0, 11)) * vec2(1.0, .70)) - 19.0) - 1.1, -p.x * s + 8.0), 1.2, 0.0, .7); } piece(h, max(oval(p - vec2(0, -11), vec2(17, 10)), p.y + 10.0), 8.0, 0.0, .7); piece(h, box(p - vec2(0, -10), vec2(17.5, 2.2), 2.0), 2.2, 0.0, .7); glow(turns(.1) * (p - vec2(-10, 5)), vec2(2.2, 11), .70);
}
void boat(vec2 p) {
    vec2 q = turns(.05) * p; piece(wood * .92, cone(q, vec3(-3, 26, 2.2), vec3(-3, -46, 1.5)), 2.0, 0.0, .3); float y = clamp((q.y + 42.0) / 58.0, 0.0, 1.0), belly = 34.0 * pow(sin(y * PI * .5), .72) + sin(y * PI) * 3.0; float d = max(max(q.x - belly, .2 - q.x), max(-42.0 - q.y, q.y - 16.0 + q.x * .10)) * .8; vec3 c = mix(cream, ownShade.rgb, smoothstep(.4, -.4, abs(q.y - 2.0) - 4.6)); piece(c, d, 11.0, sin(y * PI) * 5.0 * sin(clamp(q.x / max(belly, 1.0), 0.0, 1.0) * PI) - smoothstep(.8, 0.0, abs(q.y + 14.0)) * .5, .08);
    d = max(max(-q.x - 6.0 - 19.0 * pow(y, 1.2), q.x + 6.4), max(-34.0 - q.y, q.y - 14.0)) * .8; piece(cream * vec3(.97, .96, .95), d, 8.0, sin(y * PI) * 3.0, .05); float edge = 21.0 + q.x * q.x * .0042 * -1.0; float shell = max(max(abs(q.x) - 45.0 + pow(max(0.0, q.y - 19.0), 1.25) * .72, edge - q.y), q.y - 44.0) - .8; float tab = fract((q.y - edge) / 7.0); vec3 m = mix(vec3(.60, .36, .22), vec3(.80, .54, .33), veins(vec2(q.x * .05, q.y * .8 + floor((q.y - edge) / 7.0) * 9.0))); piece(m, shell, 13.0, tab * 1.2, .25); groove((tab - .5 < 0.0 ? tab : tab - 1.0) * 7.0, 1.0, .75);
    float r = abs(q.y - edge - .5) - 2.2; piece(cream, max(r, abs(q.x) - 46.5), 2.4, 0.0, .3); piece(gray, abs(length(q - vec2(26, 31)) - 4.0) - 1.4, 1.4, 0.0, .8); piece(ownShade.rgb, max(max(q.x - 11.0 + abs(q.y + 44.0 - sin(q.x * .5)) * .5, -q.x - 2.5), abs(q.y + 44.0 - sin(q.x * .5)) - 3.2), 1.8, sin(q.x * .6), .1);
}
void lighthouse(vec2 p) {
    if (silhouette < .5 && nightfall > .5) { float y = abs(p.y + 28.0), x = abs(p.x); o = vec4(1.0, .90, .56, smoothstep(4.0 + x * .24, 0.0, y) * smoothstep(50.0, 8.0, x) * .62); float r = length(p - vec2(0, -28)); o.a = max(o.a, smoothstep(24.0, 4.0, r) * .6); }
    vec2 q = hand(p); piece(mix(vec3(.50, .50, .56), vec3(.70, .69, .70), veins(p * .2)), une(oval(q - vec2(-11, 44), vec2(20, 8)), oval(q - vec2(13, 45), vec2(18, 7)), 8.0), 7.0, (veins(p * .3) - .5) * 3.0, .1);
    float k = clamp((p.y + 18.0) / 58.0, 0.0, 1.0), w = mix(9.0, 16.5, pow(k, 1.25)), v = (p.y + p.x * p.x * .012) / 14.5 + .30; vec3 c = mix(cream, red, smoothstep(.02, .06, fract(v * .5)) * smoothstep(.52, .48, fract(v * .5))); piece(c, max(abs(p.x) - w, max(-18.0 - p.y, p.y - 42.0 + p.x * p.x * .012)), 15.0, (veins(p * .4) - .5) * .5, .25);
    line(vec3(.30, .20, .20), max(box(p - vec2(1, 36), vec2(4.4, 7.0), 4.0), p.y - 42.0), 1.0); line(vec3(.30, .38, .46), box(p - vec2(1, 15), vec2(2.8, 4.0), 2.6), 1.0); line(vec3(.30, .38, .46), box(p - vec2(0, -5), vec2(2.4, 3.4), 2.3), 1.0); vec3 h = vec3(.27, .34, .42); piece(mix(vec3(.62, .84, .88), vec3(1.0, .88, .46), nightfall), box(p - vec2(0, -28), vec2(7.4, 8.5), 2.0), 7.0, 0.0, 1.0); if (nightfall > .5) glow(p - vec2(0, -28), vec2(6, 7), .8); line(h, min(stick(p, vec2(0, -36), vec2(0, -20), .7), min(stick(p, vec2(-7.2, -36), vec2(-7.2, -20), .9), stick(p, vec2(7.2, -36), vec2(7.2, -20), .9))), 1.0);
    piece(h, box(p - vec2(0, -18.5), vec2(14, 2.2), 1.8), 2.4, 0.0, .5); line(h, min(stick(p, vec2(-13, -24), vec2(13, -24), .6), min(stick(p, vec2(-13, -24), vec2(-13, -19), .7), stick(p, vec2(13, -24), vec2(13, -19), .7))), 1.0); piece(red, max(oval(p - vec2(0, -35), vec2(11, 12)), p.y + 35.0), 8.0, 0.0, .6); piece(h, length(p - vec2(0, -47)) - 1.9, 1.9, 0.0, .6);
}
void bottle(vec2 p) {     // the one from the letters
    vec2 c = turns(.55) * p - vec2(0, 10); float d = une(box(c, vec2(17, 25), 11.0), box(c - vec2(0, -34), vec2(5.8, 13), 2.4), 11.0); vec3 glass = vec3(.36, .76, .67);
    piece(vec3(.76, .54, .36), cone(c, vec3(0, -45, 4.2), vec3(0, -51, 5.0)), 4.2, (noise(c * 1.1) - .5) * 1.1, .1); piece(glass, d, 15.0, 0.0, .9);
    vec2 r = turns(.16) * (c - vec2(0, 2)); piece(vec3(.99, .93, .80), box(r, vec2(8, 18), 2.4), 7.0, sin(r.y * 1.1) * .15, 0.0); paints(vec3(.74, .62, .50), lid(oval(r - vec2(0, -16.8), vec2(5.6, 2.0)))); piece(ownShade.rgb, box(r, vec2(8.6, 2.8), .8), 2.6, 0.0, .3); if (silhouette < .5) paints(glass * .95, lid(d) * .20);
    piece(glass, box(c - vec2(0, -44), vec2(7.6, 2.5), 2.2), 2.5, 0.0, .9); glow(c - vec2(-11.4, -2), vec2(2.6, 15), .85); glow(c - vec2(12, 10), vec2(1.7, 7), .45); glow(c - vec2(-3.2, -32), vec2(1.4, 8), .7);
}
void main() {
    vec2 p = qt_TexCoord0 * 100.0 - 50.0; AA = stride * 1.25; J = inverse(mat2(dFdx(p), dFdy(p))); int n = int(what + .5);
    if (n == 1) seashell(p); else if (n == 2) conch(p); else if (n == 3) star(p); else if (n == 4) clam(p); else if (n == 5) stone(p); else if (n == 6) seaweed(p); else if (n == 7) boot(p); else if (n == 8) glass(p);
    else if (n == 9) urchin(p); else if (n == 10) coral(p); else if (n == 11) key(p); else if (n == 12) coin(p); else if (n == 13) pearl(p, false); else if (n == 14) seahorse(p); else if (n == 15) anchor(p); else if (n == 16) pearl(p, true); else if (n == 17) bottle(p);
    else if (n == 20) towel(p); else if (n == 21) castle(p); else if (n == 22) palm(p); else if (n == 23) parasol(p); else if (n == 24) lantern(p); else if (n == 25) boat(p); else if (n == 26) lighthouse(p);
    if (n == 40) o = vec4(mix(vec3(.34, .22, .14), vec3(.03, .03, .10), nightfall), (1.0 - smoothstep(4.0, 48.0, length(p))) * .46);     // shadow on the sand
    // at night, under moonlight; except where lantern and lighthouse shine
    else if (nightfall > .5 && silhouette < .5) { float luce = n == 24 ? smoothstep(44.0, 14.0, length(p - vec2(0, 14))) : n == 26 ? max(smoothstep(34.0, 10.0, length(p - vec2(0, -28))), smoothstep(16.0, 8.0, abs(p.y + 28.0)) * step(10.0, abs(p.x))) : 0.0; o.rgb *= mix(vec3(.60, .64, .90), vec3(1), luce); }
    fragColor = vec4(clamp(o.rgb, 0.0, 1.0) * o.a, o.a) * qt_Opacity;
}
