// The hands and the fingerprint of Settings › Accounts: nacre glass, with a light that follows the pointer.
// params: 0 ink rgb, dark · 1 accent rgb, side (1 right, -1 left, 0 the fingerprint alone) · 2 light xy, light on, touches ·
//         3 known: index middle ring little · 4 under the pointer, the same · 5 thumb known, thumb under the pointer, which one learns (0 thumb … 4 little, -1 none), how much
//         6 went wrong
const TAU: f32 = 6.2831853;

struct Hit { d: f32, tip: f32, along: f32, id: i32 }

fn pick(v: vec4<f32>, i: i32) -> f32 { return select(select(select(v.w, v.z, i == 3), v.y, i == 2), v.x, i == 1); }
fn known(i: i32) -> f32 { return select(pick(u_rune.params[3], i), u_rune.params[5].x, i == 0); }
fn over(i: i32) -> f32 { return select(pick(u_rune.params[4], i), u_rune.params[5].y, i == 0); }

fn meet(a: f32, b: f32, k: f32) -> f32 {
    let h = max(k - abs(a - b), 0.0) / k;
    return min(a, b) - h * h * k * 0.25;
}
/// A bone that is thinner at its end: how far it is, and how far along.
fn bone(p: vec2<f32>, a: vec2<f32>, b: vec2<f32>, ra: f32, rb: f32) -> vec2<f32> {
    let ab = b - a;
    let t = clamp(dot(p - a, ab) / dot(ab, ab), 0.0, 1.0);
    return vec2<f32>(length(p - a - ab * t) - mix(ra, rb, t), t);
}
fn tip_of(i: i32) -> vec2<f32> {
    var all = array<vec2<f32>, 5>(vec2<f32>(38.0, 108.0), vec2<f32>(66.0, 48.0), vec2<f32>(98.0, 30.0), vec2<f32>(132.0, 44.0), vec2<f32>(163.0, 74.0));
    return all[i];
}
fn knuckle(i: i32) -> vec2<f32> {
    var all = array<vec2<f32>, 5>(vec2<f32>(63.0, 144.0), vec2<f32>(75.5, 92.0), vec2<f32>(100.5, 80.0), vec2<f32>(128.0, 89.0), vec2<f32>(153.0, 108.0));
    return all[i];
}
fn root(i: i32) -> vec2<f32> {
    var all = array<vec2<f32>, 5>(vec2<f32>(92.0, 176.0), vec2<f32>(84.0, 136.0), vec2<f32>(103.0, 130.0), vec2<f32>(122.0, 134.0), vec2<f32>(138.0, 146.0));
    return all[i];
}
/// The whole hand: the fingers melt into the palm, never one into another.
fn hand(p: vec2<f32>) -> Hit {
    var thin = array<f32, 5>(12.2, 11.4, 11.8, 11.4, 10.0);
    var out = Hit(1e5, 0.0, 0.0, 0);
    for (var i = 0; i < 5; i++) {
        let r = thin[i] + over(i) * 1.1;
        let end = tip_of(i);
        let far = bone(p, knuckle(i), end, r + 1.3, r);
        let near = bone(p, root(i), knuckle(i), r + 2.0, r + 1.3);
        let d = meet(far.x, near.x, 1.5);
        if (d < out.d) { out = Hit(d, length(p - end), select(near.y * 0.5, 0.5 + far.y * 0.5, far.x < near.x), i); }
    }
    let a = bone(p, vec2<f32>(94.0, 146.0), vec2<f32>(101.0, 186.0), 20.0, 21.0).x;
    let b = bone(p, vec2<f32>(127.0, 150.0), vec2<f32>(121.0, 186.0), 22.0, 21.0).x;
    let c = bone(p, vec2<f32>(110.0, 180.0), vec2<f32>(110.0, 240.0), 28.0, 25.0).x;
    out.d = meet(out.d, meet(meet(a, b, 16.0), c, 22.0), 9.0);
    return out;
}

