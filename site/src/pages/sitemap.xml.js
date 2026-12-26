import { SITE } from "../text.js";
export const GET = () => new Response(`<?xml version="1.0" encoding="UTF-8"?>
<urlset xmlns="http://www.sitemaps.org/schemas/sitemap/0.9" xmlns:xhtml="http://www.w3.org/1999/xhtml">
${["", "es/"].map(p => `<url><loc>${SITE}${p}</loc>${[["en", ""], ["es", "es/"], ["x-default", ""]].map(([l, h]) => `<xhtml:link rel="alternate" hreflang="${l}" href="${SITE}${h}"/>`).join("")}</url>`).join("\n")}
</urlset>
`, { headers: { "content-type": "application/xml" } });
