// The sign-in. Clerk says who one is, with Google or GitHub; the password is only seen by them. The code of the computer is confirmed by hand, always.
import { $, $$, calm, keep, lines as say } from "./dom.js";
import "./light.js";
import "./islands.js";

const KEY = import.meta.env.PUBLIC_CLERK_KEY || "pk_live_" + btoa("clerk.nakaros.app$");      // it is public: it only says where the sign-in is
const host = atob(KEY.split("_")[2]).slice(0, -1), box = $("#entry"), wrong = $("#wrong"), typed = $("#typed"), here = location.origin + location.pathname;
const tidy = c => { const s = (c || "").toUpperCase().replace(/[^A-Z0-9]/g, ""); return s.length === 8 ? s.slice(0, 4) + "-" + s.slice(4) : "" };
const put = (text, v) => text.replace(/\{(\w+)\}/g, (_, k) => v[k]), page = () => here + (code ? "?user_code=" + code : "");
let code = tidy(new URLSearchParams(location.search).get("user_code")), nako = null, clerk = null, clock = 0;

// ── what is seen ──
const poses = { who: ["curious"], code: ["point"], check: ["curious", "magnifier"], done: ["celebrate"], denied: ["nod"], lost: ["scare"] };
const at = (state, { quiet = false } = {}) => {
  const moved = box.dataset.at !== state; box.dataset.at = state; wrong.textContent = ""; clearInterval(clock); $$(".busy", box).forEach(b => b.classList.remove("busy")); $$("button", box).forEach(b => { b.disabled = false });
  $$("[data-code]").forEach(b => { b.textContent = code }); $("[data-code-line]").hidden = !code;
  if (moved && !quiet) (state === "code" ? typed : $(`[data-state=${state}] h2`)).focus({ preventScroll: true });
  acts(state);
};
const acts = state => { const p = poses[state]; if (!nako || !p) return; nako.dress(...p.slice(1)); nako.n.play(p[0]); nako.say(say[state], 7000) };
const fails = text => { wrong.textContent = text; $$(".busy", box).forEach(b => b.classList.remove("busy")); $$("button", box).forEach(b => { b.disabled = false }); nako?.n.play("scare"); if (!calm) $(".lock").animate({ transform: ["none", "translateX(-8px)", "translateX(6px)", "translateX(-3px)", "none"] }, { duration: 320 }) };
const busy = b => { wrong.textContent = ""; b.classList.add("busy"); $$("button", box).forEach(o => { o.disabled = true }) };

// ── who it is ──
const loads = () => new Promise((yes, no) => {
  const s = document.createElement("script"); s.src = `https://${host}/npm/@clerk/clerk-js@6/dist/clerk.browser.js`; s.async = true; s.crossOrigin = "anonymous"; s.dataset.clerkPublishableKey = KEY; s.onload = yes; s.onerror = () => { s.remove(); no(Error("the sign-in did not load")) }; document.head.append(s); setTimeout(() => no(Error("the sign-in took too long")), 20000);
});
let ready = null;
const door = () => ready ??= (async () => { if (!window.Clerk) await loads(); await window.Clerk.load({ signInUrl: here, signUpUrl: here }); return clerk = window.Clerk })().catch(e => { ready = null; throw e });
const wordsOf = e => { const code = e?.errors?.[0]?.code || e?.code || ""; return /network|offline/.test(code) || !navigator.onLine ? say.net : say.stopped };

$$("[data-via]").forEach(b => b.addEventListener("click", async () => {
  busy(b); const label = $("span", b), was = label.textContent; label.textContent = put(say.goes, { who: b.dataset.via === "google" ? "Google" : "GitHub" });
  try { const c = await door(); await c.client.signIn.authenticateWithRedirect({ strategy: "oauth_" + b.dataset.via, redirectUrl: page() + (code ? "&" : "?") + "back=1", redirectUrlComplete: page() }) }
  catch (e) { console.error(e); label.textContent = was; fails(wordsOf(e)) }
}));

