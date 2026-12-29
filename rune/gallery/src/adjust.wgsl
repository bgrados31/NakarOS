// Live photo adjustments matching components/Nakar/Nacre/shaders/adjust.frag and rust/media/src/adjust.rs.
// Also applies turn, flip, straighten, and crop UV mapping directly on t_tex0 (no subtree capture clipping).
// params[0]: light, contrast, high, shade
// params[1]: sat, warm, tint, fade
// params[2]: vig, before, angle_rad, straighten_scale
// params[3]: cut (cx, cy, cw, ch)
// params[4]: turn (0..3), fh (0|1), fv (0|1), crop_mode (1=full canvas with veil, 0=cropped preview)
// params[5]: canvas_w, canvas_h, use_src (1=sample t_src for filter previews), 0

fn luma(c: vec3<f32>) -> f32 {
    return dot(c, vec3<f32>(0.2126, 0.7152, 0.0722));
}

@fragment
fn fs_main(in: RuneShaderIn) -> @location(0) vec4<f32> {
    let p0 = u_rune.params[0];
    let p1 = u_rune.params[1];
    let p2 = u_rune.params[2];
    let cut = u_rune.params[3];
    let p4 = u_rune.params[4];
    let p5 = u_rune.params[5];

    let light = p0.x;
    let contrast = p0.y;
    let high = p0.z;
    let shade = p0.w;
    let sat = p1.x;
    let warm = p1.y;
    let tint = p1.z;
    let fade = p1.w;
    let vig = p2.x;
    let before = p2.y;
    let angle = p2.z;
    let scale = max(p2.w, 1.0);
    let turn = i32(round(p4.x)) & 3i;
    let fh = p4.y > 0.5;
    let fv = p4.z > 0.5;
    let crop_mode = p4.w > 0.5;
    let canvas = max(p5.xy, vec2<f32>(1.0));

    let u = select(cut.xy + in.uv * cut.zw, in.uv, crop_mode);
    var q = (u - vec2<f32>(0.5)) * canvas;
    q = q / scale;
    let ca = cos(-angle);
    let sa = sin(-angle);
    q = vec2<f32>(q.x * ca - q.y * sa, q.x * sa + q.y * ca);
    if (fh) { q.x = -q.x; }
    if (fv) { q.y = -q.y; }
    let r = q / canvas + vec2<f32>(0.5);

    var src_uv = r;
    if (turn == 1) {
        src_uv = vec2<f32>(r.y, 1.0 - r.x);
    } else if (turn == 2) {
        src_uv = vec2<f32>(1.0 - r.x, 1.0 - r.y);
    } else if (turn == 3) {
        src_uv = vec2<f32>(1.0 - r.y, r.x);
    }

    var t: vec4<f32>;
    if (p5.z > 0.5) {
        t = rune_sample_srgb(in.uv);
    } else {
        t = rune_tex0_srgb(clamp(src_uv, vec2<f32>(0.0), vec2<f32>(1.0)));
    }
    var c = t.rgb;
    if (in.uv.x >= before) {
        c = c * exp2(light);
        c = c * vec3<f32>(1.0 + 0.22 * warm, 1.0 - 0.12 * tint, 1.0 - 0.22 * warm);
        let l = clamp(luma(c), 0.0, 1.0);
        c = c * (1.0 + 0.8 * shade * (1.0 - l) * (1.0 - l));
        c = c + vec3<f32>(0.35 * high * l * l);
        c = (c - vec3<f32>(0.5)) * (1.0 + 0.6 * contrast) + vec3<f32>(0.5);
        c = mix(vec3<f32>(luma(c)), c, 1.0 + sat);
        c = c * (1.0 - 0.25 * fade) + vec3<f32>(0.16 * fade);
        let vuv = (u - cut.xy) / max(cut.zw, vec2<f32>(0.0001));
        c = c * (1.0 - 0.75 * vig * smoothstep(0.35, 1.0, length(vuv - vec2<f32>(0.5)) * 1.41421356));
        c = clamp(c, vec3<f32>(0.0), vec3<f32>(1.0));
    }
    return rune_from_srgb(vec4<f32>(c, t.a));
}