/// The ridges of a fingertip: arches around a core a little above the middle, that lengthen downwards and here and there break. `p` from -1 to 1; `px`, a pixel.
fn ridges(p: vec2<f32>, many: f32, px: f32) -> vec2<f32> {
    var q = p + vec2<f32>(0.0, 0.14);
    q += 0.045 * vec2<f32>(sin(q.y * 6.0 + 0.8), sin(q.x * 5.0 + q.y * 2.0));
    let r = length(vec2<f32>(q.x * (1.12 - 0.2 * max(q.y, 0.0)), q.y * select(1.0, 0.64, q.y > 0.0)));
    let f = r * many;
    let ring = floor(f + 0.5);
    let edge = abs(f - ring) - 0.24;
    let aa = max(many * px * 0.6, 0.02);
    var line = 1.0 - smoothstep(-aa, aa, edge);
    let turn = atan2(q.y, q.x) + ring * 2.399;
    let gap = abs(fract(turn / TAU) - 0.5) * r * 6.0;
    line *= mix(1.0, smoothstep(0.10, 0.10 + px * 3.0, gap), step(1.5, ring));
    return vec2<f32>(line, r);
}
fn nacre(k: f32) -> vec3<f32> { 
    // Peach, lilac and lagoon, as the background of the windows
    let k3 = fract(k) * 3.0;
    let a = vec3<f32>(1.0, 0.80, 0.69);
    let b = vec3<f32>(0.80, 0.76, 1.0);
    let c = vec3<f32>(0.62, 0.90, 0.88);
    let s = smoothstep(0.0, 1.0, fract(k3));
    return select(select(mix(c, a, s), mix(b, c, s), k3 < 2.0), mix(a, b, s), k3 < 1.0);
 }

/// `top` over `under`, both with their alpha in.
fn lay(top: vec3<f32>, a: f32, under: vec4<f32>) -> vec4<f32> { return vec4<f32>(top * a, a) + under * (1.0 - a); }

fn draw_hand(at: vec2<f32>) -> vec4<f32> {
    let ink = u_rune.params[0].xyz;
    let dark = u_rune.params[0].w;
    let own = u_rune.params[1].xyz;
    let light = u_rune.params[2].xy;
    let lit = u_rune.params[2].z;
    var p = at * vec2<f32>(190.0, 214.0);
    let px = 190.0 / u_rune.pixel_size.x;
    let away = p - light;
    if (u_rune.params[1].w < 0.0) { p.x = 190.0 - p.x; }

    let h = hand(p);
    let fade = 1.0 - smoothstep(172.0, 211.0, p.y);
    let cover = (1.0 - smoothstep(-px, px, h.d)) * fade;
    var out = vec4<f32>(0.0);
    // Its shadow, which falls a little below
    out = lay(vec3<f32>(0.0, 0.03, 0.05), (1.0 - smoothstep(-6.0, 11.0, h.d + 2.0 - 0.02 * p.y)) * fade * mix(0.09, 0.3, dark) * (1.0 - cover), out);
    let near = exp(-dot(away, away) / 3000.0) * lit;
    if (cover > 0.0) {
        let e = 0.8;
        let g = vec2<f32>(hand(p + vec2<f32>(e, 0.0)).d - hand(p - vec2<f32>(e, 0.0)).d, hand(p + vec2<f32>(0.0, e)).d - hand(p - vec2<f32>(0.0, e)).d) / (2.0 * e);
        let edge = 1.0 - clamp(-h.d / 11.0, 0.0, 1.0);
        let rim = pow(edge, 2.6);
        let up = clamp(dot(g, normalize(vec2<f32>(-0.5, -0.86))), -1.0, 1.0);
        let shine = nacre(p.y / 190.0 + p.x / 320.0 + g.x * 0.18 * edge + near * 0.35);
        // Glass, with more body where it bends
        let glass = mix(mix(vec3<f32>(1.0), ink, 0.05), mix(vec3<f32>(0.16), ink, 0.14), dark);
        var c = mix(glass, shine, mix(0.38, 0.12, dark) + 0.5 * rim);
        c += (up * rim * 0.22 + near * 0.13) * mix(1.0, 0.8, dark);
        c = mix(c, mix(vec3<f32>(0.35, 0.42, 0.5), vec3<f32>(0.0), dark), max(-up, 0.0) * rim * 0.3);
        var a = mix(0.62, 0.55, dark) + 0.3 * rim + near * 0.12;
        // The known ones have the color inside, from the tip down
        let id = h.id;
        let busy = 1.0 - step(0.5, abs(f32(id) - u_rune.params[5].z));
        let glow = max(known(id), max(over(id) * 0.4, busy * (0.35 + 0.65 * u_rune.params[5].w)));
        let down = smoothstep(0.3, 1.0, h.along) * glow;
        c = mix(c, own + 0.1 * up * rim, down * 0.86);
        a = mix(a, 0.95, down);
        // The line around it
        let line = smoothstep(-1.5 - px, -0.6, h.d);
        c = mix(c, mix(mix(ink, own, glow), vec3<f32>(1.0), max(up, 0.0) * 0.6 * dark), line * mix(0.3, 0.42, dark));
        // The ridges
        let end = tip_of(id);
        let dir = normalize(end - knuckle(id));
        let q = vec2<f32>(dot(p - end, vec2<f32>(-dir.y, dir.x)), -dot(p - end, dir)) / 9.6;
        let r = ridges(q, 3.6, px / 9.0);
        let seen = r.x * (1.0 - smoothstep(0.82, 1.02, length(q)));
        let bright = mix(ink, vec3<f32>(1.0), clamp(down * 1.6, 0.0, 1.0));
        c = mix(c, bright, seen * mix(0.42 + 0.4 * near, 0.92, clamp(glow * 1.5, 0.0, 1.0)));
        out = lay(clamp(c, vec3<f32>(0.0), vec3<f32>(1.0)), clamp(a, 0.0, 1.0) * cover, out);
    }
    // While one learns, a circle opens around its tip with each touch
    let who = i32(u_rune.params[5].z);
    if (who >= 0) {
        let gone = fract(u_rune.params[2].w);
        let far = length(p - tip_of(who));
        let wave = (1.0 - smoothstep(0.0, 1.6, abs(far - 11.0 - gone * 17.0))) * (1.0 - gone) * step(0.001, gone);
        out = lay(own, wave * 0.8, out);
    }
    return out;
}

