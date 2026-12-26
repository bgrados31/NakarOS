// One color for the whole page: the same sums as rust/desktop/src/color.rs.
const line = x => x <= .04045 ? x / 12.92 : ((x + .055) / 1.055) ** 2.4, curve = x => x <= .0031308 ? x * 12.92 : 1.055 * x ** (1 / 2.4) - .055;
const read = h => [1, 3, 5].map(i => parseInt(h.slice(i, i + 2), 16) / 255), hex = c => "#" + c.map(x => Math.round(Math.max(0, Math.min(1, x)) * 255).toString(16).padStart(2, "0")).join("");
const lch = c => { const [r, g, b] = c.map(line), l = Math.cbrt(.4122214708 * r + .5363325363 * g + .0514459949 * b), m = Math.cbrt(.2119034982 * r + .6806995451 * g + .1073969566 * b), s = Math.cbrt(.0883024619 * r + .2817188376 * g + .6299787005 * b), a = 1.9779984951 * l - 2.428592205 * m + .4505937099 * s, d = .0259040371 * l + .7827717662 * m - .808675766 * s; return [.2104542553 * l + .793617785 * m - .0040720468 * s, Math.hypot(a, d), Math.atan2(d, a)] };
const mix = (l, c, h) => { for (;; c *= .96) { const a = c * Math.cos(h), b = c * Math.sin(h), x = (l + .3963377774 * a + .2158037573 * b) ** 3, m = (l - .1055613458 * a - .0638541728 * b) ** 3, s = (l - .0894841775 * a - 1.291485548 * b) ** 3, r = [4.0767416621 * x - 3.3077115913 * m + .2309699292 * s, -1.2684380046 * x + 2.6097574011 * m - .3413193965 * s, -.0041960863 * x - .7034186147 * m + 1.707614701 * s]; if (c < .002 || r.every(v => v >= -.001 && v <= 1.001)) return r.map(v => curve(Math.max(0, Math.min(1, v)))) } };
const shine = c => { const [r, g, b] = c.map(line); return .2126 * r + .7152 * g + .0722 * b }, contrast = (a, b) => { const x = shine(a), y = shine(b); return (Math.max(x, y) + .05) / (Math.min(x, y) + .05) };
const legible = (c, on, least) => { let [l, v, h] = lch(c), x = c; const up = shine(on[0]) < .18; while (on.some(f => contrast(x, f) < least) && l >= 0 && l <= 1) { l += up ? .01 : -.01; x = mix(Math.max(0, Math.min(1, l)), v, h) } return x };
const atop = c => { const h = lch(c)[2], n = mix(.17, .03, h), b = mix(.985, .008, h); return contrast(c, n) >= contrast(c, b) ? n : b };
const palette = (accent, night) => {
  const [l, v, h] = lch(accent), tint = Math.min(.014, v * .09), page = night ? [0, 0, 0] : mix(.968, tint, h), raised = night ? mix(.225, tint * .6, h) : [1, 1, 1];
  const ink = night ? mix(.965, tint * .5, h) : mix(.25, Math.min(.03, v * .3), h), mark = legible(night && l < .6 ? mix(.72, v, h) : !night && l > .9 ? mix(.85, v, h) : accent, [page], night ? 2.2 : 1.3);
  let link = legible(mark, [page, raised], 4.6); if (night && lch(link)[0] < .75) link = legible(mix(.75, v, h), [page, raised], 4.6);
  return {page, raised, ink, soft: legible(night ? mix(.72, tint * 1.5, h) : mix(.48, Math.min(.03, v * .3), h), [page, raised], 4.6), accent: mark, on: atop(mark), link, field: night ? mix(.21, .016, h) : mix(.89, Math.min(.07, v * .45), h)};
};
export { read, hex, lch, mix };
// What the page wears with a color, as custom properties
export const wear = color => {
  const day = palette(read(color), false), dark = palette(read(color), true), out = {"--mark": hex(dark.accent), "--on-mark": hex(dark.on)};
  for (const k in day) out["--" + k] = `light-dark(${hex(day[k])}, ${hex(dark[k])})`;
  return out;
};
