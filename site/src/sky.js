// The wallpapers of the desktop behind the page, each screen with the size it needs. They come from themes/tide/wallpapers, so they are never a copy.
import { getImage } from "astro:assets";
import lagoon from "../../themes/tide/wallpapers/lagoon.jpg";
import abyss from "../../themes/tide/wallpapers/abyss.jpg";
import aurora from "../../themes/tide/wallpapers/aurora.jpg";
import silk from "../../themes/tide/wallpapers/silk.jpg";
import sunset from "../../themes/tide/wallpapers/sunset.jpg";

const one = async (src, width, format, quality) => (await getImage({ src, width, height: Math.round(width * src.height / src.width), format, quality })).src;
const set = async (src, width) => { const [a, w] = await Promise.all([one(src, width, "avif", 62), one(src, Math.min(width, 2048), "webp", 80)]); return `image-set(url("${a}") type("image/avif"),url("${w}") type("image/webp"))` };
const WIDTHS = [[1280, ""], [2048, "(min-width:1081px),(min-width:541px) and (min-resolution:1.5dppx)"], [3840, "(min-width:2049px),(min-width:1201px) and (min-resolution:1.25dppx)"]];
let made;
export const sky = () => made ??= (async () => {
  const [small, sea, ...tiers] = await Promise.all([set(abyss, 1280), set(aurora, 2048), ...WIDTHS.map(async ([w, when]) => { const v = `:root{--lagoon:${await set(lagoon, w)};--abyss:${await set(abyss, w)}}`; return when ? `@media ${when}{${v}}` : v })]);
  return tiers.join("") + `:root{--sky:var(--lagoon);--abyss-small:${small};--sea:${sea}}@media (prefers-color-scheme:dark){:root:not([data-light=day]){--sky:var(--abyss)}}:root[data-light=night]{--sky:var(--abyss)}`;
})();
// The ones to choose from in the drawn desktop: a thumbnail, and the one that hangs on the wall
export const walls = () => Promise.all([["silk", silk], ["aurora", aurora], ["sunset", sunset]].map(async ([id, src]) => ({ id, thumb: await one(src, 320, "avif", 55), wall: await set(src, 2048) })));
export const thumb = (id, width) => one({ lagoon, abyss, aurora, silk, sunset }[id], width, "avif", 55);
