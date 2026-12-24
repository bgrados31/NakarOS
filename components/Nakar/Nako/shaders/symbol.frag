#version 440
// Nako's symbols: what comics draw beside a character's head. One at a time, with its animation; no images or font glyphs.
// Same units as crab.frag, except (0, 0) is the top of the head and negative y goes up.
layout(location = 0) in vec2 qt_TexCoord0;
layout(location = 0) out vec4 fragColor;
layout(std140, binding = 0) uniform buf {
    mat4 qt_Matrix;
    float qt_Opacity;
    float stride;        // units per screen pixel
    float grid;        // 0: smooth. Otherwise, units per pixel block
    float glyphKind;        // which one (see Symbol.qml)
    vec4 zone;         // x, y, width, and height of the visible area
    vec4 life;         // seconds since appearing, scale (0 to 1, overshoots slightly), opacity, side (1 right, -1 left)
    vec4 shade;         // Nako's color
};
const float PI = 3.14159265;
float AA;
vec4 o = vec4(0);
mat2 turns(float a) { float s = sin(a), c = cos(a); return mat2(c, -s, s, c); }
float stick(vec2 p, vec2 a, vec2 b, float r) { vec2 q = p - a, s = b - a; return length(q - s * clamp(dot(q, s) / max(dot(s, s), .001), 0.0, 1.0)) - r; }
float wedge(vec2 p, vec2 a, vec2 b, float r, float R) { vec2 q = p - a, s = b - a; float h = clamp(dot(q, s) / dot(s, s), 0.0, 1.0); return length(q - s * h) - mix(r, R, h); }       // stroke that thickens
float lid(float d) { return clamp(.5 - d / AA, 0.0, 1.0); }
void paints(vec3 c, float a) { float t = a + o.a * (1.0 - a); o.rgb = t > .0001 ? mix(o.rgb, c, a / t) : c; o.a = t; }
float raises(float a, float b, float x) { return smoothstep(a, b, x); }
float boot(float x) { return x <= 0.0 ? 0.0 : x >= 1.0 ? 1.0 : 1.0 + pow(2.0, -9.0 * x) * sin((x * 7.0 - .75) * 2.094); }       // arrives, overshoots, and settles back
// A fill with a white sticker border, lighter on top
void puts(vec3 c, float d, float y, float ve) {
    paints(vec3(1), lid(d - 2.4) * ve);
    vec3 s = mix(c, mix(c, vec3(1), .45), clamp(.35 - y * .035, 0.0, 1.0)); s *= mix(.86, 1.0, clamp(.8 - y * .05, 0.0, 1.0));
    if (grid > 0.0) s = floor(s * 7.0 + .5) / 7.0;
    paints(s, lid(d) * ve);
}
float heart(vec2 p, float r) { p = vec2(abs(p.x), -p.y) / r + vec2(0, .5); float d = p.x + p.y > 1.0 ? length(p - vec2(.25, .75)) - .35355 : sqrt(min(dot(p - vec2(0, 1), p - vec2(0, 1)), dot(p - .5 * max(p.x + p.y, 0.0), p - .5 * max(p.x + p.y, 0.0)))) * sign(p.x - p.y); return d * r - .6; }
float star(vec2 p, float r) {        // cinco puntas, romas
    float a = mod(atan(p.x, -p.y) + PI * .2, PI * .4) - PI * .2; vec2 q = length(p) * vec2(cos(a), abs(sin(a))); q -= vec2(r, 0);
    vec2 e = vec2(-r + r * .5 * cos(PI * .2), r * .5 * sin(PI * .2)); q -= e * clamp(dot(q, e) / dot(e, e), 0.0, 1.0); return length(q) * sign(q.y + (q.x) * .0) - 1.2;
}
float sparkle(vec2 p, float r) { p = abs(p); return (pow(pow(p.x / r, .62) + pow(p.y / r, .62), 1.0 / .62) - 1.0) * r * .42 - .4; }       // cuatro puntas
float drop(vec2 p, float r) { float d = length(p) - r; vec2 q = vec2(abs(p.x), p.y); return min(d, max(dot(q, vec2(.88, -.47)) - r * .99, max(p.y + r * .2, -p.y - r * 2.1))); }
void rays(vec2 p, float r, float n, float t, vec3 c) {       // burst outward and break apart
    if (t <= 0.0 || t >= 1.0) return;
    float a = atan(p.x, -p.y), k = 2.0 * PI / n; a = mod(a + k * .5, k) - k * .5; vec2 q = length(p) * vec2(sin(a), cos(a));
    float f = 1.0 - pow(1.0 - t, 3.0); paints(c, lid(stick(q, vec2(0, r + f * 9.0), vec2(0, r + f * 9.0 + 7.0 * (1.0 - t)), 1.7 * (1.0 - t * .5))) * (1.0 - t * t));
}
float zzz(vec2 p, float r) { return min(min(stick(p, vec2(-r, -r), vec2(r, -r), r * .26), stick(p, vec2(r, -r), vec2(-r, r), r * .26)), stick(p, vec2(-r, r), vec2(r, r), r * .26)); }
void note(vec2 p, float twice, float ve, vec3 c) {
    float d = min(length((turns(.4) * (p - vec2(-4, 8))) * vec2(.86, 1.1)) - 4.8, stick(p, vec2(.4, 8), vec2(.4, -10), 1.5));
    if (twice > .5) { d = min(d, min(length((turns(.4) * (p - vec2(9, 6))) * vec2(.86, 1.1)) - 4.8, stick(p, vec2(13.4, 6), vec2(13.4, -12), 1.5))); d = min(d, stick(p, vec2(.4, -9), vec2(13.4, -11), 2.6)); }
    else d = min(d, min(stick(p, vec2(.4, -10), vec2(7.5, -5), 2.2), stick(p, vec2(7.5, -5), vec2(6.5, 0), 1.5)));
    puts(c, d, p.y, ve);
}
void main() {
    vec2 p0 = zone.xy + qt_TexCoord0 * zone.zw; AA = stride * 1.15;
    if (grid > 0.0) { p0 = (floor(p0 / grid) + .5) * grid; AA = .02; }
    float t = life.x, z = max(life.y, .001), ve = life.z, side = life.w;
    vec2 place = vec2(50.0 * side, -16), p = (p0 - place) / z;
    AA /= z;
    vec3 amber = vec3(1.0, .68, .10), red = vec3(.98, .27, .30), pink = vec3(1.0, .36, .50), sky = vec3(.30, .70, .98), green = vec3(.16, .74, .52), lilac = vec3(.56, .46, .96), gold = vec3(1.0, .80, .22), gray = vec3(.60, .67, .78);
    if (glyphKind < 1.5) {              // exclama: drops stretched, squashes, and shakes
        vec2 q = turns(sin(t * 38.0) * .16 * exp(-t * 3.2) + .14 * side) * p; float e = 1.0 + .32 * exp(-t * 7.0) * cos(t * 26.0); q = (q - vec2(0, 15)) / vec2(1.0 / e, e) + vec2(0, 15);
        rays(p, 21.0, 8.0, t / .5, amber);
        puts(red, min(wedge(q, vec2(0, 2.5), vec2(0, -13), 3.0, 5.4), length(q - vec2(0, 13)) - 4.3), q.y, ve);
    } else if (glyphKind < 2.5) {       // pregunta: sways and the dot bounces
        vec2 q = turns(sin(t * 5.2) * .24 * side + .10 * side) * (p - vec2(0, 12)) + vec2(0, 12);
        vec2 c = q - vec2(0, -7.5); float a = atan(c.x, -c.y); float arco = abs(length(c) - 8.0) - 3.3; if (a < -1.75 || a > 2.6) arco = min(length(c - 8.0 * vec2(sin(-1.75), -cos(-1.75))), length(c - 8.0 * vec2(sin(2.6), -cos(2.6)))) - 3.3;
        float d = min(arco, stick(q, vec2(3.6, -.9), vec2(0, 5.0), 3.2)); d = min(d, length(q - vec2(0, 14.5 - 5.0 * abs(sin(t * 5.2)) * exp(-t * .8))) - 3.9);
        puts(sky, d, q.y, ve);
    } else if (glyphKind < 3.5) {       // idea: the bulb lights up and glows
        float glow = raises(.26, .32, t) * (1.0 - .55 * step(.38, t) * step(t, .44)); vec2 q = turns(.12 * side + sin(t * 9.0) * .05 * exp(-t)) * p;
        paints(gold, (grid > 0.0 ? 0.0 : smoothstep(32.0, 8.0, length(q - vec2(0, -4)))) * .55 * glow * ve);
        for (int i = 0; i < 2; i++) rays(q - vec2(0, -4), 15.0, 9.0, (t - .30 - float(i) * .62) / .6, gold);
        float d = min(length(q - vec2(0, -4)) - 10.5, wedge(q, vec2(0, 0), vec2(0, 7.5), 8.5, 5.2)); puts(mix(gray, gold, glow), d, q.y, ve);
        paints(vec3(.40, .45, .56), lid(stick(q, vec2(-3.4, 12.5), vec2(3.4, 12.5), 2.5)) * ve); paints(vec3(.40, .45, .56) * .8, lid(stick(q, vec2(-1.6, 16.6), vec2(1.6, 16.6), 1.9)) * ve);
        paints(vec3(1), lid(stick(q, vec2(-5, -8), vec2(-3, -10), 1.4)) * ve * .9);
    } else if (glyphKind < 4.5) {       // corazon: beats twice and releases two more
        for (int i = 0; i < 3; i++) { float n = float(i), s = (t - .25 - n * .32) / 1.15; if (s <= 0.0 || s >= 1.0) continue; vec2 q = p - vec2((n - 1.0) * 11.0 + sin(s * 6.0 + n * 2.0) * 5.0, -8.0 - s * 34.0); puts(mix(pink, red, n * .4), heart(turns(sin(s * 6.0 + n) * .25) * q, 11.0 * (.5 + s * .5)), q.y, ve * raises(1.0, .7, s)); }
        float l = 1.0 + .20 * pow(max(0.0, sin(t * 9.0)), 3.0); vec2 q = turns(.18 * side) * p / l; puts(red, heart(q, 25.0), q.y, ve); paints(vec3(1), lid(length(q - vec2(-5.5, -5.5)) - 2.3) * ve * .85);
    } else if (glyphKind < 5.5) {       // notas: one leaves, another follows
        for (int i = 0; i < 3; i++) { float n = float(i), s = (t - n * .42) / 1.5; if (s <= 0.0 || s >= 1.0) continue; vec2 q = p - vec2(mod(n, 2.0) < .5 ? -4.0 + sin(s * 7.0) * 6.0 : 10.0 - sin(s * 7.0) * 6.0, 12.0 - s * 44.0); q = turns(sin(s * 9.0 + n) * .30) * q / (boot(s * 3.0) * .92 + .001); note(q, mod(n, 2.0), ve * raises(1.0, .75, s), n < .5 ? lilac : n < 1.5 ? pink : sky); }
    } else if (glyphKind < 6.5) {       // nervous drop: slides down the temple
        float s = raises(.12, 1.25, t); vec2 q = p - vec2(-7.0 * side, -8.0 + s * 30.0); float e = 1.0 + .22 * sin(t * 11.0) * exp(-t * 2.2); q /= vec2(1.0 / e, e);
        puts(sky, drop(turns(-.16 * side) * q, 8.0), q.y, ve); paints(vec3(1), lid(length(q - vec2(-2.8, 1.0)) - 1.9) * ve * .9);
    } else if (glyphKind < 7.5) {       // enfado: throbbing vein, pulsing
        float l = 1.0 + .16 * step(.5, fract(t * 3.2)); vec2 q = turns(.18 * side) * p / l, a = abs(q); float d = min(stick(a, vec2(4.2, 13.5), vec2(5.0, 7.0), 2.6), stick(a, vec2(13.5, 4.2), vec2(7.0, 5.0), 2.6)); d = min(d, stick(a, vec2(5.0, 7.0), vec2(7.0, 5.0), 2.6));
        puts(red, d, q.y, ve);
    } else if (glyphKind < 8.5) {       // puntos: piensa
        for (int i = 0; i < 3; i++) { float n = float(i), s = fract(t / 1.15 - n * .16); vec2 q = p - vec2((n - 1.0) * 13.5, 2.0 - 9.0 * sin(min(s / .45, 1.0) * PI)); puts(lilac, length(q) - 4.6 * min(1.0, boot((t - n * .1) * 3.0)), q.y, ve * step(n * .1, t)); }
    } else if (glyphKind < 9.5) {       // chispas: joy, on both sides
        for (int i = 0; i < 5; i++) { float n = float(i), s = fract((t - n * .17) / .95); if (t < n * .17) continue; vec2 c = i == 0 ? vec2(4, 14) : i == 1 ? vec2(-108, 10) : i == 2 ? vec2(15, -7) : i == 3 ? vec2(-92, -10) : vec2(-50, -13); c.x *= side; float r = (i < 2 ? 15.0 : 10.0) * sin(s * PI); if (r > .6) puts(i == 1 || i == 2 ? pink : i == 4 ? sky : gold, sparkle(turns(s * .7) * (p - c), r), p.y - c.y, ve); }
    } else if (glyphKind < 10.5) {      // zeta: ronca
        for (int i = 0; i < 3; i++) { float n = float(i), s = (t - n * .5) / 1.7; if (s <= 0.0 || s >= 1.0) continue; vec2 q = p - vec2(-12.0 + s * 26.0 + sin(s * 7.0) * 3.0, 14.0 - s * 42.0); puts(lilac, zzz(turns(.16 + sin(s * 5.0) * .14) * q, 3.4 + s * 4.6), q.y, ve * raises(0.0, .15, s) * raises(1.0, .72, s)); }
    } else if (glyphKind < 11.5) {      // estrellas: orbit around its head
        for (int i = 0; i < 4; i++) { float a = t * 3.6 + float(i) * PI * .5, h = .5 + .5 * sin(a); vec2 q = p0 - vec2(cos(a) * 46.0, -18.0 + sin(a) * 9.0); AA = grid > 0.0 ? .02 : stride * 1.15; puts(i == 1 ? pink : i == 3 ? sky : gold, star(turns(t * 2.0 + float(i)) * q, (6.5 + 3.5 * h) * min(1.0, z)), q.y, ve * (.45 + .55 * h)); }
    } else if (glyphKind < 12.5) {      // nube: a private drizzle just for it
        vec2 q = p0 - vec2(sin(t * 1.9) * 4.0, -22.0); AA = grid > 0.0 ? .02 : stride * 1.15; q /= z;
        for (int i = 0; i < 5; i++) { float n = float(i), s = fract(t * 1.25 + n * .37); vec2 g = q - vec2(-20.0 + n * 10.0, 9.0 + s * 24.0); paints(sky, lid(stick(g, vec2(0, -3), vec2(-.8, 3), 1.6)) * ve * raises(1.0, .6, s) * raises(.25, .5, t)); }
        float d = min(min(length(q - vec2(-14, 2)) - 9.0, length(q - vec2(-2, -4)) - 12.5), min(length(q - vec2(13, 1)) - 10.0, stick(q, vec2(-15, 5), vec2(15, 5), 6.2))); puts(gray, d, q.y, ve);
    } else if (glyphKind < 13.5) {      // hecho: the checkmark draws itself
        vec2 q = turns(-.05 * side) * p; float a = raises(.06, .16, t), b = raises(.16, .34, t); rays(p, 19.0, 8.0, (t - .30) / .5, green);
        float d = stick(q, vec2(-10, 1), mix(vec2(-10, 1), vec2(-3, 9), a), 3.7); if (b > 0.0) d = min(d, stick(q, vec2(-3, 9), mix(vec2(-3, 9), vec2(12, -10), b), 3.7)); puts(green, d, q.y, ve);
    } else if (glyphKind < 14.5) {      // no: two strokes and a shake
        vec2 q = p - vec2(sin(t * 34.0) * 4.0 * exp(-max(0.0, t - .28) * 5.0) * step(.28, t), 0); float a = raises(.04, .14, t), b = raises(.16, .26, t);
        float d = stick(q, vec2(-8.5, -8.5), mix(vec2(-8.5), vec2(8.5), a), 3.7); if (b > 0.0) d = min(d, stick(q, vec2(8.5, -8.5), mix(vec2(8.5, -8.5), vec2(-8.5, 8.5), b), 3.7)); puts(red, d, q.y, ve);
    } else if (glyphKind > 16.5) {      // perla: rises from the sand, catches the light, and shines
        AA = grid > 0.0 ? .02 : stride * 1.15 / z; vec2 q = (p0 - vec2(0, -22.0 - 5.0 * sin(t * 3.0))) / z; float d = length(q) - 11.5;
        rays(q, 14.0, 10.0, (t - .15) / .7, gold); rays(q, 14.0, 10.0, (t - 1.1) / .7, gold);
        paints(vec3(1), lid(d - 2.2) * ve); vec3 iris = .5 + .5 * cos(6.2831 * (q.x * .035 - q.y * .05 + t * .5 + vec3(.0, .33, .62)));
        vec3 c = mix(vec3(.86, .82, .88), vec3(1), clamp(.55 - (q.x + q.y) * .045, 0.0, 1.0)); paints(mix(c, c * .8 + iris * .24, .65), lid(d) * ve); paints(vec3(1), lid(length(q - vec2(-4.2, -4.6)) - 2.6) * ve); paints(vec3(1), lid(length(q - vec2(3.6, 4.4)) - 1.2) * ve * .7);
    } else if (glyphKind > 15.5) {      // pompas: drift out of its mouth, sway, and pop
        AA = grid > 0.0 ? .02 : stride * 1.15;
        for (int i = 0; i < 5; i++) { float n = float(i), s = (t - n * .30) / 1.35; if (s <= 0.0 || s >= 1.0) continue; float r = (4.0 + mod(n * 2.6, 5.0)) * min(1.0, s * 4.0); vec2 q = p0 - vec2(12.0 * side + s * (30.0 + n * 5.0) * side + sin(s * 8.0 + n) * 4.0, 34.0 - s * (62.0 + n * 6.0)); float d = length(q) - r, broken = smoothstep(.93, 1.0, s);
            if (broken > 0.0) { rays(q, r * .6, 6.0, .3 + broken * .6, sky); continue; }
            paints(vec3(.74, .90, 1.0), lid(d) * .34); paints(mix(sky, pink, .5 + .5 * sin(q.x * .5 + n)), lid(abs(d + .8) - .75) * .75); paints(vec3(1), lid(length(q + r * vec2(.36, .40)) - r * .20) * .95); }
    } else {                       // risa: tears flying out to both sides
        AA = grid > 0.0 ? .02 : stride * 1.15;
        for (int i = 0; i < 6; i++) { float n = float(i), l = mod(n, 2.0) < .5 ? 1.0 : -1.0, s = fract(t / .72 + floor(n * .5) * .33); vec2 v = vec2(l * (24.0 + 8.0 * floor(n * .5) + s * 32.0), 12.0 - 34.0 * s + 52.0 * s * s), w = vec2(l * 34.0, -34.0 + 104.0 * s); vec2 q = p0 - v; q = turns(-atan(w.x, -w.y) + PI) * q; puts(sky, drop(q, 5.4 * sin(sqrt(s) * PI) * min(1.0, z) + .2), q.y, ve * step(.03, s) * step(s, .92)); }
    }
    fragColor = vec4(o.rgb * o.a, o.a) * qt_Opacity;
}
