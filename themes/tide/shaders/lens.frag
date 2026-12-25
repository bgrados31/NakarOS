#version 440
#extension GL_GOOGLE_include_directive : require
// Round lens of the capture picker: pixels enlarged as they are, inside a ring of nacre.
layout(location = 0) in vec2 qt_TexCoord0;
layout(location = 0) out vec4 fragColor;
layout(std140, binding = 0) uniform buf {
    mat4 qt_Matrix;
    float qt_Opacity;
    float side;        // of this piece
    float zoom;
    float live;
    vec2 zone;         // screen, in points
    vec2 at;           // pointer
};
layout(binding = 1) uniform sampler2D shot;
#include "nacre.glsl"

void main() {
    vec2 p = (qt_TexCoord0 - .5) * side;
    float r = side * .5 - 6.0, d = length(p) - r;
    vec2 where = (at + p / zoom) / zone;
    vec2 pixels = vec2(textureSize(shot, 0));
    vec3 c = texelFetch(shot, ivec2(clamp(where * pixels, vec2(0.0), pixels - 1.0)), 0).rgb;
    if (any(lessThan(where, vec2(0.0))) || any(greaterThan(where, vec2(1.0)))) c = vec3(.008, .075, .10);
    // cross, open in the middle to see the pixel
    vec2 a = abs(p);
    float open = step(9.0, max(a.x, a.y));
    float cross_ = max(1.0 - smoothstep(.4, 1.1, a.x), 1.0 - smoothstep(.4, 1.1, a.y)) * open;
    c = mix(c, vec3(.008, .075, .10), .35 * max(1.0 - smoothstep(1.2, 2.2, a.x), 1.0 - smoothstep(1.2, 2.2, a.y)) * open);
    c = mix(c, nacre(.15, live), cross_ * .85);
    float ring_ = abs(max(a.x, a.y) - 5.0);
    c = mix(c, vec3(.008, .075, .10), .5 * (1.0 - smoothstep(1.2, 2.2, ring_)));
    c = mix(c, vec3(1.0), 1.0 - smoothstep(.5, 1.2, ring_));
    // glass: darker towards the rim, with a glint
    c *= 1.0 - .22 * smoothstep(-16.0, 0.0, d);
    c += .10 * smoothstep(-20.0, -2.0, d) * max(dot(normalize(p + 1e-4), vec2(-.55, -.83)), 0.0);
    float inside = smoothstep(.7, -.7, d);
    float shade = .40 * exp(-max(d - 3.0, 0.0) / 2.4);
    vec4 o = mix(vec4(vec3(.008, .075, .10) * shade, shade), vec4(c, 1.0), inside);
    float rim = 1.0 - smoothstep(1.3, 2.3, abs(d - 1.0));
    vec3 tint = nacre(atan(p.y, p.x) / 6.2832 + .15, live) * (.92 + .14 * dot(normalize(p + 1e-4), vec2(-.55, -.83)));
    o = mix(o, vec4(min(tint, 1.0), 1.0), rim);
    fragColor = o * qt_Opacity;
}
