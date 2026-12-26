// Draws every Nako of the page, apart from it: the shaders are prepared here once, and each canvas gets its picture. nako.js says what to draw.
const VERTEX = `#version 300 es
in vec2 at; uniform vec4 box, area; uniform vec3 turn; out vec2 qt_TexCoord0;
void main() { qt_TexCoord0 = at; vec2 p = box.xy + at * box.zw - vec2(0, turn.y); float s = sin(turn.x), c = cos(turn.x);
  p = vec2(p.x * c - p.y * s, p.x * s + p.y * c) + vec2(0, turn.y); p = (p - area.xy) / area.zw; gl_Position = vec4(p.x * 2. - 1., 1. - p.y * 2., 0, 1); }`;
const SHADERS = {crab: `/*{crab.frag}*/`, shine: `/*{shine.frag}*/`, symbol: `/*{symbol.frag}*/`};

const canvas = new OffscreenCanvas(8, 8), papers = new Map(), pending = new Map();
let gl = null, programs = null, asked = false;
// The card compiles on its own; asking for the result before it is done would stop everything until then
const done = async (p, fast) => { if (fast) while (!gl.getProgramParameter(p, fast.COMPLETION_STATUS_KHR)) await new Promise(r => setTimeout(r, 20)); return gl.getProgramParameter(p, gl.LINK_STATUS) };
async function prepare() {
  gl ||= canvas.getContext("webgl2", {alpha: true, premultipliedAlpha: true, antialias: false}); if (!gl) return;
  const fast = gl.getExtension("KHR_parallel_shader_compile"), made = {};
  gl.bindBuffer(gl.ARRAY_BUFFER, gl.createBuffer()); gl.bufferData(gl.ARRAY_BUFFER, new Float32Array([0, 0, 1, 0, 0, 1, 1, 1]), gl.STATIC_DRAW);
  gl.enableVertexAttribArray(0); gl.vertexAttribPointer(0, 2, gl.FLOAT, false, 0, 0); gl.enable(gl.BLEND); gl.blendFunc(gl.ONE, gl.ONE_MINUS_SRC_ALPHA);
  for (const name in SHADERS) {
    const p = gl.createProgram(); for (const [kind, text] of [[gl.VERTEX_SHADER, VERTEX], [gl.FRAGMENT_SHADER, SHADERS[name]]]) { const s = gl.createShader(kind); gl.shaderSource(s, text); gl.compileShader(s); gl.attachShader(p, s) }
    gl.bindAttribLocation(p, 0, "at"); gl.linkProgram(p); made[name] = {p, at: {}};
  }
  for (const name in made) {
    const {p, at} = made[name];
    if (!await done(p, fast)) { if (gl.isContextLost()) return; throw Error(name + ": " + gl.getProgramInfoLog(p) + gl.getAttachedShaders(p).map(s => gl.getShaderInfoLog(s)).join("")) }
    for (let i = gl.getProgramParameter(p, gl.ACTIVE_UNIFORMS) - 1; i >= 0; i--) { const n = gl.getActiveUniform(p, i).name; at[n] = gl.getUniformLocation(p, n) }
  }
  programs = made; draws();
}
function draws() {
  asked = false; if (!programs) return;
  for (const [id, {w, h, area, quads}] of pending) {
    if (canvas.width !== w || canvas.height !== h) { canvas.width = w; canvas.height = h }
    gl.viewport(0, 0, w, h); gl.clearColor(0, 0, 0, 0); gl.clear(gl.COLOR_BUFFER_BIT);
    for (const [name, box, turn, values] of quads) {
      const {p, at} = programs[name]; gl.useProgram(p);
      gl.uniform4f(at.box, box.x, box.y, box.w, box.h); gl.uniform4f(at.area, area.x, area.y, area.w, area.h); gl.uniform3f(at.turn, turn[0], turn[1], 0);
      for (const n in values) { const v = values[n]; if (!at[n]) continue; if (typeof v === "number") gl.uniform1f(at[n], v); else gl.uniform4f(at[n], v.x, v.y, v.z, v.w) }
      gl.drawArrays(gl.TRIANGLE_STRIP, 0, 4);
    }
    const paper = papers.get(id); paper.to.transferFromImageBitmap(canvas.transferToImageBitmap());
    if (!paper.shown) { paper.shown = true; postMessage({id}) }
  }
  pending.clear();
}
canvas.addEventListener("webglcontextlost", e => { e.preventDefault(); programs = null });      // the graphics card can take everything back at any moment
canvas.addEventListener("webglcontextrestored", () => prepare());
onmessage = ({data}) => {
  if (data.paper) { papers.set(data.id, {to: data.paper.getContext("bitmaprenderer"), shown: false}); return }
  pending.set(data.id, data); if (!asked) { asked = true; queueMicrotask(draws) }
};
prepare();
