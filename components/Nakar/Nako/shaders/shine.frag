#version 440
// Heart and star eyes. Separate from crab.frag so the everyday draw starts faster: loaded the first time it is used.
layout(location = 0) in vec2 qt_TexCoord0;
layout(location = 0) out vec4 fragColor;
layout(std140, binding = 0) uniform buf {
    mat4 qt_Matrix;
    float qt_Opacity;
    float stride;        // units per screen pixel
    float grid;        // 0: smooth. Otherwise, units per pixel block
    float shape;       // 5 heart, 6 star
    float late_;       // va latiendo
    float opened;     // eyelid
    float spin;
};
const float PI = 3.14159265;
float AA;
vec4 o = vec4(0);
float lid(float d) { return clamp(.5 - d / AA, 0.0, 1.0); }
void paints(vec3 c, float a) { float t = a + o.a * (1.0 - a); o.rgb = t > .0001 ? mix(o.rgb, c, a / t) : c; o.a = t; }
void main() {
    vec2 q = (qt_TexCoord0 - .5) * 32.0; AA = stride * 1.15;
    if (grid > 0.0) { q = (floor(q / grid) + .5) * grid; AA = .02; }
    float s = sin(spin), c = cos(spin); q = mat2(c, -s, s, c) * q / (1.0 + .10 * sin(late_)); q.y /= max(.08, opened);
    vec2 h = vec2(abs(q.x), q.y);
    if (shape < 5.5) paints(vec3(.93, .14, .30), lid(min(length(h - vec2(4.7, -3.2)) - 5.6, max(dot(h, vec2(.735, .678)) - 5.5, -q.y - 4.4))));
    else {
        float an = mod(atan(q.x, -q.y) + PI * .2, PI * .4) - PI * .2; vec2 e = length(q) * vec2(cos(an), abs(sin(an))) - vec2(10.5, 0), b = vec2(-5.75, 3.45);
        e -= b * clamp(dot(e, b) / dot(b, b), 0.0, 1.0); float d = length(e) * sign(e.y) - 1.1;
        paints(vec3(.13, .07, .10), lid(d - 1.0)); paints(vec3(1.0, .84, .30), lid(d + .5));
    }
    paints(vec3(1), lid(length(q - vec2(-3.6, -4.0)) - 1.9) * .9);
    fragColor = vec4(o.rgb * o.a, o.a) * qt_Opacity;
}
