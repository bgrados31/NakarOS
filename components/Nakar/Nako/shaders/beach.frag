#version 440
// Background for Nako's beach: sky, sun or moon, sea, and sand, day and night. `t` moves the water; if unchanged, drawn once.
layout(location = 0) in vec2 qt_TexCoord0;
layout(location = 0) out vec4 fragColor;
layout(std140, binding = 0) uniform buf {
    mat4 qt_Matrix;
    float qt_Opacity;
    float t;
    float nightfall;       // 0 by day, 1 at night
    float clouds;       // 0 despejado, 1 cubierto
    float radio;       // corner radius, in pixels
    float grid;        // pixels per block; 0 for smooth
    vec2 flank;         // size in pixels
    float density;    // screen pixels per pixel
};
float chance(vec2 p) { return fract(sin(dot(p, vec2(127.1, 311.7))) * 43758.5453); }
float noise(vec2 p) { vec2 i = floor(p), f = fract(p); f = f * f * (3.0 - 2.0 * f); return mix(mix(chance(i), chance(i + vec2(1, 0)), f.x), mix(chance(i + vec2(0, 1)), chance(i + vec2(1)), f.x), f.y); }
float cloud(vec2 p) { return noise(p) * .6 + noise(p * 2.1 + 4.0) * .4; }
float ball(vec2 p, float r) { return length(p) - r; }
float dune(vec2 s) { return noise(s * .55) * .75 + (.5 + .5 * sin(s.y * 3.4 + noise(s * vec2(.9, .35)) * 6.5)) * .16 * smoothstep(.35, .65, noise(s * .22 + 5.0)); }
void main() {
    vec2 px = qt_TexCoord0 * flank; if (grid > 0.0) px = (floor(px / grid) + .5) * grid;
    vec2 u = px / flank; float a = flank.x / flank.y, x = u.x * a, AA = 1.2 / (flank.y * density); if (grid > 0.0) AA = .0005;
    // cielo
    float h = clamp(u.y / .44, 0.0, 1.0);
    vec3 day = mix(vec3(.45, .78, .93), vec3(.93, .96, .92), h), nit = mix(vec3(.05, .08, .20), vec3(.20, .24, .42), h), c = mix(day, nit, nightfall);
    vec2 heavenly = vec2(a * .80, .17); float d = length(vec2(x, u.y) - heavenly);
    c += mix(vec3(1.0, .88, .60) * .34, vec3(.55, .62, .85) * .22, nightfall) * exp(-d * 5.0) * (1.0 - .6 * clouds);
    vec3 disk = mix(vec3(1.0, .93, .68), vec3(.96, .95, .88), nightfall); float r = mix(.075, .060, nightfall), k = clamp(.5 - (d - r) / AA, 0.0, 1.0); k *= 1.0 - nightfall * clamp(.5 - (length(vec2(x, u.y) - heavenly - vec2(.028, -.012)) - r * .92) / AA, 0.0, 1.0);
    c = mix(c, disk, k);
    if (nightfall > .01) { vec2 g = vec2(x, u.y) * 22.0, i = floor(g); float s = chance(i); if (s > .80) { vec2 o = vec2(chance(i + 3.1), chance(i + 7.7)) * .6 + .2; float e = length(fract(g) - o); c += vec3(.9, .92, 1.0) * smoothstep(.09 * s, .0, e) * nightfall * (1.0 - h) * (1.0 - clouds) * (.6 + .4 * sin(t * 1.3 + s * 40.0)); } }
    // clouds: cotton balls lit on top and shaded underneath
    for (int i = 0; i < 3; i++) {
        float f = float(i); vec2 m = vec2(mod(a * (.16 + .34 * f) + t * .004 * (1.0 + f * .4), a + .5) - .25, .11 + .085 * mod(f * 2.0, 3.0)), q = (vec2(x, u.y) - m) / (.95 + .3 * f), z = q; z += (vec2(cloud(q * 26.0 + f * 9.0), cloud(q * 26.0 + f * 9.0 + 5.0)) - .5) * .026;
        float n = min(min(ball(z, .046), ball(z - vec2(.058, .010), .035)), min(ball(z + vec2(.056, -.014), .032), min(ball(z - vec2(.100, .024), .020), ball(z + vec2(.096, -.026), .018)))); n = max(n, (z.y - .034 - .006 * cloud(q * 18.0)) * .9);
        float glow = clamp(.62 - q.y * 9.0 + (cloud(q * 34.0 + f) - .5) * .55 + n * 6.0, 0.0, 1.0); vec3 light = mix(vec3(1.0, .995, .97), vec3(.44, .48, .68), nightfall), shadow = mix(vec3(.70, .81, .90), vec3(.17, .20, .36), nightfall);
        c = mix(c, mix(shadow, light, glow), smoothstep(.007, -.010, n) * (.90 + .1 * clouds));
    }
    c = mix(c, mix(vec3(.72, .79, .83), vec3(.12, .14, .24), nightfall), clouds * .45);
    // mar
    if (u.y > .42) {
        float y = (u.y - .42) / .20; vec3 far = mix(vec3(.18, .62, .74), vec3(.07, .14, .32), nightfall), near = mix(vec3(.46, .87, .84), vec3(.16, .32, .50), nightfall), m = mix(far, near, clamp(y, 0.0, 1.0));
        // ripples in perspective: thin and close far away, wide at the shore
        float distance = 1.0 / (y + .10); vec2 w = vec2((x - a * .5) * (2.2 + 9.0 * distance * .55), distance * 4.2 + t * .16); float o1 = noise(w * vec2(1.0, 2.6)), o2 = noise(w * vec2(2.1, 5.0) + 11.0 - t * .10), wave = o1 * .62 + o2 * .38;
        m *= .90 + .22 * wave; m += smoothstep(.62, .80, wave) * (.05 + .13 * y) * mix(vec3(1), vec3(.55, .66, 1.0), nightfall); m = mix(m, m * vec3(.74, .88, .94), smoothstep(.40, .22, wave) * .55); m = mix(m, mix(vec3(.80, .93, .93), vec3(.24, .28, .46), nightfall), exp(-y * 16.0) * .45);
        float refl = exp(-pow((x - heavenly.x) / (.035 + .13 * y), 2.0)); m += disk * refl * smoothstep(.50, .72, wave) * (.62 - .22 * nightfall) * (1.0 - .75 * clouds) + disk * refl * .10;
        c = mix(c, m, clamp(.5 + (u.y - .42) / AA, 0.0, 1.0));
    }
    // sand, with water washing in and out
    float shore = .600 + .018 * sin(x * 2.1 + .8) + .008 * sin(x * 5.3), va = .012 * sin(t * .7) + .006 * sin(x * 7.0 + t * .5), edge = shore + va;
    vec3 sandy = mix(mix(vec3(.985, .90, .73), vec3(.95, .83, .62), clamp((u.y - .6) / .4, 0.0, 1.0)), mix(vec3(.38, .37, .50), vec3(.29, .28, .41), clamp((u.y - .6) / .4, 0.0, 1.0)), nightfall);
    // low dunes and wind ripples, lit from the side
    float near = clamp((u.y - .6) / .4, 0.0, 1.0); vec2 s = vec2(x * 7.0, u.y * 30.0 / (1.0 + near * 1.1)); float d1 = dune(s), d2 = dune(s + vec2(.10, .22));
    sandy *= 1.0 + (d1 - d2) * .85; sandy *= .965 + .07 * noise(vec2(x * 2.4, u.y * 7.0)); sandy += (chance(floor(px * .8)) - .5) * .038 + step(.996, chance(floor(px * .45))) * .10;
    float wets = smoothstep(-.012, .020, u.y - shore - .036 - .008 * noise(vec2(x * 11.0, 3.0))); sandy = mix(mix(sandy * vec3(.80, .77, .74), c, .16), sandy, wets);     // wet sand reflects a little
    c = mix(c, sandy, clamp(.5 + (u.y - edge) / AA, 0.0, 1.0));
    float foam = abs(u.y - edge) - .0055 - .004 * noise(vec2(x * 30.0, t * .4)); c = mix(c, mix(vec3(1), vec3(.72, .80, .95), nightfall), clamp(.5 - foam / AA, 0.0, 1.0) * .92);
    // esquinas
    vec2 q = abs(qt_TexCoord0 * flank - flank * .5) - flank * .5 + radio; float e = min(max(q.x, q.y), 0.0) + length(max(q, 0.0)) - radio, f = clamp(.5 - e * density, 0.0, 1.0);
    fragColor = vec4(c * f, f) * qt_Opacity;
}
