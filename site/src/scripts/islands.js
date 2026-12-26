// Each part brings its own code only when it is about to be seen: data-island="name" → ./parts/name.js
const parts = import.meta.glob("./parts/*.js");
const wakes = el => parts[`./parts/${el.dataset.island}.js`]().then(m => m.default(el)).catch(e => console.error(el.dataset.island, e));
const near = new IntersectionObserver(es => es.forEach(e => { if (e.isIntersecting) { near.unobserve(e.target); wakes(e.target) } }), { rootMargin: "400px 0px" });
document.querySelectorAll("[data-island]").forEach(el => near.observe(el));
