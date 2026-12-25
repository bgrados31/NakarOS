// Mother-of-pearl: white that turns coral, gold, water and lilac depending on where the light falls.
vec3 nacre(float turn, float live) {
    vec3 c = .5 + .5 * cos(6.2832 * (turn + vec3(0.0, .30, .62)));
    c = mix(vec3(1.0, .985, .97), c, .21);
    return mix(c, vec3(1.0, .33, .27) * (.75 + .35 * c), live * .55);
}
// A pearl: a ball lit from the top left, with a soft reflection below
vec4 pearl(vec2 p, float r, float live) {
    float d = length(p) - r;
    vec2 u = p / r;
    float z = sqrt(max(1.0 - dot(u, u), 0.0));
    float light = max(dot(vec3(u, z), normalize(vec3(-.5, -.65, .75))), 0.0);
    vec3 c = nacre(u.x * .22 - u.y * .30 + z * .25, live) * (.62 + .42 * light);
    c += pow(light, 26.0) * .75 + pow(max(dot(vec3(u, z), normalize(vec3(.55, .75, .35))), 0.0), 5.0) * .16;
    return vec4(min(c, 1.0), smoothstep(.6, -.6, d));
}
