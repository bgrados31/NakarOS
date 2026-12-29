// Made by rune/nako/shader from components/Nakar/Nako/shaders/crab.frag. Do not edit.
struct buf {
    stride: f32,
    more: vec4<f32>,
    zone: vec4<f32>,
    color: vec4<f32>,
    air: vec4<f32>,
    pose: vec4<f32>,
    eyes: vec4<f32>,
    looks: vec4<f32>,
    faceSet: vec4<f32>,
    mouth: vec4<f32>,
    clawI: vec4<f32>,
    clawD: vec4<f32>,
    outside: vec4<f32>,
    feet1_: vec4<f32>,
    feet2_: vec4<f32>,
    feet3_: vec4<f32>,
    carries: vec4<f32>,
}

struct FragmentOutput {
    @location(0) fragColor: vec4<f32>,
}

const qt_Opacity: f32 = 1f;
const ink: vec4<f32> = vec4<f32>(0.13f, 0.07f, 0.1f, 1f);
const PI: f32 = 3.1415927f;

var<private> qt_TexCoord0_1: vec2<f32>;
var<private> fragColor: vec4<f32>;
var<private> global: buf;
var<private> AA: f32;
var<private> J: mat2x2<f32>;

fn turnback(a: vec2<f32>, b: vec2<f32>) -> mat2x2<f32> {
    var a_1: vec2<f32>;
    var b_1: vec2<f32>;
    var d: f32;

    a_1 = a;
    b_1 = b;
    let _e42 = a_1;
    let _e44 = b_1;
    let _e47 = a_1;
    let _e49 = b_1;
    d = ((_e42.x * _e44.y) - (_e47.y * _e49.x));
    let _e54 = b_1;
    let _e56 = a_1;
    let _e59 = b_1;
    let _e62 = a_1;
    let _e66 = mat2x2<f32>(vec2<f32>(_e54.y, -(_e56.y)), vec2<f32>(-(_e59.x), _e62.x));
    let _e67 = d;
    let _e68 = vec2(_e67);
    return mat2x2<f32>((_e66[0] / _e68), (_e66[1] / _e68));
}

fn turns(a_2: f32) -> mat2x2<f32> {
    var a_3: f32;
    var s: f32;
    var c: f32;

    a_3 = a_2;
    let _e43 = a_3;
    s = sin(_e43);
    let _e46 = a_3;
    c = cos(_e46);
    let _e49 = c;
    let _e50 = s;
    let _e52 = s;
    let _e53 = c;
    return mat2x2<f32>(vec2<f32>(_e49, -(_e50)), vec2<f32>(_e52, _e53));
}

fn une(a_4: f32, b_2: f32, k: f32) -> f32 {
    var a_5: f32;
    var b_3: f32;
    var k_1: f32;
    var h: f32;

    a_5 = a_4;
    b_3 = b_2;
    k_1 = k;
    let _e47 = k_1;
    let _e48 = a_5;
    let _e49 = b_3;
    let _e55 = k_1;
    h = (max((_e47 - abs((_e48 - _e49))), 0f) / _e55);
    let _e58 = a_5;
    let _e59 = b_3;
    let _e61 = h;
    let _e62 = h;
    let _e64 = k_1;
    return (min(_e58, _e59) - (((_e61 * _e62) * _e64) * 0.25f));
}

fn subtracts(a_6: f32, b_4: f32, k_2: f32) -> f32 {
    var a_7: f32;
    var b_5: f32;
    var k_3: f32;

    a_7 = a_6;
    b_5 = b_4;
    k_3 = k_2;
    let _e47 = a_7;
    let _e49 = b_5;
    let _e50 = k_3;
    let _e51 = une(-(_e47), _e49, _e50);
    return -(_e51);
}

fn stick(p: vec2<f32>, a_8: vec2<f32>, b_6: vec2<f32>, r: f32) -> f32 {
    var p_1: vec2<f32>;
    var a_9: vec2<f32>;
    var b_7: vec2<f32>;
    var r_1: f32;
    var q: vec2<f32>;
    var s_1: vec2<f32>;

    p_1 = p;
    a_9 = a_8;
    b_7 = b_6;
    r_1 = r;
    let _e49 = p_1;
    let _e50 = a_9;
    q = (_e49 - _e50);
    let _e53 = b_7;
    let _e54 = a_9;
    s_1 = (_e53 - _e54);
    let _e57 = q;
    let _e58 = s_1;
    let _e59 = q;
    let _e60 = s_1;
    let _e62 = s_1;
    let _e63 = s_1;
    let _e74 = r_1;
    return (length((_e57 - (_e58 * clamp((dot(_e59, _e60) / max(dot(_e62, _e63), 0.001f)), 0f, 1f)))) - _e74);
}

fn sheet(p_2: vec2<f32>, m: vec2<f32>, r_2: f32) -> f32 {
    var p_3: vec2<f32>;
    var m_1: vec2<f32>;
    var r_3: f32;
    var q_1: vec2<f32>;

    p_3 = p_2;
    m_1 = m;
    r_3 = r_2;
    let _e47 = p_3;
    let _e49 = m_1;
    let _e51 = r_3;
    q_1 = ((abs(_e47) - _e49) + vec2(_e51));
    let _e55 = q_1;
    let _e57 = q_1;
    let _e62 = q_1;
    let _e68 = r_3;
    return ((min(max(_e55.x, _e57.y), 0f) + length(max(_e62, vec2(0f)))) - _e68);
}

fn oval(p_4: vec2<f32>, r_4: vec2<f32>) -> f32 {
    var p_5: vec2<f32>;
    var r_5: vec2<f32>;
    var a_10: f32;
    var b_8: f32;

    p_5 = p_4;
    r_5 = r_4;
    let _e45 = p_5;
    let _e46 = r_5;
    a_10 = length((_e45 / _e46));
    let _e50 = p_5;
    let _e51 = r_5;
    let _e52 = r_5;
    b_8 = length((_e50 / (_e51 * _e52)));
    let _e57 = a_10;
    let _e58 = a_10;
    let _e62 = b_8;
    return ((_e57 * (_e58 - 1f)) / max(_e62, 0.0001f));
}

fn arco(p_6: vec2<f32>, r_6: f32, width: f32, thick: f32) -> f32 {
    var p_7: vec2<f32>;
    var r_7: f32;
    var width_1: f32;
    var thick_1: f32;
    var e: vec2<f32>;
    var local: f32;

    p_7 = p_6;
    r_7 = r_6;
    width_1 = width;
    thick_1 = thick;
    let _e50 = p_7;
    p_7.x = abs(_e50.x);
    let _e53 = width_1;
    let _e55 = width_1;
    let _e59 = r_7;
    e = (vec2<f32>(sin(_e53), -(cos(_e55))) * _e59);
    let _e62 = e;
    let _e64 = p_7;
    let _e67 = e;
    let _e69 = p_7;
    if ((_e62.y * _e64.x) > (_e67.x * _e69.y)) {
        let _e73 = p_7;
        let _e74 = e;
        local = length((_e73 - _e74));
    } else {
        let _e77 = p_7;
        let _e79 = r_7;
        local = abs((length(_e77) - _e79));
    }
    let _e83 = local;
    let _e84 = thick_1;
    return (_e83 - _e84);
}

fn lid(d_1: f32) -> f32 {
    var d_2: f32;

    d_2 = d_1;
    let _e44 = d_2;
    let _e45 = AA;
    return clamp((0.5f - (_e44 / _e45)), 0f, 1f);
}

fn envelope(down: vec4<f32>, c_1: vec3<f32>, a_11: f32) -> vec4<f32> {
    var down_1: vec4<f32>;
    var c_2: vec3<f32>;
    var a_12: f32;

    down_1 = down;
    c_2 = c_1;
    a_12 = a_11;
    let _e47 = down_1;
    let _e49 = c_2;
    let _e52 = a_12;
    let _e54 = mix(_e47.xyz, (_e49 * 1f), vec3(_e52));
    let _e55 = down_1;
    let _e57 = a_12;
    let _e59 = down_1;
    return vec4<f32>(_e54.x, _e54.y, _e54.z, (_e55.w + (_e57 * (1f - _e59.w))));
}

fn paints(o: ptr<function, vec4<f32>>, c_3: vec3<f32>, a_13: f32) {
    var c_4: vec3<f32>;
    var a_14: f32;
    var t: f32;
    var local_1: vec3<f32>;

    c_4 = c_3;
    a_14 = a_13;
    let _e46 = a_14;
    let _e47 = (*o);
    let _e50 = a_14;
    t = (_e46 + (_e47.w * (1f - _e50)));
    let _e55 = (*o);
    let _e57 = t;
    if (_e57 > 0.0001f) {
        let _e60 = (*o);
        let _e62 = c_4;
        let _e63 = a_14;
        let _e64 = t;
        local_1 = mix(_e60.xyz, _e62, vec3((_e63 / _e64)));
    } else {
        let _e68 = c_4;
        local_1 = _e68;
    }
    let _e70 = local_1;
    (*o).x = _e70.x;
    (*o).y = _e70.y;
    (*o).z = _e70.z;
    let _e78 = t;
    (*o).w = _e78;
    return;
}

fn toBody(p_8: vec2<f32>) -> vec2<f32> {
    var p_9: vec2<f32>;
    var s_2: f32;

    p_9 = p_8;
    let _e43 = global.pose;
    let _e46 = turns(-(_e43.z));
    let _e47 = p_9;
    let _e48 = global.pose;
    let _e51 = global.pose;
    p_9 = ((_e46 * (_e47 - vec2<f32>(_e48.x, (40f + _e51.y)))) + vec2<f32>(0f, 40f));
    let _e63 = global.pose;
    s_2 = _e63.w;
    let _e66 = p_9;
    let _e69 = s_2;
    let _e74 = p_9;
    let _e78 = s_2;
    return vec2<f32>((_e66.x / (1f + _e69)), (50f - ((50f - _e74.y) / (1f - _e78))));
}

fn trunk(p_10: vec2<f32>) -> f32 {
    var p_11: vec2<f32>;
    var k_4: f32;
    var d_3: f32;

    p_11 = p_10;
    let _e44 = p_11;
    k_4 = (1f + ((_e44.y + 6f) * 0.0022f));
    let _e52 = p_11;
    let _e54 = k_4;
    let _e56 = p_11;
    let _e67 = sheet(vec2<f32>((_e52.x / _e54), (_e56.y - 8f)), vec2<f32>(46f, 31f), 29f);
    d_3 = _e67;
    let _e69 = d_3;
    let _e70 = p_11;
    let _e71 = global.eyes;
    let _e79 = global.eyes;
    let _e82 = stick(_e70, vec2<f32>((_e71.x * 0.86f), -10f), _e79.xy, 13.6f);
    let _e84 = une(_e69, _e82, 11f);
    d_3 = _e84;
    let _e85 = d_3;
    let _e86 = p_11;
    let _e87 = global.eyes;
    let _e95 = global.eyes;
    let _e98 = stick(_e86, vec2<f32>((_e87.z * 0.86f), -10f), _e95.zw, 13.6f);
    let _e100 = une(_e85, _e98, 11f);
    d_3 = _e100;
    let _e101 = global.outside;
    if (_e101.x > 0.02f) {
        let _e105 = d_3;
        let _e106 = p_11;
        let _e119 = global.clawI;
        let _e126 = global.outside;
        let _e132 = stick(_e106, vec2<f32>(-34f, 12f), mix(vec2<f32>(-34f, 12f), _e119.xy, vec2(0.82f)), (5.4f * min(1f, (_e126.x * 1.6f))));
        let _e134 = une(_e105, _e132, 8f);
        d_3 = _e134;
    }
    let _e135 = global.outside;
    if (_e135.y > 0.02f) {
        let _e139 = d_3;
        let _e140 = p_11;
        let _e151 = global.clawD;
        let _e158 = global.outside;
        let _e164 = stick(_e140, vec2<f32>(34f, 12f), mix(vec2<f32>(34f, 12f), _e151.xy, vec2(0.82f)), (5.4f * min(1f, (_e158.y * 1.6f))));
        let _e166 = une(_e139, _e164, 8f);
        d_3 = _e166;
    }
    let _e167 = d_3;
    return _e167;
}

fn claw(p_12: vec2<f32>, g: vec4<f32>, t_1: f32, side: f32) -> f32 {
    var p_13: vec2<f32>;
    var g_1: vec4<f32>;
    var t_2: f32;
    var side_1: f32;
    var d_4: f32;
    var a_15: f32;
    var q_2: vec2<f32>;
    var r_8: f32;
    var an: f32;
    var cut: f32;

    p_13 = p_12;
    g_1 = g;
    t_2 = t_1;
    side_1 = side;
    let _e49 = g_1;
    let _e52 = turns(-(_e49.z));
    let _e53 = p_13;
    let _e54 = g_1;
    let _e58 = t_2;
    p_13 = ((_e52 * (_e53 - _e54.xy)) / vec2(max(_e58, 0.01f)));
    let _e63 = side_1;
    let _e68 = g_1;
    let _e70 = side_1;
    side_1 = (_e63 * (1f - (2f * smoothstep(0.5f, 1.3f, (_e68.z * _e70)))));
    let _e76 = p_13;
    let _e87 = oval((_e76 - vec2<f32>(0f, -3f)), vec2<f32>(15f, 18f));
    d_4 = _e87;
    let _e90 = g_1;
    a_15 = (0.2f + (_e90.w * 0.62f));
    let _e96 = p_13;
    let _e99 = side_1;
    q_2 = (_e96 - vec2<f32>((-1.5f * _e99), -1f));
    let _e106 = q_2;
    r_8 = length(_e106);
    let _e109 = q_2;
    let _e112 = side_1;
    let _e115 = q_2;
    an = atan2((_e109.x + (3.4f * _e112)), -(_e115.y));
    let _e120 = r_8;
    let _e121 = an;
    let _e123 = side_1;
    let _e127 = a_15;
    cut = (_e120 * sin(clamp((abs((_e121 - (0.1f * _e123))) - _e127), -1.5707964f, 1.5707964f)));
    let _e140 = d_4;
    let _e141 = cut;
    let _e143 = r_8;
    let _e147 = subtracts(_e140, max(_e141, (1f - _e143)), 3.2f);
    d_4 = _e147;
    let _e148 = d_4;
    let _e149 = t_2;
    return (_e148 * _e149);
}

