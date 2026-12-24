#version 440
// Nako drawn entirely here: a soft body of merged blobs, lit from top-left. No images, any size.
// Units: body is about 92 wide and 100 from ground to eyes; body center is (0, 0) and ground is at y = 50.
// Everything worn sits in body space (tilts and squashes with it); legs sit in ground space.
layout(location = 0) in vec2 qt_TexCoord0;
layout(location = 0) out vec4 fragColor;
layout(std140, binding = 0) uniform buf {
    mat4 qt_Matrix;
    float qt_Opacity;
    float stride;        // units per screen pixel
    float grid;        // 0: smooth. Otherwise, units per pixel block
    float shineOn;      // how much it iridesces, like nacre
    vec4 zone;         // x, y, width, and height of the visible area
    vec4 color;        // the body
    vec4 ink;        // eyes and mouth
    vec4 pose;         // x, y, tilt, squash
    vec4 eyes;         // x, y of each eye: left, right
    vec4 looks;         // look direction x, y; open left, right
    vec4 faceSet;         // eye shape (0 oval, 1 happy arc, 2 sleepy, 3 spiral, 4 squeezed; 5 and 6, heart and star, are separate: Shine.qml), brow (1 angry, -1 sad), blush, spiral spin
    vec4 mouth;         // smile, open, width, y
    vec4 clawI;       // x, y, angle, openness
    vec4 clawD;
    vec4 outside;        // how far each claw peeks out, how far legs peek out, ground shadow
    vec4 feet1;        // x, y of each foot
    vec4 feet2;
    vec4 feet3;
    vec4 carries;        // cabeza, ojos, cuello, orejas
    vec4 hand;         // what it holds in the right claw (book between both), in the left; angle of each item
    vec4 raises;         // book page turn (0 to 1), unused, sleep bubble, time
    vec4 sandCover;        // height where underground parts are clipped (sand.frag covers it), unused, unused, whether clipping is active
};
const float PI = 3.14159265;
float AA;
mat2 J;             // from pixels to units, to know which way each piece points up
mat2 turns(float a) { float s = sin(a), c = cos(a); return mat2(c, -s, s, c); }
float une(float a, float b, float k) { float h = max(k - abs(a - b), 0.0) / k; return min(a, b) - h * h * k * .25; }
float subtracts(float a, float b, float k) { return -une(-a, b, k); }
float stick(vec2 p, vec2 a, vec2 b, float r) { vec2 q = p - a, s = b - a; return length(q - s * clamp(dot(q, s) / max(dot(s, s), .001), 0.0, 1.0)) - r; }
float sheet(vec2 p, vec2 m, float r) { vec2 q = abs(p) - m + r; return min(max(q.x, q.y), 0.0) + length(max(q, 0.0)) - r; }
float oval(vec2 p, vec2 r) { float a = length(p / r), b = length(p / (r * r)); return a * (a - 1.0) / max(b, .0001); }
float arco(vec2 p, float r, float width, float thick) {        // arc open downwards, centered at top
    p.x = abs(p.x); vec2 e = vec2(sin(width), -cos(width)) * r;
    return (e.y * p.x > e.x * p.y ? length(p - e) : abs(length(p) - r)) - thick;
}
float lid(float d) { return clamp(.5 - d / AA, 0.0, 1.0); }
vec4 envelope(vec4 down, vec3 c, float a) { return vec4(mix(down.rgb, c * 1.0, a) , down.a + a * (1.0 - down.a)); }
void paints(inout vec4 o, vec3 c, float a) { float t = a + o.a * (1.0 - a); o.rgb = t > .0001 ? mix(o.rgb, c, a / t) : c; o.a = t; }

