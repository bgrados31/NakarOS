// Copy what has to be written
import { $, $$, lines as say } from "../dom.js";
export default part => { if (navigator.clipboard) $$("pre", part).forEach(p => {
  const b = document.createElement("button"), box = document.createElement("div"); b.type = "button"; b.className = "copy"; b.textContent = say.copy; box.className = "coded"; p.replaceWith(box); box.append(p, b);
  b.addEventListener("click", () => navigator.clipboard.writeText($("code", p).textContent).then(() => { b.textContent = say.copied; setTimeout(() => { b.textContent = say.copy }, 1600) }));
}) };
