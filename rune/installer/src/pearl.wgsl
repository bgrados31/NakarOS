// NakarOS Installer "La Perla" GPU scene (ported 1:1 from apps/installer/pearl/pearl.frag).
// Deep ocean water + luminous mother-of-pearl sphere that morphs into:
//   - Dot-matrix 3D globe with highlighted time zone (`land`)
//   - Blue / coral split disk (`split`, `cut`)
//   - Pulsing Wi-Fi signal rings (`ring`, `joined`)
//   - Hardware scan sweep (`scan`)
//   - Rising liquid installation wave (`grow`, `level`, `swell`)
//   - Password strength halo (`arc`, `amount`)
//   - User-tinted portrait pearl (`tinted`, `tint`)
//
// Uniform layout:
//   params[0]: extent.x, extent.y, center.x, center.y
//   params[1]: radius, land, split, cut
//   params[2]: ring, joined, scan, grow
//   params[3]: level, swell, dim, arc
//   params[4]: amount, tinted, zone, since
//   params[5]: spin.x, spin.y, pin.x, pin.y
//   params[6]: pointer.x, pointer.y, base_time, live_clock
//   params[7]: touch.x, touch.y, touch.z, 0.0
//   params[8]: tint.r, tint.g, tint.b, 1.0

fn fall(w: f32, x: f32) -> f32 {
    return 1.0 - smoothstep(0.0, w, x);
}

fn hash2(p: vec2<f32>) -> f32 {
    return fract(sin(dot(p, vec2<f32>(41.3, 289.1))) * 43758.5);
}

fn noise2(p: vec2<f32>) -> f32 {
    let i = floor(p);
    var f = fract(p);
    f = f * f * (3.0 - 2.0 * f);
    return mix(
        mix(hash2(i), hash2(i + vec2<f32>(1.0, 0.0)), f.x),
        mix(hash2(i + vec2<f32>(0.0, 1.0)), hash2(i + vec2<f32>(1.0, 1.0)), f.x),
        f.y
    );
}

fn cloud(p: vec2<f32>) -> f32 {
    return noise2(p) * 0.55 + noise2(p * 2.03 + 7.0) * 0.29 + noise2(p * 4.1 + 3.0) * 0.16;
}

