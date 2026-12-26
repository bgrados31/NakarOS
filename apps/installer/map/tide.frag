#version 440
// The world of the installer: points of nacre on land, day and night as they are now, and a wave that leaves from the chosen city,
// crosses the sea, and lights up what it passes. world.png says which time zone each point belongs to (make.py).
layout(location = 0) in vec2 qt_TexCoord0;
layout(location = 0) out vec4 fragColor;
layout(std140, binding = 0) uniform buf {
    mat4 qt_Matrix;
    float qt_Opacity;
    float zone;         // the chosen one, as world.png numbers it; 0 without one
    float country;
    float wave;         // from 0 to 1 while it travels; 0 and 1 are calm
    float birth;        // from 0 to 1 when the map appears
    float cell;         // how many pixels a point takes
    float zoom;
    vec2 grid;          // points across and down
    vec2 middle;        // what is in the center, from 0 to 1
    vec2 pin;           // the city, from 0 to 1
    vec2 sun;           // where it is overhead, in radians: longitude and latitude
    vec2 edges;         // latitudes of the top and the bottom, in radians
    vec4 ink;
    vec4 warm;
};
layout(binding = 1) uniform sampler2D world;

void main() {
    vec2 at = (qt_TexCoord0 - 0.5) / zoom + middle;
    vec2 id = floor(at * grid), f = at * grid - id - 0.5, own = (id + 0.5) / grid;
    if (own.x < 0.0 || own.y < 0.0 || own.x > 1.0 || own.y > 1.0) { fragColor = vec4(0.0); return; }
    vec3 t = floor(texture(world, own).rgb * 255.0 + 0.5);
    float number = t.r * 256.0 + t.g, land = step(0.5, number);
    float mine = land * step(0.5, zone) * (1.0 - step(0.5, abs(number - zone)));
    float near = land * step(0.5, country) * (1.0 - step(0.5, abs(t.b - country)));

    // distances in heights of the map: the wave is round
    float far = length((own - pin) * vec2(grid.x / grid.y, 1.0));
    float moving = step(0.001, wave) * (1.0 - wave);
    float front = far - wave * 2.2;
    float crest = exp(-front * front * 120.0) * moving, trail = exp(-abs(min(front, 0.0)) * 7.0) * step(front, 0.0) * moving * 0.4;
    float swell = crest + trail;
    float seen = smoothstep(0.0, 0.3, birth * 3.2 - far);

    // how high the sun is there
    float lon = (own.x * 2.0 - 1.0) * 3.14159265, lat = mix(edges.x, edges.y, own.y);
    float day = smoothstep(-0.14, 0.22, sin(lat) * sin(sun.y) + cos(lat) * cos(sun.y) * cos(lon - sun.x));

    float size = land * mix(mix(0.29, 0.33, near), 0.43, mine) + swell * mix(0.13, 0.12, land);
    float soft = 0.75 / max(cell * zoom, 1.0);
    float spot = (1.0 - smoothstep(size - soft, size + soft, length(f))) * step(0.02, size) * seen;

    // nacre: each point turns to pink, green, or blue depending on where it is
    vec3 nacre = 0.62 + 0.38 * cos(6.2831 * (own.x * 1.7 + own.y * 1.1 + vec3(0.0, 0.33, 0.67)) + wave * 3.0);
    vec3 color = mix(mix(ink.rgb, nacre, 0.22 + 0.4 * swell), warm.rgb, clamp(mine + near * 0.45 + swell * 0.5 * land, 0.0, 1.0));
    float strong = land * mix(mix(0.17, 0.42, day), 1.0, clamp(mine + near * 0.35, 0.0, 1.0)) + swell * mix(0.35, 0.5, land);
    float a = clamp(spot * strong, 0.0, 1.0) * qt_Opacity;
    fragColor = vec4(color * a, a);
}