fn paws(p_14: vec2<f32>) -> f32 {
    var p_15: vec2<f32>;
    var d_5: f32 = 1000f;
    var l: f32;
    var c_5: vec2<f32>;
    var f: array<vec2<f32>, 6>;
    var i: i32 = 0i;
    var local_2: f32;
    var s_3: f32;
    var local_3: i32;
    var n: f32;
    var hip: vec2<f32>;
    var foot: vec2<f32>;
    var knee: vec2<f32>;

    p_15 = p_14;
    let _e45 = global.outside;
    l = _e45.z;
    let _e48 = global.pose;
    c_5 = (_e48.xy * vec2<f32>(1f, 0.9f));
    let _e56 = global.feet1_;
    let _e58 = global.feet1_;
    let _e60 = global.feet2_;
    let _e62 = global.feet2_;
    let _e64 = global.feet3_;
    let _e66 = global.feet3_;
    f = array<vec2<f32>, 6>(_e56.xy, _e58.zw, _e60.xy, _e62.zw, _e64.xy, _e66.zw);
    loop {
        let _e72 = i;
        if !((_e72 < 6i)) {
            break;
        }
        {
            let _e79 = i;
            if (_e79 < 3i) {
                local_2 = -1f;
            } else {
                local_2 = 1f;
            }
            let _e86 = local_2;
            s_3 = _e86;
            let _e88 = i;
            if (_e88 < 3i) {
                let _e91 = i;
                local_3 = _e91;
            } else {
                let _e92 = i;
                local_3 = (_e92 - 3i);
            }
            let _e96 = local_3;
            n = f32(_e96);
            let _e99 = c_5;
            let _e100 = s_3;
            let _e102 = n;
            hip = (_e99 + vec2<f32>((_e100 * (34f - (_e102 * 11f))), 27f));
            let _e111 = hip;
            let _e112 = i;
            let _e114 = f[_e112];
            let _e115 = l;
            foot = mix(_e111, _e114, vec2(_e115));
            let _e119 = hip;
            let _e120 = foot;
            let _e124 = s_3;
            let _e130 = l;
            knee = (mix(_e119, _e120, vec2(0.52f)) + (vec2<f32>((_e124 * 2.2f), -0.5f) * _e130));
            let _e134 = d_5;
            let _e135 = p_15;
            let _e136 = hip;
            let _e137 = knee;
            let _e139 = stick(_e135, _e136, _e137, 5.2f);
            let _e140 = p_15;
            let _e141 = knee;
            let _e142 = foot;
            let _e144 = stick(_e140, _e141, _e142, 4.8f);
            let _e146 = une(_e139, _e144, 2f);
            d_5 = min(_e134, _e146);
        }
        continuing {
            let _e76 = i;
            i = (_e76 + 1i);
        }
    }
    let _e148 = d_5;
    return _e148;
}

fn models(c_6: vec3<f32>, d_6: f32, n_1: vec2<f32>, radio: f32, p_16: vec2<f32>) -> vec3<f32> {
    var c_7: vec3<f32>;
    var d_7: f32;
    var n_2: vec2<f32>;
    var radio_1: f32;
    var p_17: vec2<f32>;
    var t_3: f32;
    var z: f32;
    var N: vec3<f32>;
    var glow: f32;
    var height: vec3<f32>;
    var low: vec3<f32>;
    var o_1: vec3<f32>;
    var f_1: f32;
    var iris: vec3<f32>;
    var local_4: f32;

    c_7 = c_6;
    d_7 = d_6;
    n_2 = n_1;
    radio_1 = radio;
    p_17 = p_16;
    let _e51 = d_7;
    let _e53 = radio_1;
    t_3 = clamp((-(_e51) / _e53), 0f, 1f);
    let _e62 = t_3;
    let _e65 = t_3;
    z = sqrt(max(0f, (1f - ((1f - _e62) * (1f - _e65)))));
    let _e72 = n_2;
    let _e74 = t_3;
    let _e76 = (_e72 * (1f - _e74));
    let _e77 = z;
    N = normalize(vec3<f32>(_e76.x, _e76.y, (_e77 + 0.02f)));
    let _e85 = N;
    glow = dot(_e85, normalize(vec3<f32>(-0.42f, -0.78f, 0.62f)));
    let _e95 = c_7;
    height = mix(_e95, vec3<f32>(1f, 0.985f, 0.96f), vec3(0.36f));
    let _e104 = c_7;
    let _e114 = c_7;
    low = (_e104 * mix(vec3<f32>(0.62f, 0.5f, 0.58f), vec3<f32>(0.76f, 0.74f, 0.84f), vec3(step(0.72f, dot(_e114, vec3(0.33f))))));
    let _e123 = low;
    let _e124 = c_7;
    let _e128 = glow;
    o_1 = mix(_e123, _e124, vec3(smoothstep(-0.55f, 0.38f, _e128)));
    let _e133 = o_1;
    let _e134 = height;
    let _e137 = glow;
    o_1 = mix(_e133, _e134, vec3((smoothstep(0.45f, 1.05f, _e137) * 0.85f)));
    let _e143 = global.more;
    if (_e143.y > 0.01f) {
        {
            let _e148 = z;
            let _e152 = p_17;
            let _e157 = p_17;
            f_1 = ((((1f - _e148) * 2.2f) + (_e152.x * 0.008f)) - (_e157.y * 0.012f));
            let _e166 = f_1;
            iris = (vec3(0.5f) + (0.5f * cos((6.2831f * (vec3(_e166) + vec3<f32>(0.02f, 0.36f, 0.62f))))));
            let _e179 = o_1;
            let _e180 = o_1;
            let _e183 = iris;
            let _e187 = global.more;
            let _e192 = z;
            let _e197 = global.more;
            if (_e197.x > 0f) {
                local_4 = 0.5f;
            } else {
                local_4 = 1f;
            }
            let _e204 = local_4;
            o_1 = mix(_e179, ((_e180 * 0.82f) + (_e183 * 0.2f)), vec3(((_e187.y * (0.16f + (0.62f * (1f - _e192)))) * _e204)));
        }
    }
    let _e208 = o_1;
    let _e211 = z;
    let _e217 = glow;
    let _e225 = c_7;
    o_1 = (_e208 + (((pow(max(0f, (1f - _e211)), 2.5f) * max(0f, (-(_e217) + 0.25f))) * 0.22f) * mix(_e225, vec3(1f), vec3(0.5f))));
    let _e234 = global.more;
    if (_e234.x > 0f) {
        let _e238 = o_1;
        o_1 = (floor(((_e238 * 9f) + vec3(0.5f))) / vec3(9f));
    }
    let _e248 = o_1;
    return _e248;
}

fn eye(o_2: ptr<function, vec4<f32>>, p_18: vec2<f32>, c_8: vec2<f32>, opened: f32, side_2: f32) {
    var p_19: vec2<f32>;
    var c_9: vec2<f32>;
    var opened_1: f32;
    var side_3: f32;
    var g_2: vec2<f32>;
    var q_3: vec2<f32>;
    var f_2: f32;
    var d_8: f32;
    var t_4: vec3<f32> = vec3<f32>(0.13f, 0.07f, 0.1f);
    var a_16: f32;
    var r_9: f32;
    var an_1: f32;
    var v: f32 = 3.9f;
    var e_1: f32;

    p_19 = p_18;
    c_9 = c_8;
    opened_1 = opened;
    side_3 = side_2;
    let _e50 = global.looks;
    g_2 = (_e50.xy * vec2<f32>(3.8f, 3.2f));
    let _e57 = p_19;
    let _e58 = c_9;
    let _e60 = g_2;
    q_3 = ((_e57 - _e58) - _e60);
    let _e63 = global.faceSet;
    f_2 = _e63.x;
    let _e74 = f_2;
    if (_e74 < 0.5f) {
        {
            let _e78 = opened_1;
            a_16 = max(0.12f, _e78);
            let _e81 = q_3;
            let _e84 = a_16;
            let _e90 = a_16;
            let _e93 = oval(_e81, vec2<f32>((8.3f + ((1f - _e84) * 1.4f)), (10.6f * _e90)));
            d_8 = _e93;
            let _e94 = global.faceSet;
            if (abs(_e94.y) > 0.03f) {
                let _e99 = d_8;
                let _e100 = q_3;
                let _e105 = global.faceSet;
                let _e111 = global.faceSet;
                let _e113 = q_3;
                let _e116 = side_3;
                d_8 = max(_e99, ((((-(_e100.y) - 11.5f) + (abs(_e105.y) * 6.5f)) + (((_e111.y * _e113.x) * _e116) * 0.55f)) * 0.88f));
            }
            let _e125 = t_4;
            let _e126 = d_8;
            let _e127 = lid(_e126);
            paints(o_2, _e125, _e127);
            let _e129 = a_16;
            if (_e129 > 0.45f) {
                {
                    let _e136 = q_3;
                    let _e141 = a_16;
                    let _e148 = d_8;
                    let _e152 = lid(max((length((_e136 - vec2<f32>(-2.6f, (-4f * _e141)))) - 3.1f), (_e148 + 0.8f)));
                    paints(o_2, vec3(1f), (_e152 * 0.96f));
                    let _e160 = q_3;
                    let _e163 = a_16;
                    let _e170 = lid((length((_e160 - vec2<f32>(2.7f, (4.2f * _e163)))) - 1.4f));
                    paints(o_2, vec3(1f), (_e170 * 0.55f));
                    return;
                }
            } else {
                return;
            }
        }
    } else {
        let _e174 = f_2;
        if (_e174 < 1.5f) {
            let _e178 = t_4;
            let _e179 = q_3;
            let _e195 = arco(((_e179 - vec2<f32>(0f, 3.5f)) * vec2<f32>(1f, -1f)), 8f, 1.85f, 2f);
            let _e196 = lid(_e195);
            paints(o_2, _e178, _e196);
            return;
        } else {
            let _e198 = f_2;
            if (_e198 < 2.5f) {
                let _e202 = t_4;
                let _e203 = q_3;
                let _e213 = arco((_e203 - vec2<f32>(0f, -3.5f)), 7.8f, 1.85f, 1.9f);
                let _e214 = lid(_e213);
                paints(o_2, _e202, _e214);
                return;
            } else {
                let _e216 = f_2;
                if (_e216 < 3.5f) {
                    {
                        let _e219 = global.faceSet;
                        let _e221 = side_3;
                        let _e223 = turns((_e219.w * _e221));
                        let _e224 = q_3;
                        q_3 = (_e223 * _e224);
                        let _e226 = q_3;
                        r_9 = length(_e226);
                        let _e229 = q_3;
                        let _e231 = q_3;
                        an_1 = (atan2(_e229.y, _e231.x) / 6.2831855f);
                        let _e241 = r_9;
                        let _e242 = v;
                        let _e244 = an_1;
                        let _e250 = v;
                        e_1 = (abs((fract(((_e241 / _e242) - _e244)) - 0.5f)) * _e250);
                        let _e254 = t_4;
                        let _e256 = e_1;
                        let _e258 = r_9;
                        let _e262 = lid(max((1.15f - _e256), (_e258 - 9.4f)));
                        paints(o_2, _e254, _e262);
                        return;
                    }
                } else {
                    let _e264 = f_2;
                    if (_e264 < 4.5f) {
                        {
                            let _e268 = q_3;
                            let _e270 = side_3;
                            q_3.x = (_e268.x * _e270);
                            let _e272 = q_3;
                            let _e285 = stick(_e272, vec2<f32>(-5f, -5.5f), vec2<f32>(5f, 0f), 1.9f);
                            let _e286 = q_3;
                            let _e298 = stick(_e286, vec2<f32>(5f, 0f), vec2<f32>(-5f, 5.5f), 1.9f);
                            d_8 = min(_e285, _e298);
                            let _e301 = t_4;
                            let _e302 = d_8;
                            let _e303 = lid(_e302);
                            paints(o_2, _e301, _e303);
                            return;
                        }
                    } else {
                        return;
                    }
                }
            }
        }
    }
}

