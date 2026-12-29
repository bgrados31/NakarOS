// Writes src/places.txt: how each place writes its name, its dates and its numbers, from the Unicode data that Node brings.
// node places.js < /usr/share/i18n/SUPPORTED
const fs = require("fs"), seen = new Set(), out = [];
for (const line of fs.readFileSync(0, "utf8").split("\n")) {
  const code = line.split(/[.@ /]/)[0], tag = code.replace("_", "-");
  if (!/^[a-z]{2,3}_[A-Z]{2}$/.test(code) || line.includes("@") || seen.has(code)) continue;
  seen.add(code);
  let own;
  try { own = new Intl.Locale(tag); if (!Intl.DateTimeFormat.supportedLocalesOf(tag).length) continue; } catch { continue; }
  const [lang, land] = code.split("_");
  let name = new Intl.DisplayNames(tag, { type: "language" }).of(lang), where = new Intl.DisplayNames(tag, { type: "region" }).of(land);
  if (lang === "zh") name = new Intl.DisplayNames(tag, { type: "language" }).of(land === "CN" || land === "SG" ? "zh-Hans" : "zh-Hant");
  name = name.charAt(0).toLocaleUpperCase(tag) + name.slice(1);
  const parts = new Intl.DateTimeFormat(tag, { dateStyle: "full", calendar: "gregory", numberingSystem: "latn" }).formatToParts(new Date(2026, 10, 25));
  const date = parts.map(p => ({ weekday: "%A", day: "%-d", month: /^\d+$/.test(p.value) ? "%-m" : "%B", year: "%Y" })[p.type] ?? p.value.replace(/[\u00a0\u202f]/g, " ")).join("");
  const money = { US: "USD", GB: "GBP", JP: "JPY", CN: "CNY", TW: "TWD", KR: "KRW", BR: "BRL", RU: "RUB", TR: "TRY", UA: "UAH", PL: "PLN", ID: "IDR", MX: "MXN", CO: "COP", AR: "ARS", CL: "CLP", PE: "PEN", VE: "VES", CA: "CAD", AU: "AUD",
    CH: "CHF", SE: "SEK", NO: "NOK", DK: "DKK", CZ: "CZK", HU: "HUF", RO: "RON", IN: "INR", IL: "ILS", HK: "HKD", SG: "SGD", NZ: "NZD", ZA: "ZAR", TH: "THB", VN: "VND", UY: "UYU", BO: "BOB", PY: "PYG", CR: "CRC", GT: "GTQ", HN: "HNL",
    NI: "NIO", DO: "DOP", CU: "CUP", PA: "PAB", SV: "USD", EC: "USD", PR: "USD" }[land] ?? (["ES","FR","DE","IT","PT","NL","BE","AT","IE","FI","GR","EE","LV","LT","LU","MT","CY","SK","SI","HR","BG"].includes(land) ? "EUR" : "");
  const n = new Intl.NumberFormat(tag, { numberingSystem: "latn", minimumFractionDigits: 2, useGrouping: "always" });
  const cash = money ? " · " + new Intl.NumberFormat(tag, { style: "currency", currency: money, numberingSystem: "latn" }).format(49.9) : "";
  const twelve = /^h1[12]/.test(new Intl.DateTimeFormat(tag, { hour: "numeric" }).resolvedOptions().hourCycle), first = (own.getWeekInfo?.() ?? own.weekInfo).firstDay;
  const point = n.formatToParts(0.5).find(p => p.type === "decimal").value;
  out.push([code, `${name} (${where})`, date, (n.format(12345.67) + cash).replace(/[\u00a0\u202f]/g, " "), point, twelve ? 12 : 24, first].join("\t"));
}
fs.writeFileSync(__dirname + "/src/places.txt", out.join("\n") + "\n");