fn turn_at(p: vec2<f32>, m: vec2<f32>) -> f32 { return atan2(p.y - m.y, p.x - m.x) / TAU; }
/// Which ridge, counted from the core. Around each of the points a ridge begins or ends, as in a real finger.
fn ridge(p: vec2<f32>, many: f32) -> f32 {
    var q = p + vec2<f32>(0.02, 0.12);
    q += 0.035 * vec2<f32>(sin(q.y * 5.0 + 0.8) + 0.5 * sin(q.y * 11.0 + q.x * 4.0), sin(q.x * 4.5 + q.y * 2.0));
    let low = smoothstep(-0.1, 0.9, q.y);
    let r = length(vec2<f32>(q.x * mix(1.22, 0.92, low), q.y * mix(1.0, 0.70, low)));
    var f = r * many + turn_at(q, vec2<f32>(0.0));
    f += turn_at(p, vec2<f32>(0.34, -0.42)) - turn_at(p, vec2<f32>(-0.40, -0.30));
    f += turn_at(p, vec2<f32>(-0.30, 0.34)) - turn_at(p, vec2<f32>(0.42, 0.22));
    f += turn_at(p, vec2<f32>(0.12, 0.62)) - turn_at(p, vec2<f32>(-0.10, -0.66));
    return f;
}
/// The colors of nacre; `deep`, to be read on something light.
fn pearl(k: f32, deep: f32) -> vec3<f32> {
    let k3 = fract(k) * 3.0;
    let s = smoothstep(0.0, 1.0, fract(k3));
    let a = mix(vec3<f32>(1.0, 0.78, 0.66), vec3<f32>(0.88, 0.33, 0.20), deep);
    let b = mix(vec3<f32>(0.80, 0.74, 1.0), vec3<f32>(0.42, 0.32, 0.80), deep);
    let c = mix(vec3<f32>(0.58, 0.92, 0.89), vec3<f32>(0.03, 0.47, 0.48), deep);
    return select(select(mix(c, a, s), mix(b, c, s), k3 < 2.0), mix(a, b, s), k3 < 1.0);
}

