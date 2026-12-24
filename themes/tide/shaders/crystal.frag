#version 440
// Liquid glass: up to six droplets that merge as they get close, with the background refracted at the edge.
layout(location = 0) in vec2 qt_TexCoord0;
layout(location = 0) out vec4 fragColor;
layout(std140, binding = 0) uniform buf {
    mat4 qt_Matrix;
    float qt_Opacity;
    float melt;      // distance at which two droplets merge
    float bevel;       // curved edge width
    float thin;        // 1: color refraction and 13-sample blur
    vec2 zone;         // size of this piece
    vec2 origin;       // where it is on the screen
    vec2 monitor;
    vec2 image;       // background image size
    vec4 tint;
    vec4 g0; vec4 g1; vec4 g2; vec4 g3; vec4 g4; vec4 g5;   // x, y, width, height
    vec4 ra; vec4 rb;  // radios
};
layout(binding = 1) uniform sampler2D background;

float box(vec2 p, vec4 g, float r) {
    if (g.z < 1.0 || g.w < 1.0) return 1e4;
    vec2 q = abs(p - g.xy - g.zw * .5) - g.zw * .5 + min(r, min(g.z, g.w) * .5);
    return min(max(q.x, q.y), 0.0) + length(max(q, 0.0)) - min(r, min(g.z, g.w) * .5);
}
float une(float a, float b) {
    float h = max(melt - abs(a - b), 0.0) / max(melt, .001);
    return min(a, b) - h * h * melt * .25;
}
float shape(vec2 p) {
    float d = box(p, g0, ra.x);
    d = une(d, box(p, g1, ra.y));
    d = une(d, box(p, g2, ra.z));
    d = une(d, box(p, g3, ra.w));
    d = une(d, box(p, g4, rb.x));
    return une(d, box(p, g5, rb.y));
}
vec3 looks(vec2 p, float level) {
    // The image covers the screen by cropping, like PreserveAspectCrop
    float e = max(monitor.x / image.x, monitor.y / image.y);
    vec2 uv = ((origin + p - monitor * .5) / e + image * .5) / image;
    return textureLod(background, clamp(uv, .002, .998), level).rgb;
}
vec3 veiled(vec2 p, float level, float stride) {
    vec3 c = looks(p, level) * .28;
    c += (looks(p + vec2(stride, 0), level) + looks(p - vec2(stride, 0), level) + looks(p + vec2(0, stride), level) + looks(p - vec2(0, stride), level)) * .11;
    vec2 k = vec2(stride, -stride) * 1.3;
    c += (looks(p + k.xx, level) + looks(p + k.xy, level) + looks(p + k.yx, level) + looks(p + k.yy, level)) * .07;
    return c;
}
void main() {
    vec2 p = qt_TexCoord0 * zone;
    float d = shape(p);
    float inside = smoothstep(.7, -.7, d);
    // Short, tinted shadow, not gray
    float shadow = .26 * exp(-max(shape(p - vec2(0, 5)), 0.0) / 9.0) * (1.0 - inside);
    vec4 outside = vec4(vec3(.02, .12, .18) * shadow, shadow);
    if (inside <= 0.0) { fragColor = outside * qt_Opacity; return; }

    vec2 n = vec2(shape(p + vec2(1, 0)) - shape(p - vec2(1, 0)), shape(p + vec2(0, 1)) - shape(p - vec2(0, 1)));
    n /= max(length(n), .001);
    float t = clamp(-d / bevel, 0.0, 1.0);
    float curve = pow(1.0 - t, 2.4);             // how much the glass slopes
    vec2 folds = -n * curve * bevel * 2.3;
    float level = mix(3.6, 1.2, curve);
    vec3 c;
    if (thin > .5) {
        c.r = veiled(p + folds * .90, level, 7.0).r;
        c.g = veiled(p + folds, level, 7.0).g;
        c.b = veiled(p + folds * 1.12, level, 7.0).b;
    } else c = veiled(p + folds, level, 7.0);
    float gray = dot(c, vec3(.3, .59, .11));
    c = clamp(mix(vec3(gray), c, 1.35), 0.0, 1.0);
    c = mix(c, tint.rgb, tint.a * (1.0 - curve * .55));
    // Light from top-left; the opposite edge returns a softer reflection
    float rim = smoothstep(-2.4, -.4, d);
    float glow = dot(n, normalize(vec2(-.55, -.83)));
    c += rim * (pow(max(glow, 0.0), 1.6) * .75 + pow(max(-glow, 0.0), 3.0) * .42 + .10);
    c += curve * max(glow, 0.0) * .10;
    c -= curve * max(-glow, 0.0) * .06;
    fragColor = (vec4(min(c, 1.0), 1.0) * inside + outside * (1.0 - inside)) * qt_Opacity;
}