fn lips(o_3: ptr<function, vec4<f32>>, p_20: vec2<f32>) {
    var p_21: vec2<f32>;
    var q_4: vec2<f32>;
    var w: f32;
    var u: f32;
    var c_10: f32;
    var middle: f32;
    var y: f32;
    var opens: f32;
    var local_5: f32;
    var line: f32;
    var inside: f32;

    p_21 = p_20;
    let _e44 = p_21;
    let _e45 = global.looks;
    let _e49 = global.mouth;
    let _e51 = global.looks;
    q_4 = (_e44 - vec2<f32>((_e45.x * 5f), (_e49.w + (_e51.y * 3f))));
    let _e59 = global.mouth;
    w = _e59.z;
    let _e62 = q_4;
    let _e64 = w;
    u = clamp((_e62.x / _e64), -1f, 1f);
    let _e72 = u;
    let _e73 = u;
    c_10 = (1f - (_e72 * _e73));
    let _e77 = global.mouth;
    let _e79 = c_10;
    let _e81 = w;
    middle = (((_e77.x * _e79) * _e81) * 0.46f);
    let _e86 = q_4;
    let _e88 = middle;
    y = (_e86.y - _e88);
    let _e91 = global.mouth;
    let _e93 = c_10;
    let _e96 = w;
    opens = (((_e91.y * sqrt(_e93)) * _e96) * 1.15f);
    let _e101 = q_4;
    let _e104 = w;
    let _e108 = y;
    let _e109 = opens;
    if (_e108 > _e109) {
        let _e111 = y;
        let _e112 = opens;
        local_5 = (_e111 - _e112);
    } else {
        let _e114 = y;
        local_5 = min(_e114, 0f);
    }
    let _e118 = local_5;
    line = (length(vec2<f32>(max((abs(_e101.x) - _e104), 0f), _e118)) - 1.55f);
    let _e124 = line;
    let _e125 = lid(_e124);
    inside = _e125;
    let _e134 = inside;
    paints(o_3, vec3<f32>(0.13f, 0.07f, 0.1f), _e134);
    let _e136 = global.mouth;
    if (_e136.y > 0.12f) {
        let _e145 = line;
        let _e148 = opens;
        let _e151 = y;
        let _e154 = lid(max((_e145 + 2f), ((_e148 * 0.52f) - _e151)));
        let _e155 = inside;
        paints(o_3, vec3<f32>(0.98f, 0.47f, 0.47f), (_e154 * _e155));
        return;
    } else {
        return;
    }
}

fn chance(p_22: vec2<f32>) -> f32 {
    var p_23: vec2<f32>;

    p_23 = p_22;
    let _e43 = p_23;
    return fract((sin(dot(_e43, vec2<f32>(127.1f, 311.7f))) * 43758.547f));
}

fn noise(p_24: vec2<f32>) -> f32 {
    var p_25: vec2<f32>;
    var i_1: vec2<f32>;
    var f_3: vec2<f32>;

    p_25 = p_24;
    let _e43 = p_25;
    i_1 = floor(_e43);
    let _e46 = p_25;
    f_3 = fract(_e46);
    let _e49 = f_3;
    let _e50 = f_3;
    let _e54 = f_3;
    f_3 = ((_e49 * _e50) * (vec2(3f) - (2f * _e54)));
    let _e59 = i_1;
    let _e60 = chance(_e59);
    let _e61 = i_1;
    let _e68 = chance((_e61 + vec2<f32>(1f, 0f)));
    let _e69 = f_3;
    let _e72 = i_1;
    let _e79 = chance((_e72 + vec2<f32>(0f, 1f)));
    let _e80 = i_1;
    let _e85 = chance((_e80 + vec2(1f)));
    let _e86 = f_3;
    let _e89 = f_3;
    return mix(mix(_e60, _e68, _e69.x), mix(_e79, _e85, _e86.x), _e89.y);
}

fn cone(p_26: vec2<f32>, a_17: vec3<f32>, b_9: vec3<f32>) -> f32 {
    var p_27: vec2<f32>;
    var a_18: vec3<f32>;
    var b_10: vec3<f32>;
    var q_5: vec2<f32>;
    var s_4: vec2<f32>;
    var k_5: f32;

    p_27 = p_26;
    a_18 = a_17;
    b_10 = b_9;
    let _e47 = p_27;
    let _e48 = a_18;
    q_5 = (_e47 - _e48.xy);
    let _e52 = b_10;
    let _e54 = a_18;
    s_4 = (_e52.xy - _e54.xy);
    let _e58 = q_5;
    let _e59 = s_4;
    let _e61 = s_4;
    let _e62 = s_4;
    k_5 = clamp((dot(_e58, _e59) / max(dot(_e61, _e62), 0.001f)), 0f, 1f);
    let _e71 = q_5;
    let _e72 = s_4;
    let _e73 = k_5;
    let _e77 = a_18;
    let _e79 = b_10;
    let _e81 = k_5;
    return (length((_e71 - (_e72 * _e73))) - mix(_e77.z, _e79.z, _e81));
}

fn piece(o_4: ptr<function, vec4<f32>>, c_11: vec3<f32>, d_9: f32, r_10: f32, h_1: f32, lustre: f32) {
    var c_12: vec3<f32>;
    var d_10: f32;
    var r_11: f32;
    var h_2: f32;
    var lustre_1: f32;
    var t_5: f32;
    var a_19: f32;
    var height_1: f32;
    var local_6: vec2<f32>;
    var g_3: vec2<f32>;
    var n_3: vec3<f32>;
    var l_1: vec3<f32>;
    var f_4: f32;
    var local_7: f32;
    var s_5: vec3<f32>;
    var k_6: vec3<f32>;
    var v_1: f32;

    c_12 = c_11;
    d_10 = d_9;
    r_11 = r_10;
    h_2 = h_1;
    lustre_1 = lustre;
    let _e52 = d_10;
    let _e54 = r_11;
    t_5 = clamp((-(_e52) / _e54), 0f, 1f);
    let _e60 = d_10;
    let _e61 = lid(_e60);
    a_19 = _e61;
    let _e63 = r_11;
    let _e65 = t_5;
    let _e67 = t_5;
    let _e75 = h_2;
    height_1 = (((_e63 * sqrt(max(0.0001f, (_e65 * (2f - _e67))))) * 0.92f) + _e75);
    let _e78 = global.more;
    if (_e78.x > 0f) {
        local_6 = vec2(0f);
    } else {
        let _e85 = height_1;
        let _e86 = dpdx(_e85);
        let _e87 = height_1;
        let _e88 = dpdy(_e87);
        let _e90 = J;
        local_6 = (vec2<f32>(_e86, _e88) * _e90);
    }
    let _e93 = local_6;
    g_3 = _e93;
    let _e95 = g_3;
    let _e98 = g_3;
    g_3 = (_e95 * min(1f, (2.2f / max(length(_e98), 0.001f))));
    let _e105 = g_3;
    let _e106 = -(_e105);
    n_3 = normalize(vec3<f32>(_e106.x, _e106.y, 1f));
    l_1 = normalize(vec3<f32>(-0.48f, -0.76f, 0.68f));
    let _e121 = n_3;
    let _e122 = l_1;
    f_4 = dot(_e121, _e122);
    let _e125 = global.more;
    if (_e125.x > 0f) {
        let _e131 = t_5;
        f_4 = mix(0.25f, 0.85f, _e131);
    }
    let _e133 = (*o_4);
    let _e135 = (*o_4);
    let _e142 = d_10;
    let _e146 = a_19;
    let _e149 = global.more;
    if (_e149.x > 0f) {
        local_7 = 0f;
    } else {
        local_7 = 1f;
    }
    let _e156 = local_7;
    let _e159 = (_e135.xyz * (1f - (((0.38f * smoothstep(4f, -0.5f, _e142)) * (1f - _e146)) * _e156)));
    (*o_4).x = _e159.x;
    (*o_4).y = _e159.y;
    (*o_4).z = _e159.z;
    let _e166 = c_12;
    let _e178 = f_4;
    s_5 = (_e166 * mix(vec3<f32>(0.5f, 0.36f, 0.52f), vec3<f32>(0.74f, 0.62f, 0.74f), vec3(smoothstep(-0.7f, 0.3f, _e178))));
    let _e184 = s_5;
    let _e185 = c_12;
    let _e189 = f_4;
    k_6 = mix(_e184, _e185, vec3(smoothstep(-0.05f, 0.58f, _e189)));
    let _e194 = k_6;
    let _e195 = c_12;
    let _e205 = f_4;
    k_6 = mix(_e194, mix(_e195, vec3<f32>(1f, 0.96f, 0.86f), vec3(0.32f)), vec3(smoothstep(0.55f, 1f, _e205)));
    let _e209 = k_6;
    let _e221 = n_3;
    k_6 = (_e209 + (vec3<f32>(0.11f, 0.0902f, 0.0704f) * max(0f, dot(_e221, normalize(vec3<f32>(0.35f, 0.9f, 0.1f))))));
    let _e232 = l_1;
    let _e234 = n_3;
    v_1 = max(0f, reflect(-(_e232), _e234).z);
    let _e239 = global.more;
    if (_e239.x <= 0f) {
        let _e243 = k_6;
        let _e248 = v_1;
        let _e253 = v_1;
        let _e260 = lustre_1;
        k_6 = (_e243 + ((vec3<f32>(1f, 0.98f, 0.94f) * ((pow(_e248, 20f) * 0.5f) + (pow(_e253, 80f) * 0.7f))) * _e260));
    } else {
        let _e263 = k_6;
        k_6 = (floor(((_e263 * 8f) + vec3(0.5f))) / vec3(8f));
    }
    let _e274 = k_6;
    let _e275 = a_19;
    paints(o_4, _e274, _e275);
    return;
}

fn glow_1(o_5: ptr<function, vec4<f32>>, p_28: vec2<f32>, r_12: vec2<f32>, a_20: f32) {
    var p_29: vec2<f32>;
    var r_13: vec2<f32>;
    var a_21: f32;
    var local_8: f32;

    p_29 = p_28;
    r_13 = r_12;
    a_21 = a_20;
    let _e48 = (*o_5);
    let _e50 = (*o_5);
    let _e57 = p_29;
    let _e58 = r_13;
    let _e62 = a_21;
    let _e65 = (*o_5);
    let _e69 = global.more;
    if (_e69.x > 0f) {
        local_8 = 0.6f;
    } else {
        local_8 = 1f;
    }
    let _e76 = local_8;
    let _e79 = mix(_e50.xyz, vec3(1f), vec3((((smoothstep(1f, 0.5f, length((_e57 / _e58))) * _e62) * step(0.01f, _e65.w)) * _e76)));
    (*o_5).x = _e79.x;
    (*o_5).y = _e79.y;
    (*o_5).z = _e79.z;
    return;
}

fn umbrella(q_6: vec2<f32>) -> vec4<f32> {
    var q_7: vec2<f32>;
    var o_6: vec4<f32> = vec4(0f);
    var wood: vec3<f32> = vec3<f32>(0.62f, 0.38f, 0.24f);
    var blue: vec3<f32> = vec3<f32>(0.12f, 0.54f, 0.58f);
    var c_13: vec2<f32>;
    var W: f32 = 45f;
    var H: f32 = 33f;
    var u_1: f32;
    var k_7: f32;
    var m_2: f32;
    var ripple: f32;
    var local_9: vec3<f32>;

    q_7 = q_6;
    let _e58 = wood;
    let _e59 = q_7;
    let _e72 = stick(_e59, vec2<f32>(0f, 12f), vec2<f32>(0f, -50f), 1.7f);
    let _e73 = q_7;
    let _e88 = q_7;
    piece((&o_6), _e58, min(_e72, max((abs((length((_e73 - vec2<f32>(-5f, 12f))) - 5f)) - 1.9f), (12f - _e88.y))), 1.8f, 0f, 0.5f);
    let _e97 = q_7;
    c_13 = (_e97 - vec2<f32>(0f, -42f));
    let _e110 = c_13;
    let _e112 = W;
    u_1 = clamp((_e110.x / _e112), -1f, 1f);
    let _e121 = c_13;
    let _e124 = H;
    k_7 = sqrt(max(0.02f, (1f - pow(clamp((-(_e121.y) / _e124), 0f, 1f), 2f))));
    let _e135 = c_13;
    let _e137 = W;
    let _e138 = k_7;
    m_2 = (((asin(clamp((_e135.x / (_e137 * _e138)), -1f, 1f)) / PI) + 0.5f) * 6f);
    let _e152 = u_1;
    ripple = (abs(sin(((((asin(_e152) / PI) + 0.5f) * 6f) * PI))) * 4.5f);
    let _e166 = blue;
    let _e172 = c_13;
    let _e180 = W;
    let _e185 = oval((_e172 - vec2<f32>(0f, -1f)), vec2<f32>((_e180 - 2f), 5.5f));
    piece((&o_6), (_e166 * vec3<f32>(0.52f, 0.46f, 0.6f)), _e185, 3f, 0f, 0f);
    let _e191 = m_2;
    let _e192 = floor(_e191);
    if ((_e192 - (floor((_e192 / 2f)) * 2f)) < 0.5f) {
        let _e200 = blue;
        local_9 = _e200;
    } else {
        local_9 = vec3<f32>(0.96f, 0.9f, 0.98f);
    }
    let _e206 = local_9;
    let _e207 = c_13;
    let _e208 = W;
    let _e209 = H;
    let _e211 = oval(_e207, vec2<f32>(_e208, _e209));
    let _e212 = c_13;
    let _e214 = ripple;
    let _e222 = m_2;
    let _e235 = k_7;
    piece((&o_6), _e206, max(_e211, ((_e212.y - _e214) + 0.5f)), 25f, ((sqrt(max(0f, (1f - pow(((fract(_e222) * 2f) - 1f), 2f)))) * 3.4f) * _e235), 0.25f);
    let _e244 = c_13;
    let _e259 = cone(_e244, vec3<f32>(0f, -34f, 2.6f), vec3<f32>(0f, -39f, 1f));
    piece((&o_6), vec3<f32>(0.96f, 0.74f, 0.36f), _e259, 2.4f, 0f, 0.8f);
    let _e264 = o_6;
    return _e264;
}