@fragment
fn fs_main(in: RuneShaderIn) -> @location(0) vec4<f32> {
    let p0 = u_rune.params[0];
    let p1 = u_rune.params[1];
    let p2 = u_rune.params[2];
    let p3 = u_rune.params[3];
    let p4 = u_rune.params[4];
    let p5 = u_rune.params[5];
    let p6 = u_rune.params[6];
    let touch = u_rune.params[7];
    let tint = u_rune.params[8];

    let extent = max(p0.xy, vec2<f32>(1.0));
    let center = p0.zw;
    let radius = max(p1.x, 1.0);
    let land = p1.y;
    let split = p1.z;
    let cut = p1.w;
    let ring = p2.x;
    let joined = p2.y;
    let scan = p2.z;
    let grow = p2.w;
    let level = p3.x;
    let swell = p3.y;
    let dim = p3.z;
    let arc = p3.w;
    let amount = p4.x;
    let tinted = p4.y;
    let zone = p4.z;
    let since = p4.w;
    let spin = p5.xy;
    let pin = p5.zw;
    let pointer = p6.xy;
    let time = p6.z + select(0.0, u_rune.time, p6.w > 0.5);

    let u = in.uv;
    let x = u * extent;

    // ── the deep water ──
    var sea = mix(vec3<f32>(0.040, 0.178, 0.218), vec3<f32>(0.010, 0.062, 0.080), smoothstep(0.0, 1.0, u.y));
    sea = sea + mix(vec3<f32>(0.02, 0.09, 0.10), vec3<f32>(0.09, 0.05, 0.12), cloud(u * 1.3 + 9.0))
        * smoothstep(0.42, 0.85, cloud(vec2<f32>(u.x * 1.7 + u.y * 0.8 + time * 0.015, u.y * 1.5 - time * 0.01))) * 0.9;

    for (var j: i32 = 0; j < 2; j = j + 1) {
        let far = f32(j);
        let cell = 78.0 + far * 52.0;
        let g = (vec2<f32>(x.x + sin(time * 0.25 + far * 2.0) * 9.0, x.y + time * (3.0 + 3.0 * far)) - pointer * (8.0 + far * 13.0)) / cell;
        let id = floor(g);
        let q = hash2(id + far * 17.0);
        let b = length(fract(g) - 0.5 - (vec2<f32>(hash2(id + 3.7), hash2(id + 8.1)) - 0.5) * 0.66) * cell;
        let sz = 1.1 + q * 2.2;
        sea = sea + vec3<f32>(0.70, 0.95, 0.96) * (fall(sz, b) + 0.10 * fall(sz * 5.0, b)) * step(0.66, q) * (0.13 + 0.08 * sin(time * 0.8 + q * 40.0));
    }

    var p = (x - center) / radius;
    p.y = -p.y;
    let d = length(p);
    let edge = 1.2 / radius;
    let out_ = max(d - 1.0, 0.0) * radius / extent.y;
    sea = sea + (vec3<f32>(1.0, 0.62, 0.50) * exp(-out_ * 7.0) * 0.20 + vec3<f32>(0.45, 0.75, 0.80) * exp(-out_ * 3.0) * 0.10) * step(1.0, d);

    if (ring > 0.002) {
        for (var k: i32 = 0; k < 3; k = k + 1) {
            let q = fract(time * 0.22 + f32(k) / 3.0);
            sea = sea + mix(vec3<f32>(0.75, 0.9, 0.9), vec3<f32>(0.35, 1.0, 0.85), joined)
                * ring * (1.0 - q) * (1.0 - q) * fall(0.05, abs(d - (1.0 + q * 3.6))) * 0.42;
        }
    }

    if (arc > 0.002) {
        let turn = fract(atan2(p.x, p.y) / 6.28318);
        let wide = max(0.019, 1.8 / radius);
        let soft = 1.6 / radius;
        let whole = step(0.985, amount);
        let end_a = min(amount, 0.999) * 6.28318;
        let line_d = abs(d - 1.17);
        let tips = min(length(p - vec2<f32>(0.0, 1.17)), length(p - 1.17 * vec2<f32>(sin(end_a), cos(end_a))));
        let drawn = select(tips, line_d, max(whole, step(turn, amount)) > 0.5);
        sea = sea + arc * (1.0 - smoothstep(wide * 0.55 - soft, wide * 0.55 + soft, line_d)) * vec3<f32>(0.075, 0.12, 0.125);
        let good = mix(
            vec3<f32>(1.0, 0.60, 0.48),
            mix(vec3<f32>(0.80, 0.72, 1.0), vec3<f32>(0.45, 0.90, 0.82), smoothstep(0.35, 1.0, amount)),
            smoothstep(0.1, 0.6, amount)
        );
        sea = mix(sea, good, arc * (1.0 - smoothstep(wide - soft, wide + soft, drawn)) * smoothstep(0.0, 0.04, amount));
    }

    // ── the pearl ──
    var color = sea;
    if (d < 1.0 + edge) {
        let z = sqrt(max(0.0, 1.0 - d * d));
        let side = 1.0 - z;
        let rim = side * side * side;
        let n = vec3<f32>(p, z);
        let sun = normalize(vec3<f32>(-0.48 + pointer.x * 0.5, 0.62 - pointer.y * 0.4, 0.62));
        let light = max(dot(n, sun), 0.0);
        let shine = pow(max(dot(reflect(-sun, n), vec3<f32>(0.0, 0.0, 1.0)), 0.0), 38.0);
        let w = cloud(vec2<f32>(n.x * 1.5 + time * 0.03, n.y * 1.9 - time * 0.02) + n.z * 0.6);
        let a = w * 1.5 + side * 1.5 + n.y * 0.35 - n.x * 0.2;
        let one = 0.5 + 0.5 * sin(a * 4.2);
        let two = 0.5 + 0.5 * sin(a * 4.2 + 2.2);
        let nacre = mix(mix(vec3<f32>(1.0, 0.76, 0.64), vec3<f32>(0.80, 0.74, 1.0), one), vec3<f32>(0.60, 0.90, 0.86), two * 0.72);
        let shade = mix(vec3<f32>(0.30, 0.36, 0.46), vec3<f32>(0.99, 0.975, 0.97), smoothstep(-0.05, 0.95, light * 0.8 + 0.2 * z));
        var pearl = mix(vec3<f32>(0.995, 0.96, 0.935), nacre, 0.30 + 0.50 * smoothstep(0.08, 0.85, side)) * shade * (1.0 - 0.5 * dim)
            + nacre * rim * 0.35 + shine * 0.32 * (1.0 - dim);
        pearl = mix(pearl, mix(tint.rgb, vec3<f32>(1.0), one * 0.22) * shade + nacre * rim * 0.35 + shine * 0.55, tinted);
        var s = pearl;

        if (land > 0.002) {
            let sy = sin(spin.y);
            let cy = cos(spin.y);
            let sx = sin(spin.x);
            let cx = cos(spin.x);
            let up = n.y * cy + n.z * sy;
            let near = -n.y * sy + n.z * cy;
            let lat = asin(clamp(up, -1.0, 1.0));
            let lon = spin.x + atan2(n.x, near);
            var q = vec3<f32>(0.035, 0.155, 0.19) * (0.55 + 0.75 * light) + vec3<f32>(0.35, 0.75, 0.8) * rim * 0.5 + shine * 0.12;
            let g = vec2<f32>(fract(lon / 6.28318 + 0.5) * 180.0, (80.0 - degrees(lat)) * 0.5);
            if (g.y > 0.0 && g.y < 69.0) {
                let id = floor(g);
                let f = g - id - 0.5;
                let tex = floor(rune_tex0_srgb((id + 0.5) / vec2<f32>(180.0, 69.0)).rgb * 255.0 + 0.5);
                let number = tex.r * 256.0 + tex.g;
                let thin = cos(lat);
                if (number > 0.5) {
                    let mine = 1.0 - step(0.5, abs(number - zone));
                    let sz = min(mix(0.31, 0.40, mine), thin * 0.44);
                    let soft = 14.0 / radius;
                    let dot_ = 1.0 - smoothstep(sz - soft, sz + soft, length(vec2<f32>(f.x * thin, f.y)));
                    let rainbow = 0.5 + 0.5 * cos(6.2831 * (w * 1.25 + n.y * 0.30 + n.x * 0.18 + side * 0.6 + vec3<f32>(0.0, 0.33, 0.67)));
                    q = mix(q, mix(mix(vec3<f32>(0.80, 0.93, 0.92), rainbow, 0.35) * (0.45 + 0.65 * light), vec3<f32>(1.0, 0.47, 0.33) * (0.75 + 0.35 * light), mine), dot_ * (0.35 + 0.65 * z));
                }
            }
            let here = vec3<f32>(n.x * cx + near * sx, up, near * cx - n.x * sx);
            let there = vec3<f32>(cos(pin.y) * sin(pin.x), sin(pin.y), cos(pin.y) * cos(pin.x));
            let away = 2.0 * asin(min(1.0, length(here - there) * 0.5));
            let spot = 7.0 / radius;
            let soft = 1.0 / radius;
            q = q + vec3<f32>(1.0, 0.5, 0.36) * fall(0.05, abs(away - since * 0.62)) * exp(-since * 2.1) * 1.3;
            q = mix(q, vec3<f32>(1.0), 1.0 - smoothstep(spot - soft, spot + soft, away));
            q = mix(q, vec3<f32>(1.0, 0.42, 0.28), 1.0 - smoothstep(spot * 0.62 - soft, spot * 0.62 + soft, away));
            s = mix(s, q, land);
        }

        if (split > 0.002) {
            let at = (p.x + 1.0) * 0.5 + 0.010 * sin(p.y * 8.0 + time * 1.7) + 0.006 * sin(p.y * 17.0 - time * 2.3);
            let c = mix(vec3<f32>(0.306, 0.651, 0.863), vec3<f32>(1.0, 0.478, 0.345), smoothstep(cut - edge * 0.6, cut + edge * 0.6, at));
            let q = mix(c, min(c * 1.25 + 0.12, vec3<f32>(1.0)), one * 0.45) * shade + nacre * rim * 0.3 + shine * 0.5;
            s = mix(s, q + fall(0.010, abs(at - cut)) * step(0.004, cut) * vec3<f32>(1.0, 0.95, 0.9) * 0.85, split);
        }

        if (grow > 0.002) {
            let at = level * 2.1 - 1.05 + swell * (0.034 * sin(p.x * 5.0 + time * 2.0) + 0.012 * sin(p.x * 12.0 - time * 3.1));
            let glass = mix(sea, vec3<f32>(0.09, 0.27, 0.32), 0.55) * (0.7 + 0.5 * light) + vec3<f32>(0.5, 0.85, 0.9) * rim * 0.38 + shine * 0.25;
            let q = mix(pearl, glass, smoothstep(at - edge, at + edge, p.y));
            s = mix(s, q + vec3<f32>(1.0, 0.95, 0.9) * (fall(0.02, abs(p.y - at)) * 0.6 + fall(0.12, max(0.0, at - p.y)) * step(p.y, at) * 0.10), grow);
        }

        s = s + mix(nacre, vec3<f32>(1.0), 0.4) * fall(0.05, abs(length(p - touch.xy) - touch.z * 0.85)) * exp(-touch.z * 3.4) * 0.55;
        s = s + vec3<f32>(0.5, 1.0, 0.9) * scan * fall(0.22, abs(p.y - sin(time * 2.6))) * 0.55;
        color = mix(sea, s, 1.0 - smoothstep(1.0 - edge, 1.0 + edge, d));
    }

    color = color + (hash2(in.pos.xy) - 0.5) / 255.0;
    return rune_from_srgb(vec4<f32>(clamp(color, vec3<f32>(0.0), vec3<f32>(1.0)), 1.0));
}
