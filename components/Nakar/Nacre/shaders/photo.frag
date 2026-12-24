#version 440
// An image that fills its box by cropping the excess, with rounded corners. Single draw call, no intermediate layers.
layout(location = 0) in vec2 qt_TexCoord0;
layout(location = 0) out vec4 fragColor;
layout(std140, binding = 0) uniform buf { mat4 qt_Matrix; float qt_Opacity; float radio; vec2 zone; vec2 picture; float zoom; float full; };
layout(binding = 1) uniform sampler2D photo;
void main() {
    vec2 m = zone * 0.5, p = qt_TexCoord0 * zone - m;
    float r = min(radio, min(m.x, m.y));
    float k = full > 0.5 ? max(zone.x / picture.x, zone.y / picture.y) : min(zone.x / picture.x, zone.y / picture.y);
    vec2 middle = full > 0.5 ? m : min(m, picture * k * 0.5);
    vec2 q = abs(p) - middle + r;
    float d = min(max(q.x, q.y), 0.0) + length(max(q, 0.0)) - r;
    vec2 uv = p / (picture * k * zoom) + 0.5;
    fragColor = texture(photo, uv) * clamp(0.5 - d, 0.0, 1.0) * qt_Opacity;
}
