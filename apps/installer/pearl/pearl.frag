#version 440
// The scene of the installer: the deep water behind, and a pearl that becomes whatever is being chosen. The globe (`land`), a disk shared by
// two (`split`), a signal (`ring`), a search (`scan`), and a bubble that fills up (`grow`). Each one goes from 0 to 1, so any of them can turn into
// another. Pearl.qml moves the numbers; world.png says which time zone each point of land belongs to (map/make.py).
layout(location = 0) in vec2 qt_TexCoord0;
layout(location = 0) out vec4 fragColor;
layout(std140, binding = 0) uniform buf {
    mat4 qt_Matrix;
    float qt_Opacity;
    float time;
    float radius;
    float land;
    float split;
    float cut;          // where the border of the disk is, from 0 to 1
    float ring;
    float joined;       // with internet, the signal is green
    float scan;
    float grow;
    float level;        // how full
    float swell;        // how high the waves are
    float dim;          // as a horizon, behind what matters
    float arc;          // a ring around it, and how much of it is drawn
    float amount;
    float tinted;
    float zone;         // the chosen one, as world.png numbers it
    float since;        // seconds since it was chosen
    vec2 extent;
    vec2 center;
    vec2 spin;          // which longitude and latitude are in front, in radians
    vec2 pin;
    vec2 pointer;       // from -0.5 to 0.5
    vec4 touch;         // where it was touched, and how many seconds ago
    vec4 tint;
};
layout(binding = 1) uniform sampler2D world;

float fall(float w, float x) { return 1.0 - smoothstep(0.0, w, x); }
float hash(vec2 p) { return fract(sin(dot(p, vec2(41.3, 289.1))) * 43758.5); }
float noise(vec2 p) {
    vec2 i = floor(p), f = fract(p);
    f = f * f * (3.0 - 2.0 * f);
    return mix(mix(hash(i), hash(i + vec2(1.0, 0.0)), f.x), mix(hash(i + vec2(0.0, 1.0)), hash(i + vec2(1.0, 1.0)), f.x), f.y);
}
float cloud(vec2 p) { return noise(p) * 0.55 + noise(p * 2.03 + 7.0) * 0.29 + noise(p * 4.1 + 3.0) * 0.16; }