fn inHand(q_8: vec2<f32>, id: f32) -> vec4<f32> {
    var q_9: vec2<f32>;
    var id_1: f32;
    var o_7: vec4<f32> = vec4(0f);
    var wood_1: vec3<f32> = vec3<f32>(0.62f, 0.38f, 0.24f);
    var gold: vec3<f32> = vec3<f32>(0.95f, 0.72f, 0.32f);
    var white: vec3<f32> = vec3<f32>(0.99f, 0.97f, 0.92f);
    var blue_1: vec3<f32> = vec3<f32>(0.12f, 0.54f, 0.58f);
    var dark: vec3<f32> = vec3<f32>(0.22f, 0.24f, 0.34f);
    var d_11: f32;
    var c_14: vec2<f32>;
    var r_14: f32;
    var c_15: vec2<f32>;
    var w_1: f32;
    var k_8: vec3<f32>;
    var i_2: i32 = 0i;
    var s_6: f32;
    var y_1: f32;
    var a_22: f32;
    var v_2: f32;
    var c_16: vec2<f32>;
    var leather: vec3<f32>;
    var e_2: vec2<f32>;
    var a_23: f32;
    var c_17: vec2<f32>;
    var a_24: vec2<f32>;
    var e_3: vec2<f32>;
    var i_3: i32 = 0i;
    var local_10: f32;
    var s_7: vec2<f32>;
    var c_18: vec2<f32>;
    var r_15: vec3<f32> = vec3<f32>(0.95f, 0.4f, 0.34f);
    var laton: vec3<f32> = vec3<f32>(0.96f, 0.74f, 0.36f);
    var a_25: vec2<f32>;
    var b_11: vec2<f32>;
    var an_2: f32;
    var c_19: vec2<f32>;
    var e_4: vec2<f32>;
    var cor: f32;
    var c_20: vec2<f32>;
    var v_3: f32;
    var r_16: vec2<f32>;
    var m_3: f32;
    var c_21: vec2<f32>;
    var thread: f32;
    var r_17: vec3<f32> = vec3<f32>(1f, 0.42f, 0.38f);

    q_9 = q_8;
    id_1 = id;
    let _e75 = id_1;
    if (_e75 < 2.5f) {
        {
            let _e79 = wood_1;
            let _e80 = q_9;
            let _e94 = cone(_e80, vec3<f32>(0f, 12f, 3.8f), vec3<f32>(0f, -4f, 3f));
            piece((&o_7), _e79, _e94, 3.6f, 0f, 0.7f);
            let _e100 = gold;
            let _e101 = q_9;
            let _e116 = cone(_e101, vec3<f32>(0f, -6f, 2.6f), vec3<f32>(0f, -12f, 2f));
            piece((&o_7), _e100, _e116, 2.4f, 0f, 0.9f);
            let _e121 = q_9;
            c_14 = (_e121 - vec2<f32>(0f, -29f));
            let _e130 = c_14;
            r_14 = length(_e130);
            let _e145 = c_14;
            let _e147 = c_14;
            let _e153 = r_14;
            let _e156 = lid((_e153 - 13f));
            paints((&o_7), mix(vec3<f32>(0.62f, 0.86f, 0.92f), vec3<f32>(0.93f, 1f, 1f), vec3(smoothstep(12f, -10f, (_e145.x + _e147.y)))), (_e156 * 0.52f));
            let _e162 = turns(0.75f);
            let _e163 = c_14;
            glow_1((&o_7), (_e162 * (_e163 - vec2<f32>(-4.5f, -5f))), vec2<f32>(6.5f, 2.2f), 0.95f);
            let _e178 = c_14;
            glow_1((&o_7), (_e178 - vec2<f32>(6f, 6f)), vec2(2.4f), 0.5f);
            let _e190 = gold;
            let _e191 = r_14;
            piece((&o_7), _e190, (abs((_e191 - 13.2f)) - 2.1f), 2.1f, 0f, 1f);
        }
    } else {
        let _e201 = id_1;
        if (_e201 < 3.5f) {
            {
                let _e204 = q_9;
                c_15 = (_e204 - vec2<f32>(1f, -21f));
                let _e215 = c_15;
                w_1 = mix(12f, 9.6f, clamp(((_e215.y + 10f) / 20f), 0f, 1f));
                let _e227 = white;
                let _e228 = c_15;
                let _e237 = oval((_e228 - vec2<f32>(11.5f, 0f)), vec2<f32>(6.6f, 6.2f));
                piece((&o_7), _e227, (abs(_e237) - 1.9f), 2f, 0f, 0.6f);
                let _e245 = c_15;
                let _e249 = w_1;
                let _e251 = c_15;
                let _e260 = sheet(vec2<f32>(((_e245.x * 11f) / _e249), _e251.y), vec2<f32>(11f, 11f), 5.5f);
                let _e263 = c_15;
                d_11 = max(_e260, (-9.5f - _e263.y));
                let _e267 = white;
                let _e268 = blue_1;
                let _e272 = c_15;
                let _e276 = c_15;
                let _e278 = c_15;
                k_8 = mix(_e267, _e268, vec3(smoothstep(0.6f, -0.4f, (abs(((_e272.y - 2f) - ((_e276.x * _e278.x) * 0.012f))) - 3.2f))));
                let _e292 = k_8;
                let _e293 = d_11;
                piece((&o_7), _e292, _e293, 9f, 0f, 0.8f);
                let _e299 = white;
                let _e300 = c_15;
                let _e310 = oval((_e300 - vec2<f32>(0f, -9.5f)), vec2<f32>(12.4f, 3.8f));
                piece((&o_7), _e299, _e310, 2f, 0f, 0.5f);
                let _e320 = c_15;
                let _e330 = oval((_e320 - vec2<f32>(0f, -9.3f)), vec2<f32>(10.4f, 2.7f));
                let _e331 = lid(_e330);
                paints((&o_7), vec3<f32>(0.36f, 0.2f, 0.13f), _e331);
                let _e334 = c_15;
                glow_1((&o_7), (_e334 - vec2<f32>(-4f, -9.8f)), vec2<f32>(3.4f, 0.9f), 0.5f);
                loop {
                    let _e349 = i_2;
                    if !((_e349 < 2i)) {
                        break;
                    }
                    {
                        let _e356 = i_2;
                        s_6 = f32(_e356);
                        let _e359 = c_15;
                        y_1 = (-(_e359.y) - 12f);
                        let _e365 = y_1;
                        a_22 = clamp((_e365 / 20f), 0f, 1f);
                        let _e372 = y_1;
                        let _e377 = global.air;
                        let _e378 = _e377.xy;
                        let _e388 = s_6;
                        let _e395 = a_22;
                        v_2 = (sin((((_e372 * 0.3f) - (vec4<f32>(0f, 0f, _e378.x, _e378.y).w * 2.6f)) + (_e388 * 2.4f))) * (1.5f + (3f * _e395)));
                        let _e406 = a_22;
                        let _e410 = c_15;
                        let _e415 = s_6;
                        let _e418 = v_2;
                        let _e424 = a_22;
                        let _e428 = a_22;
                        paints((&o_7), vec3(1f), (((smoothstep((3.6f + (2f * _e406)), 0.2f, abs((((_e410.x + 3.6f) - (7.2f * _e415)) - _e418))) * smoothstep(0f, 0.15f, _e424)) * (1f - _e428)) * 0.55f));
                    }
                    continuing {
                        let _e353 = i_2;
                        i_2 = (_e353 + 1i);
                    }
                }
            }
        } else {
            let _e434 = id_1;
            if (_e434 < 4.5f) {
                {
                    let _e437 = q_9;
                    c_16 = (_e437 - vec2<f32>(0f, 16f));
                    let _e453 = c_16;
                    let _e456 = noise((_e453 * 0.35f));
                    leather = mix(vec3<f32>(0.66f, 0.38f, 0.22f), vec3<f32>(0.8f, 0.5f, 0.3f), vec3(_e456));
                    let _e461 = wood_1;
                    let _e464 = c_16;
                    let _e478 = sheet((_e464 - vec2<f32>(0f, -14f)), vec2<f32>(7f, 6f), 4.5f);
                    let _e482 = c_16;
                    piece((&o_7), (_e461 * 0.7f), max((abs(_e478) - 1.7f), (_e482.y + 9f)), 1.8f, 0f, 0.6f);
                    let _e491 = c_16;
                    let _e497 = sheet(_e491, vec2<f32>(20f, 13.5f), 5.5f);
                    d_11 = _e497;
                    let _e499 = leather;
                    let _e500 = d_11;
                    let _e502 = c_16;
                    let _e505 = noise((_e502 * 0.8f));
                    let _e512 = c_16;
                    piece((&o_7), _e499, _e500, 6f, (((_e505 - 0.5f) * 0.5f) - (smoothstep(1f, 0f, abs((_e512.y + 3f))) * 1f)), 0.35f);
                    let _e528 = c_16;
                    let _e536 = d_11;
                    piece((&o_7), vec3<f32>(0.46f, 0.25f, 0.16f), max((abs((abs(_e528.x) - 11.5f)) - 2.1f), (_e536 + 0.2f)), 2f, 0f, 0.4f);
                    let _e545 = gold;
                    let _e546 = c_16;
                    let _e551 = c_16;
                    let _e560 = sheet(vec2<f32>((abs(_e546.x) - 11.5f), (_e551.y + 3f)), vec2<f32>(2.8f, 2f), 0.8f);
                    piece((&o_7), _e545, _e560, 1.4f, 0f, 1f);
                    let _e566 = leather;
                    let _e569 = d_11;
                    let _e573 = c_16;
                    let _e579 = c_16;
                    piece((&o_7), (_e566 * 0.78f), max((_e569 + 0.3f), (((9f - (abs(_e573.x) * 0.55f)) - (abs(_e579.y) * 0.62f)) + 8.4f)), 2f, 0f, 0.5f);
                    let _e593 = turns(0.25f);
                    let _e594 = c_16;
                    e_2 = (_e593 * (_e594 - vec2<f32>(1f, 4f)));
                    let _e603 = e_2;
                    let _e605 = e_2;
                    a_23 = atan2(_e603.x, -(_e605.y));
                    let _e611 = white;
                    let _e612 = e_2;
                    let _e616 = lid((length(_e612) - 5.6f));
                    paints((&o_7), _e611, _e616);
                    let _e623 = e_2;
                    let _e628 = a_23;
                    let _e636 = lid((((length(_e623) - 3.2f) - (1.2f * cos((_e628 * 5f)))) * 0.8f));
                    paints((&o_7), vec3<f32>(0.95f, 0.4f, 0.34f), _e636);
                }
            } else {
                let _e638 = id_1;
                if (_e638 < 5.5f) {
                    {
                        let _e641 = q_9;
                        c_17 = (_e641 - vec2<f32>(0f, -19f));
                        let _e650 = c_17;
                        let _e653 = c_17;
                        a_24 = vec2<f32>(abs(_e650.x), _e653.y);
                        let _e657 = c_17;
                        let _e662 = oval(_e657, vec2<f32>(16f, 8.4f));
                        let _e663 = a_24;
                        let _e674 = cone(_e663, vec3<f32>(11f, 1f, 6.6f), vec3<f32>(15.5f, 8.5f, 4.4f));
                        let _e676 = une(_e662, _e674, 6f);
                        d_11 = _e676;
                        let _e678 = dark;
                        let _e681 = d_11;
                        piece((&o_7), (_e678 * 1.25f), _e681, 7f, 0f, 0.5f);
                        let _e686 = c_17;
                        e_3 = (_e686 - vec2<f32>(-8.5f, -1.2f));
                        let _e699 = e_3;
                        let _e704 = sheet(_e699, vec2<f32>(4.4f, 1.5f), 0.5f);
                        let _e705 = e_3;
                        let _e710 = sheet(_e705, vec2<f32>(1.5f, 4.4f), 0.5f);
                        piece((&o_7), vec3<f32>(0.86f, 0.88f, 0.92f), min(_e704, _e710), 1.4f, 0f, 0.4f);
                        let _e721 = c_17;
                        piece((&o_7), vec3<f32>(1f, 0.42f, 0.38f), (length((_e721 - vec2<f32>(11f, -2f))) - 2.1f), 2.1f, 0f, 1f);
                        let _e739 = c_17;
                        piece((&o_7), vec3<f32>(0.34f, 0.84f, 0.72f), (length((_e739 - vec2<f32>(6.6f, 1.2f))) - 2.1f), 2.1f, 0f, 1f);
                        let _e756 = c_17;
                        piece((&o_7), vec3<f32>(1f, 0.8f, 0.36f), (length((_e756 - vec2<f32>(6.8f, -4f))) - 1.6f), 1.6f, 0f, 1f);
                        loop {
                            let _e771 = i_3;
                            if !((_e771 < 2i)) {
                                break;
                            }
                            {
                                let _e778 = c_17;
                                let _e779 = i_3;
                                if (_e779 == 0i) {
                                    local_10 = -4f;
                                } else {
                                    local_10 = 3.4f;
                                }
                                let _e786 = local_10;
                                s_7 = (_e778 - vec2<f32>(_e786, 4.6f));
                                let _e792 = dark;
                                let _e795 = s_7;
                                let _e802 = s_7;
                                piece((&o_7), (_e792 * 0.8f), (length(_e795) - 2.7f), 2f, (smoothstep(2.4f, 1.2f, length(_e802)) * -1f), 0.5f);
                            }
                            continuing {
                                let _e775 = i_3;
                                i_3 = (_e775 + 1i);
                            }
                        }
                    }
                } else {
                    let _e810 = id_1;
                    if (_e810 < 6.5f) {
                        {
                            let _e813 = q_9;
                            c_18 = (_e813 - vec2<f32>(1f, -22f));
                            let _e823 = c_18;
                            let _e827 = global.air;
                            let _e828 = _e827.xy;
                            c_18.x = (_e823.x + (sin((vec4<f32>(0f, 0f, _e828.x, _e828.y).w * 60f)) * 0.7f));
                            let _e851 = c_18;
                            let _e854 = c_18;
                            a_25 = vec2<f32>(abs(_e851.x), _e854.y);
                            let _e859 = laton;
                            let _e862 = a_25;
                            let _e875 = cone(_e862, vec3<f32>(7f, 10f, 2.4f), vec3<f32>(11f, 17f, 1.7f));
                            piece((&o_7), (_e859 * 0.85f), _e875, 2.2f, 0f, 0.7f);
                            let _e881 = laton;
                            let _e884 = c_18;
                            let _e898 = stick(_e884, vec2<f32>(0f, -14f), vec2<f32>(0f, -21f), 1f);
                            let _e899 = c_18;
                            let _e915 = cone(_e899, vec3<f32>(-3f, -21f, 1.8f), vec3<f32>(3f, -21f, 1.8f));
                            piece((&o_7), (_e881 * 0.8f), min(_e898, _e915), 1.6f, 0f, 0.8f);
                            let _e923 = turns(-0.72f);
                            let _e924 = a_25;
                            b_11 = (_e923 * (_e924 - vec2<f32>(10f, -13f)));
                            let _e935 = laton;
                            let _e936 = b_11;
                            let _e941 = oval(_e936, vec2<f32>(8f, 7.4f));
                            let _e942 = b_11;
                            piece((&o_7), _e935, max(_e941, (_e942.y - 1.6f)), 6f, 0f, 1f);
                            let _e952 = r_15;
                            let _e953 = c_18;
                            piece((&o_7), _e952, (length(_e953) - 15.4f), 6f, 0f, 0.8f);
                            let _e962 = laton;
                            let _e963 = c_18;
                            piece((&o_7), _e962, (abs((length(_e963) - 11.6f)) - 1.2f), 1.3f, 0f, 0.9f);
                            let _e975 = white;
                            let _e976 = c_18;
                            let _e980 = lid((length(_e976) - 10.6f));
                            paints((&o_7), _e975, _e980);
                            let _e982 = c_18;
                            let _e984 = c_18;
                            an_2 = ((atan2(_e982.x, _e984.y) / PI) * 6f);
                            let _e996 = an_2;
                            let _e1007 = c_18;
                            let _e1015 = lid(max(((abs((fract((_e996 + 0.5f)) - 0.5f)) * 5f) - 0.6f), (abs((length(_e1007) - 8.6f)) - 1f)));
                            paints((&o_7), vec3<f32>(0.4f, 0.36f, 0.4f), _e1015);
                            let _e1022 = c_18;
                            let _e1036 = cone(_e1022, vec3<f32>(0f, 0f, 1.4f), vec3<f32>(0f, -7f, 0.7f));
                            let _e1037 = c_18;
                            let _e1048 = cone(_e1037, vec3<f32>(0f, 0f, 1.4f), vec3<f32>(4.8f, 2.2f, 0.8f));
                            let _e1050 = lid(min(_e1036, _e1048));
                            paints((&o_7), vec3<f32>(0.16f, 0.14f, 0.22f), _e1050);
                            let _e1054 = turns(0.6f);
                            let _e1055 = c_18;
                            glow_1((&o_7), (_e1054 * (_e1055 - vec2<f32>(-4f, -6f))), vec2<f32>(5f, 1.7f), 0.7f);
                        }
                    } else {
                        let _e1071 = id_1;
                        if (_e1071 < 7.5f) {
                            {
                                let _e1075 = wood_1;
                                let _e1076 = q_9;
                                let _e1089 = stick(_e1076, vec2<f32>(0f, 13f), vec2<f32>(0f, -46f), 1.9f);
                                let _e1091 = q_9;
                                let _e1096 = noise((_e1091 * vec2<f32>(1.4f, 0.2f)));
                                piece((&o_7), _e1075, _e1089, 1.9f, ((_e1096 - 0.5f) * 0.5f), 0.3f);
                                let _e1103 = q_9;
                                c_19 = (_e1103 - vec2<f32>(0f, -33f));
                                let _e1113 = c_19;
                                let _e1115 = c_19;
                                c_19.y = (_e1113.y + (sin(((_e1115.x * 0.16f) + 1f)) * 1.6f));
                                let _e1125 = c_19;
                                let _e1132 = sheet(_e1125, vec2<f32>(25f, 14f), 2.5f);
                                d_11 = _e1132;
                                let _e1134 = white;
                                let _e1135 = d_11;
                                let _e1137 = c_19;
                                let _e1146 = c_19;
                                let _e1150 = c_19;
                                piece((&o_7), _e1134, _e1135, 2.4f, ((sin(((_e1137.x * 0.16f) + 1f)) * 3.4f) + (sin(((_e1146.x * 0.42f) + (_e1150.y * 0.1f))) * 0.5f)), 0f);
                                let _e1161 = c_19;
                                let _e1164 = c_19;
                                e_4 = vec2<f32>(abs(_e1161.x), (_e1164.y + 1f));
                                let _e1170 = e_4;
                                let _e1179 = e_4;
                                let _e1192 = cone(_e1179, vec3<f32>(3f, -1f, 4.6f), vec3<f32>(0f, 8f, 0.8f));
                                let _e1194 = une((length((_e1170 - vec2<f32>(4.2f, -2.4f))) - 4.7f), _e1192, 2f);
                                cor = _e1194;
                                let _e1201 = cor;
                                piece((&o_7), vec3<f32>(0.95f, 0.36f, 0.34f), _e1201, 4f, 0f, 0.5f);
                            }
                        } else {
                            let _e1206 = id_1;
                            if (_e1206 > 9.5f) {
                                {
                                    let _e1209 = q_9;
                                    c_20 = (_e1209 - vec2<f32>(0f, -22f));
                                    let _e1218 = c_20;
                                    let _e1224 = sheet(_e1218, vec2<f32>(10f, 14.5f), 7f);
                                    let _e1225 = c_20;
                                    let _e1238 = sheet((_e1225 - vec2<f32>(0f, -20f)), vec2<f32>(3.6f, 8f), 1.6f);
                                    let _e1240 = une(_e1224, _e1238, 7f);
                                    d_11 = _e1240;
                                    let _e1246 = c_20;
                                    let _e1261 = cone(_e1246, vec3<f32>(0f, -28f, 2.5f), vec3<f32>(0f, -31f, 3f));
                                    let _e1263 = c_20;
                                    let _e1266 = noise((_e1263 * 1.6f));
                                    piece((&o_7), vec3<f32>(0.76f, 0.54f, 0.36f), _e1261, 2.6f, ((_e1266 - 0.5f) * 0.8f), 0.1f);
                                    let _e1273 = o_7;
                                    v_3 = _e1273.w;
                                    let _e1281 = d_11;
                                    piece((&o_7), vec3<f32>(0.34f, 0.74f, 0.64f), _e1281, 9f, 0f, 0.9f);
                                    let _e1287 = v_3;
                                    let _e1288 = d_11;
                                    let _e1289 = lid(_e1288);
                                    o_7.w = max(_e1287, (_e1289 * 0.86f));
                                    let _e1294 = turns(0.18f);
                                    let _e1295 = c_20;
                                    r_16 = (_e1294 * (_e1295 - vec2<f32>(0f, 2f)));
                                    let _e1309 = r_16;
                                    let _e1315 = sheet(_e1309, vec2<f32>(4.6f, 10f), 1.6f);
                                    piece((&o_7), vec3<f32>(0.99f, 0.93f, 0.8f), max(_e1315, -99f), 4.2f, 0f, 0f);
                                    let _e1328 = r_16;
                                    let _e1338 = oval((_e1328 - vec2<f32>(0f, -9.4f)), vec2<f32>(3f, 1.1f));
                                    let _e1339 = lid(_e1338);
                                    paints((&o_7), vec3<f32>(0.74f, 0.62f, 0.5f), _e1339);
                                    let _e1346 = r_16;
                                    let _e1357 = sheet((_e1346 - vec2<f32>(0f, 1f)), vec2<f32>(4.9f, 1.5f), 0.5f);
                                    piece((&o_7), vec3<f32>(0.94f, 0.36f, 0.32f), _e1357, 1.5f, 0f, 0.3f);
                                    let _e1367 = d_11;
                                    let _e1368 = lid(_e1367);
                                    paints((&o_7), vec3<f32>(0.34f, 0.74f, 0.64f), (_e1368 * 0.2f));
                                    let _e1373 = c_20;
                                    glow_1((&o_7), (_e1373 - vec2<f32>(-6.4f, -1f)), vec2<f32>(1.7f, 9f), 0.85f);
                                    let _e1388 = c_20;
                                    glow_1((&o_7), (_e1388 - vec2<f32>(6.6f, 6f)), vec2<f32>(1.2f, 4f), 0.45f);
                                    let _e1401 = c_20;
                                    glow_1((&o_7), (_e1401 - vec2<f32>(-1.9f, -20f)), vec2<f32>(1f, 5f), 0.7f);
                                }
                            } else {
                                {
                                    let _e1417 = global.air;
                                    let _e1418 = _e1417.xy;
                                    m_3 = (sin((vec4<f32>(0f, 0f, _e1418.x, _e1418.y).w * 1.6f)) * 3f);
                                    let _e1431 = q_9;
                                    let _e1432 = m_3;
                                    c_21 = (_e1431 - vec2<f32>(_e1432, -66f));
                                    let _e1439 = q_9;
                                    let _e1441 = q_9;
                                    let _e1449 = m_3;
                                    let _e1450 = q_9;
                                    thread = abs(((_e1439.x - (sin((_e1441.y * 0.07f)) * 2.4f)) - (_e1449 * clamp((-(_e1450.y) / 50f), 0f, 1f))));
                                    let _e1467 = thread;
                                    let _e1470 = q_9;
                                    let _e1476 = q_9;
                                    let _e1481 = lid(max((_e1467 - 0.7f), max((_e1470.y - 2f), (-46f - _e1476.y))));
                                    paints((&o_7), vec3<f32>(0.6f, 0.58f, 0.64f), _e1481);
                                    let _e1489 = r_17;
                                    let _e1492 = c_21;
                                    let _e1498 = c_21;
                                    let _e1507 = c_21;
                                    let _e1510 = c_21;
                                    piece((&o_7), (_e1489 * 0.9f), max(((abs(_e1492.x) - 1.4f) - (max(0f, (_e1498.y - 18.5f)) * 0.9f)), max((17.5f - _e1507.y), (_e1510.y - 22f))), 1.6f, 0f, 0.3f);
                                    let _e1521 = r_17;
                                    let _e1522 = c_21;
                                    let _e1526 = oval(_e1522, vec2<f32>(16.5f, 18.5f));
                                    let _e1527 = c_21;
                                    let _e1540 = cone(_e1527, vec3<f32>(0f, 8f, 9f), vec3<f32>(0f, 18f, 1.6f));
                                    let _e1542 = une(_e1526, _e1540, 5f);
                                    piece((&o_7), _e1521, _e1542, 17f, 0f, 0.9f);
                                    let _e1549 = turns(0.55f);
                                    let _e1550 = c_21;
                                    glow_1((&o_7), (_e1549 * (_e1550 - vec2<f32>(-6.5f, -8f))), vec2<f32>(3f, 6f), 0.75f);
                                    let _e1565 = global.more;
                                    if (_e1565.x <= 0f) {
                                        let _e1569 = o_7;
                                        let _e1571 = o_7;
                                        let _e1573 = r_17;
                                        let _e1579 = c_21;
                                        let _e1581 = c_21;
                                        let _e1588 = c_21;
                                        let _e1594 = oval(_e1588, vec2<f32>(15f, 17f));
                                        let _e1595 = lid(_e1594);
                                        let _e1597 = (_e1571.xyz + (((_e1573 * 0.16f) * smoothstep(-4f, 16f, (_e1579.y + (_e1581.x * 0.4f)))) * _e1595));
                                        o_7.x = _e1597.x;
                                        o_7.y = _e1597.y;
                                        o_7.z = _e1597.z;
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
    }
    let _e1604 = o_7;
    return _e1604;
}

fn behind(o_8: ptr<function, vec4<f32>>, p_30: vec2<f32>) {
    var p_31: vec2<f32>;
    var d_12: f32;
    var k_9: vec4<f32>;

    p_31 = p_30;
    let _e44 = global.carries;
    if (_e44.w > 0.5f) {
        {
            let _e48 = p_31;
            let _e61 = oval((_e48 - vec2<f32>(0f, -4f)), vec2<f32>(47f, 50f));
            let _e65 = p_31;
            d_12 = max((abs(_e61) - 3f), _e65.y);
            let _e74 = d_12;
            piece(o_8, vec3<f32>(0.24f, 0.26f, 0.36f), _e74, 3f, 0f, 0.8f);
        }
    }
    let _e79 = global.outside;
    if (((_e79.y > 0.04f) && false) && true) {
        {
            let _e99 = turns(-0f);
            let _e100 = p_31;
            let _e101 = global.clawD;
            let _e105 = umbrella((_e99 * (_e100 - _e101.xy)));
            k_9 = _e105;
            let _e108 = k_9;
            let _e110 = k_9;
            paints(o_8, _e108.xyz, _e110.w);
            return;
        }
    } else {
        return;
    }
}

fn furry(p_32: vec2<f32>, d_13: f32) -> f32 {
    var p_33: vec2<f32>;
    var d_14: f32;
    var a_26: f32;

    p_33 = p_32;
    d_14 = d_13;
    let _e45 = p_33;
    let _e47 = p_33;
    a_26 = atan2(_e45.y, _e47.x);
    let _e51 = d_14;
    let _e52 = a_26;
    let _e59 = a_26;
    return ((_e51 + (sin((_e52 * 13f)) * 0.5f)) + (sin(((_e59 * 29f) + 1f)) * 0.35f));
}

fn hat(o_9: ptr<function, vec4<f32>>, p_34: vec2<f32>) {
    var p_35: vec2<f32>;
    var red: vec3<f32> = vec3<f32>(0.88f, 0.19f, 0.22f);
    var white_1: vec3<f32> = vec3<f32>(1f, 0.98f, 0.95f);
    var before: vec4<f32>;
    var d_15: f32;
    var axis: vec2<f32>;
    var q_10: vec2<f32>;
    var ala: f32;
    var e_5: vec2<f32>;
    var l_2: vec3<f32> = vec3<f32>(0.46f, 0.38f, 0.78f);
    var c_22: vec3<f32> = vec3<f32>(0.92f, 0.86f, 1f);
    var k_10: f32;
    var s_8: f32;
    var strip: f32;
    var e_6: vec2<f32>;
    var m_4: f32;
    var changes: f32;
    var local_11: f32;

    p_35 = p_34;
    let _e44 = global.carries;
    if (_e44.x < 0.5f) {
        return;
    }
    let _e58 = (*o_9);
    before = _e58;
    let _e61 = global.eyes;
    let _e63 = global.eyes;
    axis = (_e61.zw - _e63.xy);
    let _e67 = axis;
    let _e69 = axis;
    let _e75 = turns(-(atan2(_e67.y, max(_e69.x, 1f))));
    let _e76 = p_35;
    let _e77 = global.eyes;
    let _e79 = global.eyes;
    q_10 = (_e75 * (_e76 - ((_e77.xy + _e79.zw) * 0.5f)));
    let _e88 = q_10;
    q_10.y = (_e88.y - 1f);
    let _e92 = q_10;
    let _e94 = q_10;
    let _e96 = q_10;
    ala = (_e92.y + ((_e94.x * _e96.x) * 0.0062f));
    let _e103 = global.carries;
    if (_e103.x < 1.5f) {
        {
            let _e107 = q_10;
            let _e122 = cone(_e107, vec3<f32>(0f, -6f, 21f), vec3<f32>(3f, -27f, 11.5f));
            let _e123 = q_10;
            let _e138 = cone(_e123, vec3<f32>(3f, -27f, 11f), vec3<f32>(19f, -36f, 6f));
            let _e140 = une(_e122, _e138, 10f);
            d_15 = _e140;
            let _e141 = d_15;
            let _e142 = q_10;
            let _e157 = cone(_e142, vec3<f32>(19f, -36f, 6f), vec3<f32>(31f, -27f, 3.4f));
            let _e159 = une(_e141, _e157, 6f);
            d_15 = _e159;
            let _e160 = d_15;
            let _e161 = ala;
            d_15 = max(_e160, (_e161 - 4f));
            let _e166 = red;
            let _e167 = d_15;
            let _e169 = q_10;
            let _e173 = q_10;
            let _e181 = q_10;
            let _e185 = q_10;
            let _e200 = q_10;
            piece(o_9, _e166, _e167, 13f, (((sin(((_e169.x * 0.2f) + (_e173.y * 0.3f))) * 0.8f) + (sin((((_e181.x * 0.1f) - (_e185.y * 0.42f)) + 1f)) * 0.6f)) * smoothstep(-6f, -20f, _e200.y)), 0.05f);
            let _e206 = q_10;
            e_5 = (_e206 - vec2<f32>(33f, -22f));
            let _e216 = white_1;
            let _e217 = e_5;
            let _e218 = e_5;
            let _e222 = furry(_e217, (length(_e218) - 7f));
            let _e224 = e_5;
            let _e227 = noise((_e224 * 1f));
            piece(o_9, _e216, _e222, 6.4f, ((_e227 - 0.5f) * 1.3f), 0f);
            let _e235 = white_1;
            let _e236 = q_10;
            let _e238 = ala;
            let _e247 = sheet(vec2<f32>(_e236.x, (_e238 - 3f)), vec2<f32>(26f, 6.2f), 5.8f);
            let _e248 = q_10;
            let _e251 = noise((_e248 * 0.8f));
            let _e258 = q_10;
            let _e261 = noise((_e258 * 0.95f));
            piece(o_9, _e235, (_e247 + ((_e251 - 0.5f) * 1.4f)), 5.6f, ((_e261 - 0.5f) * 1.4f), 0f);
        }
    } else {
        let _e268 = global.carries;
        if (_e268.x < 2.5f) {
            {
                let _e282 = q_10;
                let _e293 = oval((_e282 - vec2<f32>(0f, 1f)), vec2<f32>(23.5f, 32f));
                let _e294 = ala;
                d_15 = max(_e293, (_e294 - 3f));
                let _e300 = q_10;
                k_10 = sqrt(max(0.05f, (1f - pow(clamp((-(_e300.y) / 32f), 0f, 1f), 2f))));
                let _e314 = q_10;
                let _e316 = k_10;
                s_8 = (_e314.x / _e316);
                let _e319 = q_10;
                let _e323 = q_10;
                let _e325 = q_10;
                strip = ((_e319.y + 17f) + ((_e323.x * _e325.x) * 0.006f));
                let _e333 = l_2;
                let _e334 = c_22;
                let _e337 = strip;
                let _e344 = strip;
                let _e354 = d_15;
                let _e356 = s_8;
                let _e363 = q_10;
                let _e367 = s_8;
                piece(o_9, mix(_e333, _e334, vec3(max(smoothstep(1.9f, 1.2f, abs((_e337 - 1f))), (smoothstep(1.1f, 0.6f, abs((_e344 + 4.2f))) * 0.8f)))), _e354, 17f, ((abs(sin((_e356 * 0.52f))) * 1.5f) + (sin(((_e363.y * 1.2f) + (abs(sin((_e367 * 0.52f))) * 2f))) * 0.35f)), 0f);
                let _e381 = q_10;
                e_6 = (_e381 - vec2<f32>(0f, -35f));
                let _e391 = c_22;
                let _e392 = e_6;
                let _e393 = e_6;
                let _e397 = furry(_e392, (length(_e393) - 8.2f));
                let _e399 = e_6;
                let _e402 = noise((_e399 * 0.9f));
                piece(o_9, _e391, _e397, 7.4f, ((_e402 - 0.5f) * 1.6f), 0f);
                let _e414 = q_10;
                let _e416 = ala;
                let _e424 = sheet(vec2<f32>(_e414.x, (_e416 - 1.5f)), vec2<f32>(25f, 6.4f), 4.6f);
                let _e426 = q_10;
                piece(o_9, vec3<f32>(0.72f, 0.63f, 0.93f), _e424, 5.6f, (abs(sin((_e426.x * 0.66f))) * 1.3f), 0f);
            }
        } else {
            {
                let _e441 = q_10;
                let _e456 = cone(_e441, vec3<f32>(0f, -26f, 4.2f), vec3<f32>(3f, -37f, 2.8f));
                let _e457 = q_10;
                let _e472 = cone(_e457, vec3<f32>(3f, -37f, 2.8f), vec3<f32>(9f, -39f, 2.3f));
                let _e474 = une(_e456, _e472, 2f);
                let _e476 = q_10;
                piece(o_9, vec3<f32>(0.34f, 0.52f, 0.26f), _e474, 3.2f, (sin((_e476.y * 0.9f)) * 0.4f), 0.2f);
                let _e485 = q_10;
                let _e490 = q_10;
                let _e498 = oval(vec2<f32>((abs(_e485.x) - 11.5f), (_e490.y + 11f)), vec2<f32>(13.5f, 16.5f));
                let _e499 = q_10;
                let _e512 = oval((_e499 - vec2<f32>(0f, -11f)), vec2<f32>(13f, 18f));
                let _e514 = une(_e498, _e512, 2.5f);
                let _e517 = une(_e514, 1000f, 1f);
                d_15 = _e517;
                let _e523 = d_15;
                let _e525 = q_10;
                piece(o_9, vec3<f32>(1f, 0.54f, 0.16f), _e523, 13f, (abs(cos((_e525.x * 0.29f))) * 3f), 0.35f);
                let _e537 = turns(0.4f);
                let _e538 = q_10;
                glow_1(o_9, (_e537 * (_e538 - vec2<f32>(-11f, -19f))), vec2<f32>(3f, 6f), 0.35f);
            }
        }
    }
    let _e554 = p_35;
    let _e555 = global.eyes;
    let _e559 = p_35;
    let _e560 = global.eyes;
    m_4 = (min(length((_e554 - _e555.xy)), length((_e559 - _e560.zw))) - 14.4f);
    let _e568 = m_4;
    let _e569 = p_35;
    let _e570 = trunk(_e569);
    m_4 = max(_e568, _e570);
    let _e573 = (*o_9);
    let _e574 = before;
    changes = step(0.01f, distance(_e573, _e574));
    let _e578 = (*o_9);
    let _e580 = (*o_9);
    let _e586 = m_4;
    let _e589 = changes;
    let _e591 = global.more;
    if (_e591.x > 0f) {
        local_11 = 0f;
    } else {
        local_11 = 1f;
    }
    let _e598 = local_11;
    let _e601 = (_e580.xyz * (1f - (((0.34f * smoothstep(5f, 0f, _e586)) * _e589) * _e598)));
    (*o_9).x = _e601.x;
    (*o_9).y = _e601.y;
    (*o_9).z = _e601.z;
    let _e608 = (*o_9);
    let _e609 = before;
    let _e610 = m_4;
    let _e611 = lid(_e610);
    (*o_9) = mix(_e608, _e609, vec4(_e611));
    return;
}

fn worn(o_10: ptr<function, vec4<f32>>, p_36: vec2<f32>) {
    var p_37: vec2<f32>;
    var red_1: vec3<f32> = vec3<f32>(0.88f, 0.19f, 0.22f);
    var white_2: vec3<f32> = vec3<f32>(1f, 0.98f, 0.95f);
    var dark_1: vec3<f32> = vec3<f32>(0.16f, 0.17f, 0.25f);
    var blue_2: vec3<f32> = vec3<f32>(0.12f, 0.54f, 0.58f);
    var g_4: vec2<f32>;
    var q_11: vec2<f32>;
    var b_12: f32;
    var i_4: i32 = 0i;
    var s_9: f32;
    var local_12: vec3<f32>;
    var r_18: vec2<f32>;
    var d_16: f32;
    var q_12: vec2<f32>;
    var a_27: f32;
    var b_13: f32;
    var l_3: f32;
    var bridge: f32;
    var local_13: vec2<f32>;
    var q_13: vec2<f32>;
    var u_2: vec2<f32>;
    var v_4: vec2<f32>;
    var a_28: f32;
    var b_14: f32;
    var l_4: f32;
    var local_14: vec2<f32>;
    var q_14: vec2<f32>;

    p_37 = p_36;
    let _e64 = global.looks;
    g_4 = (_e64.xy * vec2<f32>(1.5f, 1f));
    let _e72 = global.carries;
    if (_e72.z > 0.5f) {
        {
            let _e77 = turns(0.14f);
            let _e78 = p_37;
            q_11 = (_e77 * (_e78 - vec2<f32>(20f, 36f)));
            let _e87 = q_11;
            let _e91 = q_11;
            b_12 = (sin(((_e87.y * 1.5f) + (abs((fract((_e91.x * 0.28f)) - 0.5f)) * 5f))) * 0.2f);
            loop {
                let _e108 = i_4;
                if !((_e108 < 4i)) {
                    break;
                }
                {
                    let _e115 = i_4;
                    s_9 = ((f32(_e115) * 3.4f) - 5.1f);
                    let _e123 = i_4;
                    if ((_e123 % 2i) == 0i) {
                        let _e128 = blue_2;
                        local_12 = _e128;
                    } else {
                        let _e129 = white_2;
                        local_12 = _e129;
                    }
                    let _e131 = local_12;
                    let _e132 = q_11;
                    let _e133 = s_9;
                    let _e138 = s_9;
                    let _e144 = cone(_e132, vec3<f32>(_e133, 10f, 1.3f), vec3<f32>((_e138 + 0.5f), 15.5f, 1f));
                    piece(o_10, _e131, _e144, 1.2f, 0f, 0f);
                }
                continuing {
                    let _e112 = i_4;
                    i_4 = (_e112 + 1i);
                }
            }
            let _e150 = blue_2;
            let _e151 = white_2;
            let _e154 = q_11;
            let _e167 = q_11;
            let _e173 = sheet(_e167, vec2<f32>(6.8f, 11f), 2.6f);
            let _e175 = b_12;
            piece(o_10, mix(_e150, _e151, vec3(smoothstep(0.4f, 0.6f, (abs((fract((_e154.y / 9f)) - 0.5f)) * 2f)))), _e173, 4.5f, _e175, 0f);
            let _e178 = p_37;
            let _e180 = p_37;
            let _e184 = p_37;
            let _e186 = p_37;
            r_18 = vec2<f32>(_e178.x, ((_e180.y - 25f) + ((_e184.x * _e186.x) * 0.0045f)));
            let _e194 = r_18;
            let _e200 = sheet(_e194, vec2<f32>(44f, 6.6f), 6f);
            d_16 = _e200;
            let _e203 = blue_2;
            let _e204 = white_2;
            let _e207 = p_37;
            let _e222 = d_16;
            let _e224 = r_18;
            let _e228 = r_18;
            let _e242 = r_18;
            let _e246 = r_18;
            piece(o_10, mix(_e203, _e204, vec3(smoothstep(0.4f, 0.6f, (abs((fract(((_e207.x / 18f) + 0.25f)) - 0.5f)) * 2f)))), _e222, 6.4f, ((sin(((_e224.x * 1.3f) + (abs((fract((_e228.y * 0.28f)) - 0.5f)) * 5f))) * 0.22f) + (sin(((_e242.y * 0.8f) + (_e246.x * 0.05f))) * 0.5f)), 0f);
            let _e258 = blue_2;
            let _e259 = p_37;
            let _e270 = oval((_e259 - vec2<f32>(19f, 27f)), vec2<f32>(8.5f, 7f));
            let _e273 = une(_e270, 99f, 1f);
            let _e275 = p_37;
            let _e277 = p_37;
            piece(o_10, _e258, _e273, 6f, (sin(((_e275.x - _e277.y) * 1.1f)) * 0.4f), 0f);
        }
    }
    let _e287 = global.carries;
    if (_e287.w > 0.5f) {
        {
            let _e291 = p_37;
            let _e296 = p_37;
            q_12 = vec2<f32>((abs(_e291.x) - 45.5f), (_e296.y - 2f));
            let _e307 = q_12;
            let _e318 = sheet((_e307 + vec2<f32>(4.6f, 0f)), vec2<f32>(4f, 13f), 3.8f);
            piece(o_10, vec3<f32>(0.24f, 0.26f, 0.36f), _e318, 3.6f, 0f, 0.3f);
            let _e328 = q_12;
            let _e339 = sheet((_e328 - vec2<f32>(1f, 0f)), vec2<f32>(6.4f, 11.5f), 6f);
            piece(o_10, vec3<f32>(1f, 0.46f, 0.4f), _e339, 6f, 0f, 0.8f);
            let _e349 = q_12;
            let _e360 = sheet((_e349 - vec2<f32>(2.4f, 0f)), vec2<f32>(2.6f, 6f), 2.5f);
            piece(o_10, vec3<f32>(1f, 0.8f, 0.74f), _e360, 2.2f, 0f, 0.6f);
        }
    }
    let _e365 = global.carries;
    if (_e365.y > 1.5f) {
        {
            let _e369 = p_37;
            let _e370 = global.eyes;
            let _e373 = g_4;
            a_27 = (length(((_e369 - _e370.xy) - _e373)) - 12.6f);
            let _e379 = p_37;
            let _e380 = global.eyes;
            let _e383 = g_4;
            b_13 = (length(((_e379 - _e380.zw) - _e383)) - 12.6f);
            let _e389 = a_27;
            let _e390 = b_13;
            l_3 = min(_e389, _e390);
            let _e393 = p_37;
            let _e394 = global.eyes;
            let _e396 = global.eyes;
            let _e402 = g_4;
            let _e420 = l_3;
            let _e422 = p_37;
            let _e424 = global.eyes;
            let _e426 = global.eyes;
            let _e432 = g_4;
            bridge = max((abs((length(((((_e393 - ((_e394.xy + _e396.zw) * 0.5f)) - _e402) - vec2<f32>(0f, 3f)) * vec2<f32>(0.8f, 1f))) - 6f)) - 1.4f), max(-(_e420), ((_e422.y - ((_e424.y + _e426.w) * 0.5f)) - _e432.y)));
            let _e442 = l_3;
            let _e443 = lid(_e442);
            paints(o_10, vec3(1f), (_e443 * 0.16f));
            let _e447 = p_37;
            let _e448 = a_27;
            let _e449 = b_13;
            if (_e448 < _e449) {
                let _e451 = global.eyes;
                local_13 = _e451.xy;
            } else {
                let _e453 = global.eyes;
                local_13 = _e453.zw;
            }
            let _e456 = local_13;
            let _e458 = g_4;
            q_13 = ((_e447 - _e456) - _e458);
            let _e465 = l_3;
            let _e468 = q_13;
            let _e470 = q_13;
            let _e481 = lid(max((_e465 + 2.4f), (abs(((_e468.x + (_e470.y * 0.7f)) + 8f)) - 1.2f)));
            paints(o_10, vec3(1f), (_e481 * 0.55f));
            let _e490 = l_3;
            let _e494 = bridge;
            piece(o_10, vec3<f32>(0.95f, 0.72f, 0.32f), min((abs(_e490) - 1.7f), _e494), 1.7f, 0f, 0.9f);
            return;
        }
    } else {
        let _e500 = global.carries;
        if (_e500.y > 0.5f) {
            {
                let _e504 = p_37;
                let _e505 = global.eyes;
                let _e508 = g_4;
                u_2 = ((_e504 - _e505.xy) - _e508);
                let _e511 = p_37;
                let _e512 = global.eyes;
                let _e515 = g_4;
                v_4 = ((_e511 - _e512.zw) - _e515);
                let _e518 = u_2;
                let _e523 = sheet(_e518, vec2<f32>(12.6f, 9.6f), 6.5f);
                let _e524 = u_2;
                let _e535 = oval((_e524 - vec2<f32>(-1f, 2f)), vec2<f32>(11.4f, 10.6f));
                let _e537 = une(_e523, _e535, 3f);
                a_28 = _e537;
                let _e539 = v_4;
                let _e544 = sheet(_e539, vec2<f32>(12.6f, 9.6f), 6.5f);
                let _e545 = v_4;
                let _e555 = oval((_e545 - vec2<f32>(1f, 2f)), vec2<f32>(11.4f, 10.6f));
                let _e557 = une(_e544, _e555, 3f);
                b_14 = _e557;
                let _e559 = a_28;
                let _e560 = b_14;
                l_4 = min(_e559, _e560);
                let _e564 = dark_1;
                let _e565 = l_4;
                let _e568 = p_37;
                let _e569 = global.eyes;
                let _e571 = g_4;
                let _e580 = global.eyes;
                let _e582 = g_4;
                let _e593 = stick(_e568, ((_e569.xy + _e571) + vec2<f32>(9f, -4f)), ((_e580.zw + _e582) + vec2<f32>(-9f, -4f)), 2f);
                piece(o_10, _e564, min((_e565 - 1.3f), _e593), 2.2f, 0f, 0.8f);
                let _e599 = a_28;
                let _e600 = b_14;
                if (_e599 < _e600) {
                    let _e602 = u_2;
                    local_14 = _e602;
                } else {
                    let _e603 = v_4;
                    local_14 = _e603;
                }
                let _e605 = local_14;
                q_14 = _e605;
                let _e619 = q_14;
                let _e624 = l_4;
                let _e627 = lid((_e624 + 1.2f));
                paints(o_10, mix(vec3<f32>(0.1f, 0.2f, 0.32f), vec3<f32>(0.98f, 0.56f, 0.42f), vec3(smoothstep(-6f, 12f, _e619.y))), _e627);
                let _e632 = turns(-0.55f);
                let _e633 = q_14;
                glow_1(o_10, (_e632 * (_e633 - vec2<f32>(-4.5f, -4f))), vec2<f32>(6.5f, 2f), 0.75f);
                let _e650 = turns(-0.55f);
                let _e651 = q_14;
                glow_1(o_10, (_e650 * (_e651 - vec2<f32>(-1f, 0.2f))), vec2<f32>(5f, 1f), 0.45f);
                return;
            }
        } else {
            return;
        }
    }
}

fn book(o_11: ptr<function, vec4<f32>>, p_38: vec2<f32>) {
    var p_39: vec2<f32>;
    var c_23: vec2<f32>;
    var x: f32;
    var y_2: f32;
    var t_6: f32;
    var covers: vec3<f32> = vec3<f32>(0.12f, 0.5f, 0.55f);
    var sheets: vec3<f32> = vec3<f32>(1f, 0.96f, 0.86f);
    var gold_1: vec3<f32> = vec3<f32>(0.98f, 0.78f, 0.38f);
    var a_29: vec2<f32> = vec2<f32>(0f, -12f);
    var b_15: vec2<f32>;
    var m_5: vec2<f32>;
    var d_17: f32;
    var m_6: f32;
    var e_7: vec2<f32>;
    var a_30: f32;

    p_39 = p_38;
    let _e44 = p_39;
    c_23 = (_e44 - vec2<f32>(0f, 25f));
    let _e52 = c_23;
    x = abs(_e52.x);
    let _e56 = c_23;
    let _e58 = x;
    let _e62 = x;
    let _e63 = x;
    y_2 = ((_e56.y - (_e58 * 0.13f)) + ((_e62 * _e63) * 0.0012f));
    let _e71 = global.air;
    let _e72 = _e71.xy;
    t_6 = vec4<f32>(0f, 0f, _e72.x, _e72.y).x;
    let _e96 = sheets;
    let _e97 = x;
    let _e100 = y_2;
    let _e103 = x;
    let _e115 = sheet(vec2<f32>((_e97 - 13.4f), ((_e100 + 2.6f) + (sin((_e103 * 0.12f)) * 1f))), vec2<f32>(13.4f, 13.4f), 1.6f);
    let _e117 = y_2;
    piece(o_11, _e96, _e115, 3f, (sin(((_e117 + 2.6f) * 3f)) * 0.25f), 0f);
    let _e127 = t_6;
    let _e130 = t_6;
    if ((_e127 > 0.01f) && (_e130 < 0.99f)) {
        {
            let _e141 = a_29;
            let _e142 = t_6;
            let _e149 = t_6;
            b_15 = (_e141 + vec2<f32>((cos((_e142 * PI)) * 23f), (-4f - (sin((_e149 * PI)) * 15f))));
            let _e158 = a_29;
            let _e159 = b_15;
            m_5 = (mix(_e158, _e159, vec2(0.5f)) + vec2<f32>(0f, -3.5f));
            let _e171 = sheets;
            let _e172 = c_23;
            let _e173 = a_29;
            let _e174 = m_5;
            let _e176 = stick(_e172, _e173, _e174, 1.5f);
            let _e177 = c_23;
            let _e178 = m_5;
            let _e179 = b_15;
            let _e181 = stick(_e177, _e178, _e179, 1.3f);
            piece(o_11, _e171, min(_e176, _e181), 1.5f, 0f, 0f);
        }
    }
    let _e187 = x;
    let _e190 = y_2;
    let _e198 = sheet(vec2<f32>((_e187 - 14.8f), (_e190 - 0.6f)), vec2<f32>(14.8f, 13.4f), 2.8f);
    d_17 = _e198;
    let _e201 = covers;
    let _e202 = d_17;
    let _e204 = c_23;
    let _e207 = noise((_e204 * 0.9f));
    let _e214 = x;
    piece(o_11, _e201, _e202, 3.4f, (((_e207 - 0.5f) * 0.5f) - (smoothstep(1.4f, 0f, abs((_e214 - 3.6f))) * 1.2f)), 0.25f);
    let _e224 = x;
    let _e227 = y_2;
    let _e235 = sheet(vec2<f32>((_e224 - 16.6f), (_e227 - 0.6f)), vec2<f32>(9.4f, 9.2f), 2f);
    m_6 = (abs(_e235) - 0.7f);
    let _e241 = gold_1;
    let _e242 = m_6;
    let _e243 = d_17;
    piece(o_11, _e241, max(_e242, (_e243 + 1f)), 0.8f, 0f, 0.8f);
    let _e251 = c_23;
    let _e255 = y_2;
    e_7 = vec2<f32>((_e251.x - 16.6f), (_e255 + 0.4f));
    let _e260 = e_7;
    let _e262 = e_7;
    a_30 = atan2(_e260.x, -(_e262.y));
    let _e267 = c_23;
    if (_e267.x > 0f) {
        let _e272 = gold_1;
        let _e273 = e_7;
        let _e278 = a_30;
        piece(o_11, _e272, (((length(_e273) - 3.6f) - (1.4f * cos((_e278 * 5f)))) * 0.8f), 1.6f, 0f, 0.8f);
        return;
    } else {
        return;
    }
}

fn floats(o_12: ptr<function, vec4<f32>>, p0_: vec2<f32>, p_40: vec2<f32>) {
    var p0_1: vec2<f32>;
    var p_41: vec2<f32>;
    var r_19: f32;
    var q_15: vec2<f32>;
    var d_18: f32;

    p0_1 = p0_;
    p_41 = p_40;
    let _e48 = global.air;
    let _e49 = _e48.xy;
    if (vec4<f32>(0f, 0f, _e49.x, _e49.y).z > 0.01f) {
        {
            let _e62 = global.air;
            let _e63 = _e62.xy;
            r_19 = (4f + (9f * vec4<f32>(0f, 0f, _e63.x, _e63.y).z));
            let _e73 = p_41;
            let _e74 = global.eyes;
            let _e78 = r_19;
            let _e83 = r_19;
            q_15 = ((_e73 - _e74.zw) - vec2<f32>((4f + (_e78 * 0.8f)), (9f - (_e83 * 0.4f))));
            let _e90 = q_15;
            let _e92 = r_19;
            d_18 = (length(_e90) - _e92);
            let _e100 = d_18;
            let _e101 = lid(_e100);
            paints(o_12, vec3<f32>(0.78f, 0.93f, 1f), (_e101 * 0.5f));
            let _e109 = d_18;
            let _e115 = lid((abs((_e109 + 0.8f)) - 0.8f));
            paints(o_12, vec3(1f), (_e115 * 0.8f));
            let _e123 = q_15;
            let _e124 = r_19;
            let _e130 = r_19;
            let _e134 = lid((length((_e123 + vec2((_e124 * 0.38f)))) - (_e130 * 0.18f)));
            paints(o_12, vec3(1f), (_e134 * 0.95f));
            return;
        }
    } else {
        return;
    }
}

fn main_1() {
    var p0_2: vec2<f32>;
    var o_13: vec4<f32> = vec4(0f);
    var base: vec3<f32>;
    var s_10: f32;
    var local_15: f32;
    var a_31: f32;
    var p_42: vec2<f32>;
    var d_19: f32;
    var n_4: vec2<f32>;
    var n_5: vec2<f32>;
    var den: f32;
    var light: f32;
    var local_16: f32;
    var g_5: vec2<f32>;
    var m_7: f32;
    var local_17: f32;
    var i_5: i32 = 0i;
    var local_18: f32;
    var t_7: f32;
    var local_19: f32;
    var l_5: f32;
    var local_20: vec4<f32>;
    var g_6: vec4<f32>;
    var local_21: f32;
    var thing: f32;
    var local_22: f32;
    var local_23: f32;
    var k_11: vec4<f32>;
    var n_6: vec2<f32>;

    let _e41 = global.zone;
    let _e43 = qt_TexCoord0_1;
    let _e44 = global.zone;
    p0_2 = (_e41.xy + (_e43 * _e44.zw));
    let _e49 = global.stride;
    AA = (_e49 * 1.15f);
    let _e52 = p0_2;
    let _e53 = dpdx(_e52);
    let _e54 = p0_2;
    let _e55 = dpdy(_e54);
    let _e56 = turnback(_e53, _e55);
    J = _e56;
    let _e57 = global.more;
    if (_e57.x > 0f) {
        {
            let _e61 = p0_2;
            let _e62 = global.more;
            let _e70 = global.more;
            p0_2 = ((floor((_e61 / vec2(_e62.x))) + vec2(0.5f)) * _e70.x);
            AA = 0.02f;
        }
    }
    let _e78 = global.color;
    base = _e78.xyz;
    let _e81 = global.outside;
    if (_e81.w > 0.01f) {
        {
            let _e85 = p0_2;
            let _e86 = global.pose;
            let _e93 = global.pose;
            let _e102 = global.pose;
            let _e109 = oval((_e85 - vec2<f32>(_e86.x, 52f)), (vec2<f32>((46f + (_e93.w * 30f)), 6.5f) * (1f + (min(0f, _e102.y) * 0.004f))));
            s_10 = _e109;
            let _e111 = global.more;
            if (_e111.x > 0f) {
                let _e115 = s_10;
                local_15 = (step(_e115, 0f) * 0.22f);
            } else {
                let _e123 = s_10;
                local_15 = (smoothstep(5f, -7f, _e123) * 0.3f);
            }
            let _e128 = local_15;
            a_31 = _e128;
            let _e135 = a_31;
            let _e136 = global.outside;
            paints((&o_13), vec3<f32>(0.02f, 0.06f, 0.1f), (_e135 * _e136.w));
        }
    }
    let _e140 = p0_2;
    let _e141 = toBody(_e140);
    p_42 = _e141;
    let _e144 = p_42;
    behind((&o_13), _e144);
    let _e147 = global.outside;
    if (_e147.z > 0.02f) {
        {
            let _e151 = p0_2;
            let _e152 = paws(_e151);
            d_19 = _e152;
            let _e153 = d_19;
            let _e154 = AA;
            if (_e153 < _e154) {
                {
                    let _e156 = p0_2;
                    let _e162 = paws((_e156 + vec2<f32>(1.2f, 0f)));
                    let _e163 = p0_2;
                    let _e169 = paws((_e163 + vec2<f32>(0f, 1.2f)));
                    let _e171 = d_19;
                    n_4 = normalize(((vec2<f32>(_e162, _e169) - vec2(_e171)) + vec2(0.00001f)));
                    let _e180 = base;
                    let _e186 = d_19;
                    let _e187 = n_4;
                    let _e189 = p_42;
                    let _e190 = models((_e180 * vec3<f32>(0.84f, 0.76f, 0.8f)), _e186, _e187, 5f, _e189);
                    let _e191 = d_19;
                    let _e192 = lid(_e191);
                    paints((&o_13), _e190, _e192);
                }
            }
        }
    }
    let _e194 = p_42;
    let _e195 = trunk(_e194);
    d_19 = _e195;
    let _e196 = d_19;
    let _e197 = AA;
    if (_e196 < _e197) {
        {
            let _e199 = p_42;
            let _e206 = trunk((_e199 + vec2<f32>(3f, 0f)));
            let _e207 = p_42;
            let _e214 = trunk((_e207 + vec2<f32>(0f, 3f)));
            let _e216 = d_19;
            n_5 = normalize(((vec2<f32>(_e206, _e214) - vec2(_e216)) + vec2(0.00001f)));
            let _e225 = base;
            let _e226 = d_19;
            let _e227 = n_5;
            let _e229 = p_42;
            let _e230 = models(_e225, _e226, _e227, 21f, _e229);
            let _e231 = d_19;
            let _e232 = lid(_e231);
            paints((&o_13), _e230, _e232);
        }
    }
    let _e234 = d_19;
    let _e235 = lid(_e234);
    den = _e235;
    let _e238 = base;
    light = step(0.72f, dot(_e238, vec3(0.33f)));
    let _e249 = base;
    let _e256 = p_42;
    let _e257 = global.looks;
    let _e270 = oval((_e256 - vec2<f32>((_e257.x * 2f), 33f)), vec2<f32>(27f, 13f));
    let _e274 = den;
    let _e276 = global.more;
    if (_e276.x > 0f) {
        local_16 = 0f;
    } else {
        local_16 = 1f;
    }
    let _e283 = local_16;
    paints((&o_13), mix(vec3<f32>(1f, 0.93f, 0.86f), _e249, vec3(0.42f)), (((smoothstep(6f, -10f, _e270) * 0.55f) * _e274) * _e283));
    let _e286 = global.faceSet;
    if (_e286.z > 0.01f) {
        {
            let _e290 = global.looks;
            g_5 = (_e290.xy * vec2<f32>(4f, 2f));
            let _e299 = p_42;
            let _e300 = g_5;
            let _e313 = oval(((_e299 - _e300) - vec2<f32>(-27f, 5f)), vec2<f32>(7.5f, 5f));
            let _e314 = p_42;
            let _e315 = g_5;
            let _e327 = oval(((_e314 - _e315) - vec2<f32>(27f, 5f)), vec2<f32>(7.5f, 5f));
            m_7 = min(_e313, _e327);
            let _e339 = light;
            let _e342 = global.more;
            if (_e342.x > 0f) {
                let _e346 = m_7;
                local_17 = step(_e346, 0f);
            } else {
                let _e352 = m_7;
                local_17 = smoothstep(3f, -3f, _e352);
            }
            let _e355 = local_17;
            let _e358 = global.faceSet;
            let _e361 = den;
            paints((&o_13), mix(vec3<f32>(1f, 0.42f, 0.46f), vec3<f32>(1f, 0.6f, 0.64f), vec3(_e339)), (((_e355 * 0.6f) * _e358.z) * _e361));
        }
    }
    let _e365 = p_42;
    hat((&o_13), _e365);
    let _e368 = p_42;
    let _e369 = global.eyes;
    let _e371 = global.looks;
    eye((&o_13), _e368, _e369.xy, _e371.z, 1f);
    let _e376 = p_42;
    let _e377 = global.eyes;
    let _e379 = global.looks;
    eye((&o_13), _e376, _e377.zw, _e379.w, -1f);
    let _e385 = p_42;
    lips((&o_13), _e385);
    let _e388 = p_42;
    worn((&o_13), _e388);
    if false {
        let _e399 = p_42;
        book((&o_13), _e399);
    }
    loop {
        let _e403 = i_5;
        if !((_e403 < 2i)) {
            break;
        }
        {
            let _e410 = i_5;
            if (_e410 == 0i) {
                let _e413 = global.outside;
                local_18 = _e413.x;
            } else {
                let _e415 = global.outside;
                local_18 = _e415.y;
            }
            let _e418 = local_18;
            t_7 = _e418;
            let _e420 = i_5;
            if (_e420 == 0i) {
                local_19 = -1f;
            } else {
                local_19 = 1f;
            }
            let _e427 = local_19;
            l_5 = _e427;
            let _e429 = i_5;
            if (_e429 == 0i) {
                let _e432 = global.clawI;
                local_20 = _e432;
            } else {
                let _e433 = global.clawD;
                local_20 = _e433;
            }
            let _e435 = local_20;
            g_6 = _e435;
            let _e437 = t_7;
            if (_e437 < 0.04f) {
                continue;
            }
            let _e440 = i_5;
            if (_e440 == 0i) {
                local_21 = 0f;
            } else {
                local_21 = 0f;
            }
            let _e450 = local_21;
            thing = _e450;
            let _e452 = thing;
            let _e453 = i_5;
            if (_e453 == 0i) {
                local_22 = 0.5f;
            } else {
                local_22 = 1.5f;
            }
            let _e459 = local_22;
            let _e461 = thing;
            if ((_e452 > _e459) && (abs((_e461 - 9f)) > 0.5f)) {
                {
                    let _e468 = i_5;
                    if (_e468 == 0i) {
                        local_23 = -0f;
                    } else {
                        local_23 = -0f;
                    }
                    let _e480 = local_23;
                    let _e481 = turns(_e480);
                    let _e482 = p_42;
                    let _e483 = g_6;
                    let _e487 = thing;
                    let _e488 = inHand((_e481 * (_e482 - _e483.xy)), _e487);
                    k_11 = _e488;
                    let _e491 = k_11;
                    let _e493 = k_11;
                    paints((&o_13), _e491.xyz, _e493.w);
                }
            }
            let _e496 = p_42;
            let _e497 = g_6;
            let _e498 = t_7;
            let _e499 = l_5;
            let _e500 = claw(_e496, _e497, _e498, _e499);
            d_19 = _e500;
            let _e501 = global.more;
            if (_e501.x <= 0f) {
                let _e505 = o_13;
                let _e507 = o_13;
                let _e509 = o_13;
                let _e515 = p_42;
                let _e522 = g_6;
                let _e523 = t_7;
                let _e524 = l_5;
                let _e525 = claw((_e515 - vec2<f32>(1f, 3f)), _e522, _e523, _e524);
                let _e529 = p_42;
                let _e530 = trunk(_e529);
                let _e535 = mix(_e507.xyz, (_e509.xyz * 0.72f), vec3(((smoothstep(7f, 0f, _e525) * 0.55f) * step(_e530, 0f))));
                o_13.x = _e535.x;
                o_13.y = _e535.y;
                o_13.z = _e535.z;
            }
            let _e542 = d_19;
            let _e543 = AA;
            if (_e542 < _e543) {
                {
                    let _e545 = p_42;
                    let _e552 = g_6;
                    let _e553 = t_7;
                    let _e554 = l_5;
                    let _e555 = claw((_e545 + vec2<f32>(3f, 0f)), _e552, _e553, _e554);
                    let _e556 = p_42;
                    let _e563 = g_6;
                    let _e564 = t_7;
                    let _e565 = l_5;
                    let _e566 = claw((_e556 + vec2<f32>(0f, 3f)), _e563, _e564, _e565);
                    let _e568 = d_19;
                    n_6 = normalize(((vec2<f32>(_e555, _e566) - vec2(_e568)) + vec2(0.00001f)));
                    let _e577 = base;
                    let _e578 = base;
                    let _e587 = d_19;
                    let _e588 = n_6;
                    let _e590 = t_7;
                    let _e592 = p_42;
                    let _e593 = models(mix(_e577, (_e578 * vec3<f32>(1.02f, 0.93f, 0.92f)), vec3(0.8f)), _e587, _e588, (9.5f * _e590), _e592);
                    let _e594 = d_19;
                    let _e595 = lid(_e594);
                    paints((&o_13), _e593, _e595);
                }
            }
        }
        continuing {
            let _e407 = i_5;
            i_5 = (_e407 + 1i);
        }
    }
    let _e598 = p0_2;
    let _e599 = p_42;
    floats((&o_13), _e598, _e599);
    if false {
        let _e607 = o_13;
        let _e612 = p0_2;
        let _e615 = AA;
        o_13.w = (_e607.w * clamp((((0f - _e612.y) / _e615) + 0.5f), 0f, 1f));
    }
    let _e623 = o_13;
    let _e625 = o_13;
    let _e627 = (_e623.xyz * _e625.w);
    let _e628 = o_13;
    fragColor = (vec4<f32>(_e627.x, _e627.y, _e627.z, _e628.w) * qt_Opacity);
    return;
}

@fragment
fn fs_main(in: RuneShaderIn) -> @location(0) vec4<f32> {
    global.stride = u_rune.params[1].z / u_rune.pixel_size.x;
    global.more = u_rune.params[0];
    global.zone = u_rune.params[1];
    global.color = u_rune.params[2];
    global.air = u_rune.params[3];
    global.pose = u_rune.params[4];
    global.eyes = u_rune.params[5];
    global.looks = u_rune.params[6];
    global.faceSet = u_rune.params[7];
    global.mouth = u_rune.params[8];
    global.clawI = u_rune.params[9];
    global.clawD = u_rune.params[10];
    global.outside = u_rune.params[11];
    global.feet1_ = u_rune.params[12];
    global.feet2_ = u_rune.params[13];
    global.feet3_ = u_rune.params[14];
    global.carries = u_rune.params[15];
    qt_TexCoord0_1 = in.uv;
    main_1();
    return fragColor;
}