// ── the code ──
const tiles = $("[data-tiles]");
const next = async quiet => {
  if (!code) return at("code", { quiet }); if (!clerk?.user) return at("who", { quiet });
  let asked; try { asked = await clerk.oauthApplication.lookupDeviceVerification({ userCode: code }) } catch (e) { console.error(e); if (/network|offline/.test(e?.code || "") || e?.status >= 500) return at("lost"); typed.value = code; code = ""; history.replaceState(null, "", here); at("code"); return fails(say.bad) }
  if (asked.status === "approved" || asked.status === "consumed") return at("done"); if (asked.status === "denied") return at("denied");
  const name = clerk.user.firstName || clerk.user.username || clerk.user.fullName || "NakarOS";
  $("[data-name]").textContent = put(say.hi, { name }); $("[data-letter]").textContent = name[0].toUpperCase();
  tiles.setAttribute("aria-label", [...code.replace("-", "")].join(" ")); tiles.replaceChildren(...[...code].map((c, i) => { const b = document.createElement(c === "-" ? "i" : "b"); b.textContent = c; b.style.setProperty("--i", i); return b }));
  const ends = +new Date(asked.expiresAt), left = $("[data-left]");
  at("check", { quiet });
  if (ends) { const ticks = () => { const m = Math.ceil((ends - Date.now()) / 60000); if (m <= 0) { code = ""; at("code"); fails(say.bad) } else left.textContent = m > 1 ? put(say.left, { n: m }) : say.soon }; ticks(); clock = setInterval(ticks, 5000) } else left.textContent = "";
};
const answers = approved => async e => {
  busy(e.currentTarget);
  try { await clerk.oauthApplication.submitDeviceVerification({ userCode: code, approved }); code = ""; history.replaceState(null, "", here); at(approved ? "done" : "denied") }
  catch (e) { console.error(e); fails(e?.status === 404 || e?.status === 422 ? say.bad : wordsOf(e)) }
};
$("[data-yes]").addEventListener("click", answers(true)); $("[data-no]").addEventListener("click", answers(false));
$("[data-out]").addEventListener("click", async e => { busy(e.currentTarget); try { await clerk.signOut(() => {}) } catch (x) { console.error(x) } next() });
$("[data-again]").addEventListener("click", () => { at("wait"); begins() });
typed.addEventListener("input", () => { const s = typed.value.toUpperCase().replace(/[^A-Z0-9]/g, "").slice(0, 8), end = typed.selectionEnd === typed.value.length; const v = s.length > 4 ? s.slice(0, 4) + "-" + s.slice(4) : s; if (v !== typed.value) { const p = typed.selectionEnd; typed.value = v; if (!end) typed.setSelectionRange(p, p) } wrong.textContent = "" });
$("#code").addEventListener("submit", async e => { e.preventDefault(); const c = tidy(typed.value); if (!c) return fails(say.full); code = c; history.replaceState(null, "", page()); busy($("#code button")); try { await door(); await next() } catch (e) { console.error(e); at("lost") } });

// ── it begins ──
async function begins() {
  const back = new URLSearchParams(location.search).has("back");
  try {
    const c = await door();
    if (back) { try { await c.handleRedirectCallback({ signInUrl: here, signUpUrl: here, signInFallbackRedirectUrl: page(), signUpFallbackRedirectUrl: page(), continueSignUpUrl: here, firstFactorUrl: here }, async () => {}) } catch (e) { console.error(e) } history.replaceState(null, "", page()); await next(); if (!c.user) fails(say.stopped); return }
    await next(true);
  } catch (e) { console.error(e); at("lost", { quiet: true }) }
}
begins();

// The other language keeps the code, and is remembered
$("[data-other]").addEventListener("click", e => { keep("lang", e.currentTarget.hreflang); e.currentTarget.href = e.currentTarget.pathname + (code ? "?user_code=" + code : "") });
// The mother-of-pearl of the card follows the pointer
if (!calm && matchMedia("(hover: hover)").matches) { const lock = $(".lock"); let due = 0; addEventListener("pointermove", e => { if (due) return; due = requestAnimationFrame(() => { due = 0; const r = lock.getBoundingClientRect(); lock.style.setProperty("--x", e.clientX - r.left + "px"); lock.style.setProperty("--y", e.clientY - r.top + "px") }) }, { passive: true }) }

const idle = f => "requestIdleCallback" in window ? requestIdleCallback(f, { timeout: 1200 }) : setTimeout(f, 200);
idle(async () => { const { lives } = await import("./nakos.js"); nako = lives($("#porter")); if (!nako) return; $(".poke", nako.place).addEventListener("click", () => nako.poked()); acts(box.dataset.at); $$(".via").forEach(b => b.addEventListener("pointerenter", () => nako.n.play("nod"))) });