void main() {
    vec2 x = qt_TexCoord0 * extent, u = qt_TexCoord0;
    // ── the water ──
    vec3 sea = mix(vec3(0.040, 0.178, 0.218), vec3(0.010, 0.062, 0.080), smoothstep(0.0, 1.0, u.y));
    sea += mix(vec3(0.02, 0.09, 0.10), vec3(0.09, 0.05, 0.12), cloud(u * 1.3 + 9.0)) * smoothstep(0.42, 0.85, cloud(vec2(u.x * 1.7 + u.y * 0.8 + time * 0.015, u.y * 1.5 - time * 0.01))) * 0.9;
    for (int j = 0; j < 2; j++) {
        float far = float(j), cell = 78.0 + far * 52.0;
        vec2 g = (vec2(x.x + sin(time * 0.25 + far * 2.0) * 9.0, x.y + time * (3.0 + 3.0 * far)) - pointer * (8.0 + far * 13.0)) / cell, id = floor(g);
        float q = hash(id + far * 17.0), b = length(fract(g) - 0.5 - (vec2(hash(id + 3.7), hash(id + 8.1)) - 0.5) * 0.66) * cell, size = 1.1 + q * 2.2;
        sea += vec3(0.70, 0.95, 0.96) * (fall(size, b) + 0.10 * fall(size * 5.0, b)) * step(0.66, q) * (0.13 + 0.08 * sin(time * 0.8 + q * 40.0));
    }

    vec2 p = (x - center) / radius;
    p.y = -p.y;
    float d = length(p), edge = 1.2 / radius, out_ = max(d - 1.0, 0.0) * radius / extent.y;
    sea += (vec3(1.0, 0.62, 0.50) * exp(-out_ * 7.0) * 0.20 + vec3(0.45, 0.75, 0.80) * exp(-out_ * 3.0) * 0.10) * step(1.0, d);
    if (ring > 0.002) for (int k = 0; k < 3; k++) {
        float q = fract(time * 0.22 + float(k) / 3.0);
        sea += mix(vec3(0.75, 0.9, 0.9), vec3(0.35, 1.0, 0.85), joined) * ring * (1.0 - q) * (1.0 - q) * fall(0.05, abs(d - (1.0 + q * 3.6))) * 0.42;
    }
    if (arc > 0.002) {
        float turn = fract(atan(p.x, p.y) / 6.28318), wide = max(0.019, 1.8 / radius), soft = 1.6 / radius, whole = step(0.985, amount), end = min(amount, 0.999) * 6.28318;
        float line = abs(d - 1.17), tips = min(length(p - vec2(0.0, 1.17)), length(p - 1.17 * vec2(sin(end), cos(end))));
        float drawn = max(whole, step(turn, amount)) > 0.5 ? line : tips;
        sea += arc * (1.0 - smoothstep(wide * 0.55 - soft, wide * 0.55 + soft, line)) * vec3(0.075, 0.12, 0.125);
        vec3 good = mix(vec3(1.0, 0.60, 0.48), mix(vec3(0.80, 0.72, 1.0), vec3(0.45, 0.90, 0.82), smoothstep(0.35, 1.0, amount)), smoothstep(0.1, 0.6, amount));
        sea = mix(sea, good, arc * (1.0 - smoothstep(wide - soft, wide + soft, drawn)) * smoothstep(0.0, 0.04, amount));
    }

    // ── the pearl ──
    vec3 color = sea;
    if (d < 1.0 + edge) {
        float z = sqrt(max(0.0, 1.0 - d * d)), side = 1.0 - z, rim = side * side * side;
        vec3 n = vec3(p, z), sun = normalize(vec3(-0.48 + pointer.x * 0.5, 0.62 - pointer.y * 0.4, 0.62));
        float light = max(dot(n, sun), 0.0), shine = pow(max(dot(reflect(-sun, n), vec3(0.0, 0.0, 1.0)), 0.0), 38.0);
        float w = cloud(vec2(n.x * 1.5 + time * 0.03, n.y * 1.9 - time * 0.02) + n.z * 0.6), a = w * 1.5 + side * 1.5 + n.y * 0.35 - n.x * 0.2;
        float one = 0.5 + 0.5 * sin(a * 4.2), two = 0.5 + 0.5 * sin(a * 4.2 + 2.2);
        vec3 nacre = mix(mix(vec3(1.0, 0.76, 0.64), vec3(0.80, 0.74, 1.0), one), vec3(0.60, 0.90, 0.86), two * 0.72);
        vec3 shade = mix(vec3(0.30, 0.36, 0.46), vec3(0.99, 0.975, 0.97), smoothstep(-0.05, 0.95, light * 0.8 + 0.2 * z));
        vec3 pearl = mix(vec3(0.995, 0.96, 0.935), nacre, 0.30 + 0.50 * smoothstep(0.08, 0.85, side)) * shade * (1.0 - 0.5 * dim) + nacre * rim * 0.35 + shine * 0.32 * (1.0 - dim);
        pearl = mix(pearl, mix(tint.rgb, vec3(1.0), one * 0.22) * shade + nacre * rim * 0.35 + shine * 0.55, tinted);
        vec3 s = pearl;
        if (land > 0.002) {
            float sy = sin(spin.y), cy = cos(spin.y), sx = sin(spin.x), cx = cos(spin.x), up = n.y * cy + n.z * sy, near = -n.y * sy + n.z * cy;
            float lat = asin(clamp(up, -1.0, 1.0)), lon = spin.x + atan(n.x, near);
            vec3 q = vec3(0.035, 0.155, 0.19) * (0.55 + 0.75 * light) + vec3(0.35, 0.75, 0.8) * rim * 0.5 + shine * 0.12;
            vec2 g = vec2(fract(lon / 6.28318 + 0.5) * 180.0, (80.0 - degrees(lat)) * 0.5);
            if (g.y > 0.0 && g.y < 69.0) {
                vec2 id = floor(g), f = g - id - 0.5;
                vec3 t = floor(texture(world, (id + 0.5) / vec2(180.0, 69.0)).rgb * 255.0 + 0.5);
                float number = t.r * 256.0 + t.g, thin = cos(lat);
                if (number > 0.5) {
                    float mine = 1.0 - step(0.5, abs(number - zone)), size = min(mix(0.31, 0.40, mine), thin * 0.44), soft = 14.0 / radius;
                    float dot_ = 1.0 - smoothstep(size - soft, size + soft, length(vec2(f.x * thin, f.y)));
                    vec3 rainbow = 0.5 + 0.5 * cos(6.2831 * (w * 1.25 + n.y * 0.30 + n.x * 0.18 + side * 0.6 + vec3(0.0, 0.33, 0.67)));
                    q = mix(q, mix(mix(vec3(0.80, 0.93, 0.92), rainbow, 0.35) * (0.45 + 0.65 * light), vec3(1.0, 0.47, 0.33) * (0.75 + 0.35 * light), mine), dot_ * (0.35 + 0.65 * z));
                }
            }
            vec3 here = vec3(n.x * cx + near * sx, up, near * cx - n.x * sx), there = vec3(cos(pin.y) * sin(pin.x), sin(pin.y), cos(pin.y) * cos(pin.x));
            float away = 2.0 * asin(min(1.0, length(here - there) * 0.5)), spot = 7.0 / radius, soft = 1.0 / radius;
            q += vec3(1.0, 0.5, 0.36) * fall(0.05, abs(away - since * 0.62)) * exp(-since * 2.1) * 1.3;
            q = mix(q, vec3(1.0), 1.0 - smoothstep(spot - soft, spot + soft, away));
            q = mix(q, vec3(1.0, 0.42, 0.28), 1.0 - smoothstep(spot * 0.62 - soft, spot * 0.62 + soft, away));
            s = mix(s, q, land);
        }
        if (split > 0.002) {
            float at = (p.x + 1.0) * 0.5 + 0.010 * sin(p.y * 8.0 + time * 1.7) + 0.006 * sin(p.y * 17.0 - time * 2.3);
            vec3 c = mix(vec3(0.306, 0.651, 0.863), vec3(1.0, 0.478, 0.345), smoothstep(cut - edge * 0.6, cut + edge * 0.6, at));
            vec3 q = mix(c, min(c * 1.25 + 0.12, vec3(1.0)), one * 0.45) * shade + nacre * rim * 0.3 + shine * 0.5;
            s = mix(s, q + fall(0.010, abs(at - cut)) * step(0.004, cut) * vec3(1.0, 0.95, 0.9) * 0.85, split);
        }
        if (grow > 0.002) {
            float at = level * 2.1 - 1.05 + swell * (0.034 * sin(p.x * 5.0 + time * 2.0) + 0.012 * sin(p.x * 12.0 - time * 3.1));
            vec3 glass = mix(sea, vec3(0.09, 0.27, 0.32), 0.55) * (0.7 + 0.5 * light) + vec3(0.5, 0.85, 0.9) * rim * 0.38 + shine * 0.25;
            vec3 q = mix(pearl, glass, smoothstep(at - edge, at + edge, p.y));
            s = mix(s, q + vec3(1.0, 0.95, 0.9) * (fall(0.02, abs(p.y - at)) * 0.6 + fall(0.12, max(0.0, at - p.y)) * step(p.y, at) * 0.10), grow);
        }
        s += mix(nacre, vec3(1.0), 0.4) * fall(0.05, abs(length(p - touch.xy) - touch.z * 0.85)) * exp(-touch.z * 3.4) * 0.55;
        s += vec3(0.5, 1.0, 0.9) * scan * fall(0.22, abs(p.y - sin(time * 2.6))) * 0.55;
        color = mix(sea, s, 1.0 - smoothstep(1.0 - edge, 1.0 + edge, d));
    }
    color += (hash(gl_FragCoord.xy) - 0.5) / 255.0;      // without it, the dark water shows steps
    fragColor = vec4(color, 1.0) * qt_Opacity;
}