/// The fingerprint alone, in relief inside a drop of glass: it is known from the core outwards.
/// The same drawing as in components/Nakar/Parts/shaders/print.frag.
fn draw_print(at: vec2<f32>) -> vec4<f32> {
    let ink = u_rune.params[0].xyz;
    let dark = u_rune.params[0].w;
    let wrong = u_rune.params[6].x;
    let hue = mix(u_rune.params[1].xyz, vec3<f32>(0.80, 0.18, 0.17), wrong);
    let much = u_rune.params[5].w;
    let lit = u_rune.params[2].z;
    let busy = step(0.0, u_rune.params[5].z);
    let gone = fract(u_rune.params[2].w);
    let side = u_rune.pixel_size.x;
    let rest = 0.3 + 0.55 * (1.0 - busy) * (1.0 - step(0.001, much));
    let p = (at * 2.0 - 1.0) * 1.24;
    let px = 2.48 / side;
    let r = length(p);
    let to = u_rune.params[2].xy * 2.48 - 1.24;
    let away = p - to;
    let near = exp(-dot(away, away) * 3.0) * lit;
    let wave = exp(-pow(abs(r - gone * 1.25) * 6.0, 2.0)) * (1.0 - gone) * step(0.001, gone);
    // A light goes down it while a finger is waited for
    let beam = busy * exp(-pow(abs(p.y - (fract(u_rune.time * 0.42) * 2.8 - 1.4)) * 4.5, 2.0));

    // Its own light around it, and its shadow
    var o = lay(vec3<f32>(0.02, 0.06, 0.10), exp(-max(length(p - vec2<f32>(0.0, 0.07)) - 0.97, 0.0) * 13.0) * mix(0.13, 0.0, dark), vec4<f32>(0.0));
    o = lay(mix(pearl(turn_at(p, vec2<f32>(0.0)) + 0.1, 0.25), hue, max(much, wrong)), exp(-max(r - 1.0, 0.0) * mix(11.0, 9.0, dark)) * (0.20 + 0.28 * much + 0.25 * wave) * (1.0 - smoothstep(1.12, 1.24, r)), o);

    // The drop: thicker in the middle
    let inside = 1.0 - smoothstep(1.0 - px, 1.0 + px, r);
    let z = sqrt(max(1.0 - r * r, 0.0));
    let n = normalize(vec3<f32>(p * 0.9, z + 0.25));
    let sun = normalize(vec3<f32>(mix(vec2<f32>(-0.45, -0.75), to - p * 0.2, lit * 0.6), 0.75));
    let rim = pow(1.0 - z, 2.2);
    let glass = mix(vec3<f32>(0.985, 0.99, 1.0), vec3<f32>(0.085, 0.09, 0.105), dark);
    var c = mix(glass, pearl(p.x * 0.22 + p.y * 0.34 + near * 0.25 + 0.05, 0.0), mix(0.34, 0.10, dark) + rim * mix(0.55, 0.42, dark));
    c = mix(c, hue, much * mix(0.10, 0.16, dark) * (1.0 - rim) + beam * 0.12);
    c *= 1.0 - max(dot(n.xy, vec2<f32>(0.4, 0.8)), 0.0) * mix(0.10, 0.25, dark);

    // The ridges, in relief
    let many = select(11.0, 8.5, side < 110.0);
    let q = (p - normalize(p + 1e-4) * wave * 0.045 - away * near * 0.06) / vec2<f32>(0.70, 0.84);
    let f = ridge(q, many);
    let s = sin(TAU * f);
    let slope = vec2<f32>(sin(TAU * ridge(q + vec2<f32>(0.012, 0.0), many)) - s, sin(TAU * ridge(q + vec2<f32>(0.0, 0.012), many)) - s);
    let aa = clamp(many * px * 2.6, 0.10, 0.9);
    let line = smoothstep(-aa, aa, s + 0.10);
    let far = length(q);
    let mask = 1.0 - smoothstep(0.90, 1.02, far + 0.03 * sin(f * 9.0));
    let reach = (1.0 - smoothstep(much * 1.25 - 0.16, much * 1.25 + 0.0001, far + 0.02)) * step(0.0001, much);
    let front = reach * (1.0 - reach) * 4.0 * (1.0 - step(0.999, much));
    let own = mix(ink, pearl(p.y * 0.42 - p.x * 0.25 + 0.02 * f + near * 0.3, 1.0 - dark), mix(0.62, 0.70, dark));
    var body = mix(own, hue, clamp(reach + wrong, 0.0, 1.0));
    let shine = clamp(dot(slope, sun.xy) * 0.9, -1.0, 1.0);
    body += vec3<f32>(max(shine, 0.0) * mix(0.26, 0.34, dark) + near * 0.16 + (beam + front) * mix(0.35, 0.5, dark) - max(-shine, 0.0) * 0.14);
    let under = smoothstep(-aa, aa, sin(TAU * (f - 0.10)) + 0.10) * mask * (1.0 - line);
    c *= 1.0 - under * mix(0.07, 0.35, dark) * rest;
    c = mix(c, clamp(body, vec3<f32>(0.0), vec3<f32>(1.0)), line * mask * clamp(rest + reach + wave + beam + near * 0.35, 0.0, 1.0));

    // What shines on the glass
    let top = 1.0 - smoothstep(0.0, 0.62, length((p - vec2<f32>(-0.16, -0.66)) / vec2<f32>(1.15, 0.50)));
    c += top * mix(0.30, 0.10, dark) + pow(max(dot(n, sun), 0.0), 60.0) * mix(0.35, 0.30, dark) + near * 0.05;
    c = mix(c, vec3<f32>(1.0), smoothstep(0.93, 0.985, r) * max(dot(p, vec2<f32>(-0.45, -0.89)), 0.0) * mix(0.75, 0.38, dark));
    o = lay(clamp(c, vec3<f32>(0.0), vec3<f32>(1.0)), inside * mix(0.94, 0.90, dark), o);

    // How much, around it
    let turn = fract(atan2(p.x, -p.y) / TAU + 1.0);
    let band = 1.0 - smoothstep(0.020, 0.020 + px * 1.5, abs(r - 1.0));
    o = lay(ink, band * mix(0.07, 0.14, dark), o);
    return lay(hue, band * select(1.0 - smoothstep(much - 0.004, much + 0.004, turn), 1.0, much >= 0.999) * step(0.001, much), o);
}

@fragment
fn fs_main(in: RuneShaderIn) -> @location(0) vec4<f32> {
    if (u_rune.params[1].w == 0.0) { return draw_print(in.uv); }
    return draw_hand(in.uv);
}