vec2 toBody(vec2 p) {
    p = turns(-pose.z) * (p - vec2(pose.x, 40.0 + pose.y)) + vec2(0, 40);
    float s = pose.w;
    return vec2(p.x / (1.0 + s), 50.0 - (50.0 - p.y) / (1.0 - s));
}
float trunk(vec2 p) {
    float k = 1.0 + (p.y + 6.0) * .0022;                          // slightly wider at the bottom
    float d = sheet(vec2(p.x / k, p.y - 8.0), vec2(46, 31), 29.0);
    d = une(d, stick(p, vec2(eyes.x * .86, -10), eyes.xy, 13.6), 11.0);
    d = une(d, stick(p, vec2(eyes.z * .86, -10), eyes.zw, 13.6), 11.0);
    if (outside.x > .02) d = une(d, stick(p, vec2(-34, 12), mix(vec2(-34, 12), clawI.xy, .82), 5.4 * min(1.0, outside.x * 1.6)), 8.0);
    if (outside.y > .02) d = une(d, stick(p, vec2(34, 12), mix(vec2(34, 12), clawD.xy, .82), 5.4 * min(1.0, outside.y * 1.6)), 8.0);
    return d;
}
// The claw: a mitten with a slit that opens. Points up at angle 0, and left when positive. The thumb sits inside; turning it inward
// flips it like a wrist, leaving it on top instead of underneath
float claw(vec2 p, vec4 g, float t, float side) {
    p = turns(-g.z) * (p - g.xy) / max(t, .01);
    side *= 1.0 - 2.0 * smoothstep(.5, 1.3, g.z * side);
    float d = oval(p - vec2(0, -3), vec2(15.0, 18.0));
    float a = .20 + g.w * .62;
    vec2 q = p - vec2(-1.5 * side, -1.0);
    float r = length(q), an = atan(q.x + 3.4 * side, -q.y);              // the slit angles toward the thumb
    float cut = r * sin(clamp(abs(an - .10 * side) - a, -PI * .5, PI * .5));
    d = subtracts(d, max(cut, 1.0 - r), 3.2);
    return d * t;
}
float paws(vec2 p) {
    float d = 1e3, l = outside.z;
    vec2 c = pose.xy * vec2(1, .9);
    vec2 f[6] = vec2[6](feet1.xy, feet1.zw, feet2.xy, feet2.zw, feet3.xy, feet3.zw);
    for (int i = 0; i < 6; i++) {
        float s = i < 3 ? -1.0 : 1.0, n = float(i < 3 ? i : i - 3);
        vec2 hip = c + vec2(s * (34.0 - n * 11.0), 27.0), foot = mix(hip, f[i], l);
        vec2 knee = mix(hip, foot, .52) + vec2(s * 2.2, -.5) * l;
        d = min(d, une(stick(p, hip, knee, 5.2), stick(p, knee, foot, 4.8), 2.0));
    }
    return d;
}
// Volume: distance to the edge acts as height
vec3 models(vec3 c, float d, vec2 n, float radio, vec2 p) {
    float t = clamp(-d / radio, 0.0, 1.0), z = sqrt(max(0.0, 1.0 - (1.0 - t) * (1.0 - t)));
    vec3 N = normalize(vec3(n * (1.0 - t), z + .02));
    float glow = dot(N, normalize(vec3(-.42, -.78, .62)));
    vec3 height = mix(c, vec3(1.0, .985, .96), .36), low = c * mix(vec3(.62, .50, .58), vec3(.76, .74, .84), step(.72, dot(c, vec3(.33))));
    vec3 o = mix(low, c, smoothstep(-.55, .38, glow));
    o = mix(o, height, smoothstep(.45, 1.05, glow) * .85);
    if (shineOn > .01) {       // nacre: color shifts with tilt
        float f = (1.0 - z) * 2.2 + p.x * .008 - p.y * .012;
        vec3 iris = .5 + .5 * cos(6.2831 * (f + vec3(.02, .36, .62)));
        o = mix(o, o * .82 + iris * .20, shineOn * (.16 + .62 * (1.0 - z)) * (grid > 0.0 ? .5 : 1.0));
    }
    o += pow(max(0.0, 1.0 - z), 2.5) * max(0.0, -glow + .25) * .22 * mix(c, vec3(1), .5);       // light bouncing off the bottom edge
    if (grid > 0.0) o = floor(o * 9.0 + .5) / 9.0;
    return o;
}
vec4 inHand(vec2 q, float id);
vec4 umbrella(vec2 q);
void behind(inout vec4 o, vec2 p);
void worn(inout vec4 o, vec2 p);
void hat(inout vec4 o, vec2 p);
void book(inout vec4 o, vec2 p);
void floats(inout vec4 o, vec2 p0, vec2 p);
void eye(inout vec4 o, vec2 p, vec2 c, float opened, float side) {
    vec2 g = looks.xy * vec2(3.8, 3.2), q = p - c - g;
    float f = faceSet.x, d;
    vec3 t = ink.rgb;
    if (f < .5) {
        float a = max(.12, opened);
        d = oval(q, vec2(8.3 + (1.0 - a) * 1.4, 10.6 * a));
        if (abs(faceSet.y) > .03) d = max(d, (-q.y - 11.5 + abs(faceSet.y) * 6.5 + faceSet.y * q.x * side * .55) * .88);   // the brow clips the top of the eye
        paints(o, t, lid(d));
        if (a > .45) {
            paints(o, vec3(1), lid(max(length(q - vec2(-2.6, -4.0 * a)) - 3.1, d + .8)) * .96);
            paints(o, vec3(1), lid(length(q - vec2(2.7, 4.2 * a)) - 1.4) * .55);
        }
    } else if (f < 1.5) paints(o, t, lid(arco((q - vec2(0, 3.5)) * vec2(1, -1), 8.0, 1.85, 2.0)));
    else if (f < 2.5) paints(o, t, lid(arco(q - vec2(0, -3.5), 7.8, 1.85, 1.9)));
    else if (f < 3.5) {
        q = turns(faceSet.w * side) * q; float r = length(q), an = atan(q.y, q.x) / (2.0 * PI), v = 3.9;
        float e = abs(fract(r / v - an) - .5) * v;
        paints(o, t, lid(max(1.15 - e, r - 9.4)) );
    } else if (f < 4.5) { q.x *= side; d = min(stick(q, vec2(-5, -5.5), vec2(5, 0), 1.9), stick(q, vec2(5, 0), vec2(-5, 5.5), 1.9)); paints(o, t, lid(d)); }
}
void lips(inout vec4 o, vec2 p) {
    vec2 q = p - vec2(looks.x * 5.0, mouth.w + looks.y * 3.0);
    float w = mouth.z, u = clamp(q.x / w, -1.0, 1.0), c = 1.0 - u * u;
    float middle = mouth.x * c * w * .46, y = q.y - middle, opens = mouth.y * sqrt(c) * w * 1.15;
    float line = length(vec2(max(abs(q.x) - w, 0.0), y > opens ? y - opens : min(y, 0.0))) - 1.55;
    float inside = lid(line);
    paints(o, ink.rgb, inside);
    if (mouth.y > .12) paints(o, vec3(.98, .47, .47), lid(max(line + 2.0, opens * .52 - y)) * inside);      // the tongue
}
void main() {
    vec2 p0 = zone.xy + qt_TexCoord0 * zone.zw;
    AA = stride * 1.15; J = inverse(mat2(dFdx(p0), dFdy(p0)));
    if (grid > 0.0) { p0 = (floor(p0 / grid) + .5) * grid; AA = .02; }
    vec4 o = vec4(0);
    vec3 base = color.rgb;
    // ground shadow
    if (outside.w > .01) {
        float s = oval(p0 - vec2(pose.x, 52), vec2(46.0 + pose.w * 30.0, 6.5) * (1.0 + min(0.0, pose.y) * .004));
        float a = grid > 0.0 ? step(s, 0.0) * .22 : smoothstep(5.0, -7.0, s) * .30;
        paints(o, vec3(.02, .06, .10), a * outside.w);
    }
    vec2 p = toBody(p0);
    behind(o, p);
    float d;
    if (outside.z > .02) {
        d = paws(p0);
        if (d < AA) { vec2 n = normalize(vec2(paws(p0 + vec2(1.2, 0)), paws(p0 + vec2(0, 1.2))) - d + 1e-5); paints(o, models(base * vec3(.84, .76, .80), d, n, 5.0, p), lid(d)); }
    }
    d = trunk(p);
    if (d < AA) {
        vec2 n = normalize(vec2(trunk(p + vec2(3, 0)), trunk(p + vec2(0, 3))) - d + 1e-5);
        paints(o, models(base, d, n, 21.0, p), lid(d));
    }
    // light belly and blush
    float den = lid(d);
    float light = step(.72, dot(base, vec3(.33)));
    paints(o, mix(vec3(1.0, .93, .86), base, .42), smoothstep(6.0, -10.0, oval(p - vec2(looks.x * 2.0, 33), vec2(27, 13))) * .55 * den * (grid > 0.0 ? 0.0 : 1.0));
    if (faceSet.z > .01) {
        vec2 g = looks.xy * vec2(4, 2);
        float m = min(oval(p - g - vec2(-27, 5), vec2(7.5, 5)), oval(p - g - vec2(27, 5), vec2(7.5, 5)));
        paints(o, mix(vec3(1.0, .42, .46), vec3(1.0, .60, .64), light), (grid > 0.0 ? step(m, 0.0) : smoothstep(3.0, -3.0, m)) * .60 * faceSet.z * den);
    }
    hat(o, p);
    eye(o, p, eyes.xy, looks.z, 1.0); eye(o, p, eyes.zw, looks.w, -1.0);
    lips(o, p);
    worn(o, p);
    if (abs(hand.x - 9.0) < .5) book(o, p);
    // claws, in front with their shadow
    for (int i = 0; i < 2; i++) {
        float t = i == 0 ? outside.x : outside.y, l = i == 0 ? -1.0 : 1.0; vec4 g = i == 0 ? clawI : clawD;
        if (t < .04) continue;
        float thing = i == 0 ? hand.y : hand.x;
        if (thing > (i == 0 ? .5 : 1.5) && abs(thing - 9.0) > .5) { vec4 k = inHand(turns(i == 0 ? -hand.w : -hand.z) * (p - g.xy), thing); paints(o, k.rgb, k.a); }
        d = claw(p, g, t, l);
        if (grid <= 0.0) o.rgb = mix(o.rgb, o.rgb * .72, smoothstep(7.0, 0.0, claw(p - vec2(1, 3), g, t, l)) * .55 * step(trunk(p), 0.0));
        if (d < AA) { vec2 n = normalize(vec2(claw(p + vec2(3, 0), g, t, l), claw(p + vec2(0, 3), g, t, l)) - d + 1e-5); paints(o, models(mix(base, base * vec3(1.02, .93, .92), .8), d, n, 9.5 * t, p), lid(d)); }
    }
    floats(o, p0, p);
    if (sandCover.w > .5) o.a *= clamp((sandCover.x - p0.y) / AA + .5, 0.0, 1.0);      // anything underground is hidden
    fragColor = vec4(o.rgb * o.a, o.a) * qt_Opacity;
}

