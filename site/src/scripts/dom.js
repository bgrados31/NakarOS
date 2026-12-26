export const $ = (q, from = document) => from.querySelector(q), $$ = (q, from = document) => [...from.querySelectorAll(q)];
export const calm = matchMedia("(prefers-reduced-motion: reduce)").matches, pick = list => list[Math.floor(Math.random() * list.length)], root = document.documentElement;
export const lines = JSON.parse($("#lines")?.textContent || "{}");
export const tell = (name, detail) => dispatchEvent(new CustomEvent(name, { detail }));
export const press = (all, one) => all.forEach(b => b.setAttribute("aria-pressed", b === one));
export const keep = (k, v) => { try { v === null ? localStorage.removeItem(k) : localStorage[k] = v } catch {} };