// ── what it wears or holds in a claw: each piece has height, which drives its light, shadow, and sheen ──
float chance(vec2 p) { return fract(sin(dot(p, vec2(127.1, 311.7))) * 43758.5453); }
float noise(vec2 p) { vec2 i = floor(p), f = fract(p); f = f * f * (3.0 - 2.0 * f); return mix(mix(chance(i), chance(i + vec2(1, 0)), f.x), mix(chance(i + vec2(0, 1)), chance(i + vec2(1)), f.x), f.y); }
float cone(vec2 p, vec3 a, vec3 b) { vec2 q = p - a.xy, s = b.xy - a.xy; float k = clamp(dot(q, s) / max(dot(s, s), .001), 0.0, 1.0); return length(q - s * k) - mix(a.z, b.z, k); }
// `d` silhouette, `r` thickness, `h` relief, `lustre` glossiness
void piece(inout vec4 o, vec3 c, float d, float r, float h, float lustre) {
    float t = clamp(-d / r, 0.0, 1.0), a = lid(d), height = r * sqrt(max(.0001, t * (2.0 - t))) * .92 + h;
    vec2 g = grid > 0.0 ? vec2(0) : vec2(dFdx(height), dFdy(height)) * J; g *= min(1.0, 2.2 / max(length(g), .001));
    vec3 n = normalize(vec3(-g, 1.0)), l = normalize(vec3(-.48, -.76, .68)); float f = dot(n, l); if (grid > 0.0) f = mix(.25, .85, t);
    o.rgb *= 1.0 - .38 * smoothstep(4.0, -.5, d) * (1.0 - a) * (grid > 0.0 ? 0.0 : 1.0);
    vec3 s = c * mix(vec3(.50, .36, .52), vec3(.74, .62, .74), smoothstep(-.7, .3, f)), k = mix(s, c, smoothstep(-.05, .58, f)); k = mix(k, mix(c, vec3(1.0, .96, .86), .32), smoothstep(.55, 1.0, f));
    k += vec3(1.0, .82, .64) * .11 * max(0.0, dot(n, normalize(vec3(.35, .9, .1)))); float v = max(0.0, reflect(-l, n).z); if (grid <= 0.0) k += vec3(1.0, .98, .94) * (pow(v, 20.0) * .5 + pow(v, 80.0) * .7) * lustre; else k = floor(k * 8.0 + .5) / 8.0;
    paints(o, k, a);
}
void glow(inout vec4 o, vec2 p, vec2 r, float a) { o.rgb = mix(o.rgb, vec3(1), smoothstep(1.0, .5, length(p / r)) * a * step(.01, o.a) * (grid > 0.0 ? .6 : 1.0)); }
vec4 umbrella(vec2 q) {     // eight taut fabric panels, ribs, and hooked handle
    vec4 o = vec4(0); vec3 wood = vec3(.62, .38, .24), blue = vec3(.12, .54, .58);
    piece(o, wood, min(stick(q, vec2(0, 12), vec2(0, -50), 1.7), max(abs(length(q - vec2(-5, 12)) - 5.0) - 1.9, 12.0 - q.y)), 1.8, 0.0, .5);
    vec2 c = q - vec2(0, -42); float W = 45.0, H = 33.0, u = clamp(c.x / W, -1.0, 1.0), k = sqrt(max(.02, 1.0 - pow(clamp(-c.y / H, 0.0, 1.0), 2.0))), m = (asin(clamp(c.x / (W * k), -1.0, 1.0)) / PI + .5) * 6.0, ripple = abs(sin((asin(u) / PI + .5) * 6.0 * PI)) * 4.5;
    piece(o, blue * vec3(.52, .46, .60), oval(c - vec2(0, -1), vec2(W - 2.0, 5.5)), 3.0, 0.0, 0.0);
    piece(o, mod(floor(m), 2.0) < .5 ? blue : vec3(.96, .90, .98), max(oval(c, vec2(W, H)), c.y - ripple + .5), 25.0, sqrt(max(0.0, 1.0 - pow(fract(m) * 2.0 - 1.0, 2.0))) * 3.4 * k, .25);
    piece(o, vec3(.96, .74, .36), cone(c, vec3(0, -34, 2.6), vec3(0, -39, 1.0)), 2.4, 0.0, .8);
    return o;
}
vec4 inHand(vec2 q, float id) {     // q: (0, 0) is the grip point; upward is negative y
    vec4 o = vec4(0); vec3 wood = vec3(.62, .38, .24), gold = vec3(.95, .72, .32), white = vec3(.99, .97, .92), blue = vec3(.12, .54, .58), dark = vec3(.22, .24, .34); float d;
    if (id < 2.5) {              // lupa
        piece(o, wood, cone(q, vec3(0, 12, 3.8), vec3(0, -4, 3.0)), 3.6, 0.0, .7); piece(o, gold, cone(q, vec3(0, -6, 2.6), vec3(0, -12, 2.0)), 2.4, 0.0, .9);
        vec2 c = q - vec2(0, -29); float r = length(c); paints(o, mix(vec3(.62, .86, .92), vec3(.93, 1.0, 1.0), smoothstep(12.0, -10.0, c.x + c.y)), lid(r - 13.0) * .52); glow(o, turns(.75) * (c - vec2(-4.5, -5)), vec2(6.5, 2.2), .95); glow(o, c - vec2(6, 6), vec2(2.4), .5); piece(o, gold, abs(r - 13.2) - 2.1, 2.1, 0.0, 1.0);
    } else if (id < 3.5) {       // steaming mug
        vec2 c = q - vec2(1, -21); float w = mix(12.0, 9.6, clamp((c.y + 10.0) / 20.0, 0.0, 1.0));
        piece(o, white, abs(oval(c - vec2(11.5, 0), vec2(6.6, 6.2))) - 1.9, 2.0, 0.0, .6); d = max(sheet(vec2(c.x * 11.0 / w, c.y), vec2(11, 11), 5.5), -9.5 - c.y); vec3 k = mix(white, blue, smoothstep(.6, -.4, abs(c.y - 2.0 - c.x * c.x * .012) - 3.2)); piece(o, k, d, 9.0, 0.0, .8);
        piece(o, white, oval(c - vec2(0, -9.5), vec2(12.4, 3.8)), 2.0, 0.0, .5); paints(o, vec3(.36, .20, .13), lid(oval(c - vec2(0, -9.3), vec2(10.4, 2.7)))); glow(o, c - vec2(-4, -9.8), vec2(3.4, .9), .5);
        for (int i = 0; i < 2; i++) { float s = float(i), y = -c.y - 12.0, a = clamp(y / 20.0, 0.0, 1.0), v = sin(y * .30 - raises.w * 2.6 + s * 2.4) * (1.5 + 3.0 * a); paints(o, vec3(1), smoothstep(3.6 + 2.0 * a, .2, abs(c.x + 3.6 - 7.2 * s - v)) * smoothstep(0.0, .15, a) * (1.0 - a) * .55); }
    } else if (id < 4.5) {       // leather suitcase, with straps and a sticker
        vec2 c = q - vec2(0, 16); vec3 leather = mix(vec3(.66, .38, .22), vec3(.80, .50, .30), noise(c * .35)); piece(o, wood * .7, max(abs(sheet(c - vec2(0, -14), vec2(7, 6), 4.5)) - 1.7, c.y + 9.0), 1.8, 0.0, .6); d = sheet(c, vec2(20, 13.5), 5.5); piece(o, leather, d, 6.0, (noise(c * .8) - .5) * .5 - smoothstep(1.0, 0.0, abs(c.y + 3.0)) * 1.0, .35);
        piece(o, vec3(.46, .25, .16), max(abs(abs(c.x) - 11.5) - 2.1, d + .2), 2.0, 0.0, .4); piece(o, gold, sheet(vec2(abs(c.x) - 11.5, c.y + 3.0), vec2(2.8, 2.0), .8), 1.4, 0.0, 1.0); piece(o, leather * .78, max(d + .3, 9.0 - abs(c.x) * .55 - abs(c.y) * .62 + 8.4), 2.0, 0.0, .5);
        vec2 e = turns(.25) * (c - vec2(1, 4)); float a = atan(e.x, -e.y); paints(o, white, lid(length(e) - 5.6)); paints(o, vec3(.95, .40, .34), lid((length(e) - 3.2 - 1.2 * cos(a * 5.0)) * .8));
    } else if (id < 5.5) {       // mando
        vec2 c = q - vec2(0, -19), a = vec2(abs(c.x), c.y); d = une(oval(c, vec2(16, 8.4)), cone(a, vec3(11, 1, 6.6), vec3(15.5, 8.5, 4.4)), 6.0); piece(o, dark * 1.25, d, 7.0, 0.0, .5); vec2 e = c - vec2(-8.5, -1.2); piece(o, vec3(.86, .88, .92), min(sheet(e, vec2(4.4, 1.5), .5), sheet(e, vec2(1.5, 4.4), .5)), 1.4, 0.0, .4);
        piece(o, vec3(1.0, .42, .38), length(c - vec2(11.0, -2.0)) - 2.1, 2.1, 0.0, 1.0); piece(o, vec3(.34, .84, .72), length(c - vec2(6.6, 1.2)) - 2.1, 2.1, 0.0, 1.0); piece(o, vec3(1.0, .80, .36), length(c - vec2(6.8, -4.0)) - 1.6, 1.6, 0.0, 1.0); for (int i = 0; i < 2; i++) { vec2 s = c - vec2(i == 0 ? -4.0 : 3.4, 4.6); piece(o, dark * .8, length(s) - 2.7, 2.0, smoothstep(2.4, 1.2, length(s)) * -1.0, .5); }
    } else if (id < 6.5) {       // despertador
        vec2 c = q - vec2(1, -22); c.x += sin(raises.w * 60.0) * .7; vec3 r = vec3(.95, .40, .34), laton = vec3(.96, .74, .36); vec2 a = vec2(abs(c.x), c.y); piece(o, laton * .85, cone(a, vec3(7, 10, 2.4), vec3(11, 17, 1.7)), 2.2, 0.0, .7); piece(o, laton * .8, min(stick(c, vec2(0, -14), vec2(0, -21), 1.0), cone(c, vec3(-3, -21, 1.8), vec3(3, -21, 1.8))), 1.6, 0.0, .8);
        vec2 b = turns(-.72) * (a - vec2(10, -13)); piece(o, laton, max(oval(b, vec2(8, 7.4)), b.y - 1.6), 6.0, 0.0, 1.0); piece(o, r, length(c) - 15.4, 6.0, 0.0, .8); piece(o, laton, abs(length(c) - 11.6) - 1.2, 1.3, 0.0, .9); paints(o, white, lid(length(c) - 10.6)); float an = atan(c.x, c.y) / PI * 6.0; paints(o, vec3(.40, .36, .40), lid(max(abs(fract(an + .5) - .5) * 5.0 - .6, abs(length(c) - 8.6) - 1.0)));
        paints(o, vec3(.16, .14, .22), lid(min(cone(c, vec3(0, 0, 1.4), vec3(0, -7, .7)), cone(c, vec3(0, 0, 1.4), vec3(4.8, 2.2, .8))))); glow(o, turns(.6) * (c - vec2(-4, -6)), vec2(5, 1.7), .7);
    } else if (id < 7.5) {       // fabric banner
        piece(o, wood, stick(q, vec2(0, 13), vec2(0, -46), 1.9), 1.9, (noise(q * vec2(1.4, .2)) - .5) * .5, .3); vec2 c = q - vec2(0, -33); c.y += sin(c.x * .16 + 1.0) * 1.6; d = sheet(c, vec2(25, 14), 2.5); piece(o, white, d, 2.4, sin(c.x * .16 + 1.0) * 3.4 + sin(c.x * .42 + c.y * .1) * .5, 0.0); vec2 e = vec2(abs(c.x), c.y + 1.0); float cor = une(length(e - vec2(4.2, -2.4)) - 4.7, cone(e, vec3(3.0, -1, 4.6), vec3(0, 8, .8)), 2.0); piece(o, vec3(.95, .36, .34), cor, 4.0, 0.0, .5);
    } else if (id > 9.5) {       // bottle with its letter
        vec2 c = q - vec2(0, -22); d = une(sheet(c, vec2(10, 14.5), 7.0), sheet(c - vec2(0, -20), vec2(3.6, 8), 1.6), 7.0); piece(o, vec3(.76, .54, .36), cone(c, vec3(0, -28, 2.5), vec3(0, -31, 3.0)), 2.6, (noise(c * 1.6) - .5) * .8, .1); float v = o.a; piece(o, vec3(.34, .74, .64), d, 9.0, 0.0, .9); o.a = max(v, lid(d) * .86);
        vec2 r = turns(.18) * (c - vec2(0, 2)); piece(o, vec3(.99, .93, .80), max(sheet(r, vec2(4.6, 10), 1.6), -99.0), 4.2, 0.0, 0.0); paints(o, vec3(.74, .62, .50), lid(oval(r - vec2(0, -9.4), vec2(3.0, 1.1)))); piece(o, vec3(.94, .36, .32), sheet(r - vec2(0, 1), vec2(4.9, 1.5), .5), 1.5, 0.0, .3); paints(o, vec3(.34, .74, .64), lid(d) * .20); glow(o, c - vec2(-6.4, -1), vec2(1.7, 9), .85); glow(o, c - vec2(6.6, 6), vec2(1.2, 4), .45); glow(o, c - vec2(-1.9, -20), vec2(1.0, 5), .7);
    } else {                     // globo
        float m = sin(raises.w * 1.6) * 3.0; vec2 c = q - vec2(m, -66); float thread = abs(q.x - sin(q.y * .07) * 2.4 - m * clamp(-q.y / 50.0, 0.0, 1.0)); paints(o, vec3(.60, .58, .64), lid(max(thread - .7, max(q.y - 2.0, -46.0 - q.y)))); vec3 r = vec3(1.0, .42, .38);
        piece(o, r * .9, max(abs(c.x) - 1.4 - max(0.0, c.y - 18.5) * .9, max(17.5 - c.y, c.y - 22.0)), 1.6, 0.0, .3); piece(o, r, une(oval(c, vec2(16.5, 18.5)), cone(c, vec3(0, 8, 9.0), vec3(0, 18, 1.6)), 5.0), 17.0, 0.0, .9); glow(o, turns(.55) * (c - vec2(-6.5, -8)), vec2(3.0, 6), .75); if (grid <= 0.0) o.rgb += r * .16 * smoothstep(-4.0, 16.0, c.y + c.x * .4) * lid(oval(c, vec2(15, 17)));
    }
    return o;
}
// What stays behind the body
void behind(inout vec4 o, vec2 p) {
    if (carries.w > .5) { float d = max(abs(oval(p - vec2(0, -4), vec2(47, 50))) - 3.0, p.y); piece(o, vec3(.24, .26, .36), d, 3.0, 0.0, .8); }       // headphone band passes behind the eyes
    if (outside.y > .04 && hand.x > .5 && hand.x < 1.5) { vec4 k = umbrella(turns(-hand.z) * (p - clawD.xy)); paints(o, k.rgb, k.a); }
}
float furry(vec2 p, float d) { float a = atan(p.y, p.x); return d + sin(a * 13.0) * .5 + sin(a * 29.0 + 1.0) * .35; }
// On the head: centered, resting on the forehead, tucked between the eyes which stay in front
void hat(inout vec4 o, vec2 p) {
    if (carries.x < .5) return;
    vec3 red = vec3(.88, .19, .22), white = vec3(1.0, .98, .95); vec4 before = o; float d;
    vec2 axis = eyes.zw - eyes.xy, q = turns(-atan(axis.y, max(axis.x, 1.0))) * (p - (eyes.xy + eyes.zw) * .5); q.y -= 1.0; float ala = q.y + q.x * q.x * .0062;     // the rim hugs the head
    if (carries.x < 1.5) {
        d = une(cone(q, vec3(0, -6, 21.0), vec3(3, -27, 11.5)), cone(q, vec3(3, -27, 11.0), vec3(19, -36, 6.0)), 10.0); d = une(d, cone(q, vec3(19, -36, 6.0), vec3(31, -27, 3.4)), 6.0); d = max(d, ala - 4.0);
        piece(o, red, d, 13.0, (sin(q.x * .20 + q.y * .30) * .8 + sin(q.x * .10 - q.y * .42 + 1.0) * .6) * smoothstep(-6.0, -20.0, q.y), .05);
        vec2 e = q - vec2(33, -22); piece(o, white, furry(e, length(e) - 7.0), 6.4, (noise(e * 1.0) - .5) * 1.3, 0.0); piece(o, white, sheet(vec2(q.x, ala - 3.0), vec2(26, 6.2), 5.8) + (noise(q * .8) - .5) * 1.4, 5.6, (noise(q * .95) - .5) * 1.4, 0.0);
    } else if (carries.x < 2.5) {
        vec3 l = vec3(.46, .38, .78), c = vec3(.92, .86, 1.0); d = max(oval(q - vec2(0, 1), vec2(23.5, 32)), ala - 3.0); float k = sqrt(max(.05, 1.0 - pow(clamp(-q.y / 32.0, 0.0, 1.0), 2.0))), s = q.x / k; float strip = q.y + 17.0 + q.x * q.x * .006;
        piece(o, mix(l, c, max(smoothstep(1.9, 1.2, abs(strip - 1.0)), smoothstep(1.1, .6, abs(strip + 4.2)) * .8)), d, 17.0, abs(sin(s * .52)) * 1.5 + sin(q.y * 1.2 + abs(sin(s * .52)) * 2.0) * .35, 0.0);
        vec2 e = q - vec2(0, -35); piece(o, c, furry(e, length(e) - 8.2), 7.4, (noise(e * .9) - .5) * 1.6, 0.0); piece(o, vec3(.72, .63, .93), sheet(vec2(q.x, ala - 1.5), vec2(25.0, 6.4), 4.6), 5.6, abs(sin(q.x * .66)) * 1.3, 0.0);
    } else {
        piece(o, vec3(.34, .52, .26), une(cone(q, vec3(0, -26, 4.2), vec3(3, -37, 2.8)), cone(q, vec3(3, -37, 2.8), vec3(9, -39, 2.3)), 2.0), 3.2, sin(q.y * .9) * .4, .2);
        d = une(une(oval(vec2(abs(q.x) - 11.5, q.y + 11.0), vec2(13.5, 16.5)), oval(q - vec2(0, -11), vec2(13, 18)), 2.5), 1e3, 1.0); piece(o, vec3(1.0, .54, .16), d, 13.0, abs(cos(q.x * .29)) * 3.0, .35); glow(o, turns(.4) * (q - vec2(-11, -19)), vec2(3.0, 6), .35);
    }
    float m = min(length(p - eyes.xy), length(p - eyes.zw)) - 14.4; m = max(m, trunk(p)); float changes = step(.01, distance(o, before));     // eyes, in front with their shadow
    o.rgb *= 1.0 - .34 * smoothstep(5.0, 0.0, m) * changes * (grid > 0.0 ? 0.0 : 1.0); o = mix(o, before, lid(m));
}
void worn(inout vec4 o, vec2 p) {
    vec3 red = vec3(.88, .19, .22), white = vec3(1.0, .98, .95), dark = vec3(.16, .17, .25), blue = vec3(.12, .54, .58);
    vec2 g = looks.xy * vec2(1.5, 1);
    if (carries.z > .5) {       // knitted scarf: one wrap, loose end, and fringes
        vec2 q = turns(.14) * (p - vec2(20, 36)); float b = sin(q.y * 1.5 + abs(fract(q.x * .28) - .5) * 5.0) * .2; for (int i = 0; i < 4; i++) { float s = float(i) * 3.4 - 5.1; piece(o, i % 2 == 0 ? blue : white, cone(q, vec3(s, 10, 1.3), vec3(s + .5, 15.5, 1.0)), 1.2, 0.0, 0.0); }
        piece(o, mix(blue, white, smoothstep(.4, .6, abs(fract(q.y / 9.0) - .5) * 2.0)), sheet(q, vec2(6.8, 11), 2.6), 4.5, b, 0.0); vec2 r = vec2(p.x, p.y - 25.0 + p.x * p.x * .0045); float d = sheet(r, vec2(44, 6.6), 6.0); piece(o, mix(blue, white, smoothstep(.4, .6, abs(fract(p.x / 18.0 + .25) - .5) * 2.0)), d, 6.4, sin(r.x * 1.3 + abs(fract(r.y * .28) - .5) * 5.0) * .22 + sin(r.y * .8 + r.x * .05) * .5, 0.0); piece(o, blue, une(oval(p - vec2(19, 27), vec2(8.5, 7)), 99.0, 1.0), 6.0, sin((p.x - p.y) * 1.1) * .4, 0.0);
    }
    if (carries.w > .5) {       // headphones: cup and cushion
        vec2 q = vec2(abs(p.x) - 45.5, p.y - 2.0); piece(o, vec3(.24, .26, .36), sheet(q + vec2(4.6, 0), vec2(4.0, 13), 3.8), 3.6, 0.0, .3); piece(o, vec3(1.0, .46, .40), sheet(q - vec2(1, 0), vec2(6.4, 11.5), 6.0), 6.0, 0.0, .8); piece(o, vec3(1.0, .80, .74), sheet(q - vec2(2.4, 0), vec2(2.6, 6), 2.5), 2.2, 0.0, .6);
    }
    if (carries.y > 1.5) {      // reading glasses
        float a = length(p - eyes.xy - g) - 12.6, b = length(p - eyes.zw - g) - 12.6, l = min(a, b), bridge = max(abs(length((p - (eyes.xy + eyes.zw) * .5 - g - vec2(0, 3)) * vec2(.8, 1.0)) - 6.0) - 1.4, max(-l, p.y - (eyes.y + eyes.w) * .5 - g.y));
        paints(o, vec3(1), lid(l) * .16); vec2 q = p - (a < b ? eyes.xy : eyes.zw) - g; paints(o, vec3(1), lid(max(l + 2.4, abs(q.x + q.y * .7 + 8.0) - 1.2)) * .55); piece(o, vec3(.95, .72, .32), min(abs(l) - 1.7, bridge), 1.7, 0.0, .9);
    } else if (carries.y > .5) { // sunglasses
        vec2 u = p - eyes.xy - g, v = p - eyes.zw - g; float a = une(sheet(u, vec2(12.6, 9.6), 6.5), oval(u - vec2(-1, 2), vec2(11.4, 10.6)), 3.0), b = une(sheet(v, vec2(12.6, 9.6), 6.5), oval(v - vec2(1, 2), vec2(11.4, 10.6)), 3.0), l = min(a, b);
        piece(o, dark, min(l - 1.3, stick(p, eyes.xy + g + vec2(9, -4), eyes.zw + g + vec2(-9, -4), 2.0)), 2.2, 0.0, .8); vec2 q = a < b ? u : v; paints(o, mix(vec3(.10, .20, .32), vec3(.98, .56, .42), smoothstep(-6.0, 12.0, q.y)), lid(l + 1.2)); glow(o, turns(-.55) * (q - vec2(-4.5, -4)), vec2(6.5, 2.0), .75); glow(o, turns(-.55) * (q - vec2(-1.0, .2)), vec2(5, 1.0), .45);
    }
}
void book(inout vec4 o, vec2 p) {     // open and facing away: it sees the pages
    vec2 c = p - vec2(0, 25); float x = abs(c.x), y = c.y - x * .13 + x * x * .0012, t = raises.x; vec3 covers = vec3(.12, .50, .55), sheets = vec3(1.0, .96, .86), gold = vec3(.98, .78, .38);
    piece(o, sheets, sheet(vec2(x - 13.4, y + 2.6 + sin(x * .12) * 1.0), vec2(13.4, 13.4), 1.6), 3.0, sin((y + 2.6) * 3.0) * .25, 0.0);
    if (t > .01 && t < .99) { vec2 a = vec2(0, -12), b = a + vec2(cos(t * PI) * 23.0, -4.0 - sin(t * PI) * 15.0), m = mix(a, b, .5) + vec2(0, -3.5) ; piece(o, sheets, min(stick(c, a, m, 1.5), stick(c, m, b, 1.3)), 1.5, 0.0, 0.0); }
    float d = sheet(vec2(x - 14.8, y - .6), vec2(14.8, 13.4), 2.8); piece(o, covers, d, 3.4, (noise(c * .9) - .5) * .5 - smoothstep(1.4, 0.0, abs(x - 3.6)) * 1.2, .25); float m = abs(sheet(vec2(x - 16.6, y - .6), vec2(9.4, 9.2), 2.0)) - .7; piece(o, gold, max(m, d + 1.0), .8, 0.0, .8);
    vec2 e = vec2(c.x - 16.6, y + .4); float a = atan(e.x, -e.y); if (c.x > 0.0) piece(o, gold, (length(e) - 3.6 - 1.4 * cos(a * 5.0)) * .8, 1.6, 0.0, .8);
}
void floats(inout vec4 o, vec2 p0, vec2 p) {
    if (raises.z > .01) {       // sleep bubble
        float r = 4.0 + 9.0 * raises.z; vec2 q = p - eyes.zw - vec2(4.0 + r * .8, 9.0 - r * .4); float d = length(q) - r;
        paints(o, vec3(.78, .93, 1.0), lid(d) * .50); paints(o, vec3(1), lid(abs(d + .8) - .8) * .8); paints(o, vec3(1), lid(length(q + r * .38) - r * .18) * .95);
    }
}
