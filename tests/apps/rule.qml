    // The rule from docs/design-rules.md: measures what is visible and reports what goes out of line. Empty means everything fits.
    // Measured items carry objectName: "edge" (starts a row on the left line and stays within the right), "wide" (from line to
    // line), "row" (like edge, ignoring the gap),
    // and "panel" (a side column: marks where the content reaches). Inside a "column" (Duo's), the lines are its own.
    // "pair" (Pairs' sections): those in a row start and end together.
    IpcHandler {
        target: "rule"
        function measure(): string {
            if (Theme.face !== "nacre") return "";          // the Valorant theme has its own layout
            const W = win.contentItem.width, H = win.contentItem.height, rim = Theme.rim, all = [], zones = [], pairs = [], heads = [], bad = [];
            const walk = (it, clip, zone) => {
                if (!it.visible || it.opacity < 0.05) return;
                const p = it.mapToItem(null, 0, 0), r = { l: p.x, t: p.y, r: p.x + it.width, b: p.y + it.height, kind: it.objectName, it: it, zone: zone };
                if (r.kind === "column" && it.width > 0) { zone = r; if (it.height > 0) zones.push(r); }
                if (r.kind === "pair" && it.height > 0) pairs.push(r);
                if (it.words !== undefined && it.tools !== undefined && it.height > 0) heads.push(r);
                if (it.clip) clip = { l: Math.max(clip.l, r.l), t: Math.max(clip.t, r.t), r: Math.min(clip.r, r.r), b: Math.min(clip.b, r.b) };
                if (["edge", "row", "wide", "panel"].includes(r.kind) && it.width > 0 && it.height > 0 && r.b > clip.t + 1 && r.t < clip.b - 1 && r.r > clip.l + 1 && r.l < clip.r - 1) { r.r = Math.min(r.r, Math.max(clip.r, r.l)); all.push(r); }
                for (const c of it.children) walk(c, clip, zone);
            };
            walk(win.contentItem, { l: 0, t: 0, r: W, b: H }, null);
            const near = (a, b) => Math.abs(a - b) < 0.6, say = (r, why) => bad.push(why + " [" + [r.l, r.t, r.r, r.b].map(v => Math.round(v * 10) / 10).join(" ") + "] " + String(r.it).split("_")[0].split("(")[0]);
            let L = rim, R = W - rim;
            const panels = all.filter(r => r.kind === "panel" && r.r - r.l < W * 0.6);
            for (const p of panels) {
                if (near(p.l, rim)) L = Math.max(L, p.r + rim);
                else if (near(p.r, W - rim)) R = Math.min(R, p.l - rim);
                else say(p, "panel outside the margin");
                if (!near(p.t, rim) && !near(p.t, Theme.under)) say(p, "panel does not start where the others do");
                if (!near(p.b, H - rim)) say(p, "panel does not end at the margin");
            }
            for (const z of zones) if (!near(z.l, L) && !near(z.r, R)) say(z, "column outside the lines");
            // two neighboring sections have their titles on the same line and end at the same height (except stretch: false on empty sections)
            for (const a of pairs) for (const b of pairs) if (a.it.parent === b.it.parent && b.l > a.r && b.t < a.b - 1 && a.t < b.b - 1 && (!near(a.t, b.t) || (a.it.stretch !== false && b.it.stretch !== false && !near(a.b, b.b)))) say(b, "does not start and end like its neighbor [" + Math.round(a.t) + " " + Math.round(a.b) + "]");
            for (const a of zones) for (const b of zones) if (b.l > a.r && near(a.t, b.t) && near(a.r - a.l, b.r - b.l)) {
                const of = z => heads.filter(h => h.zone && h.zone.it === z.it).map(h => h.t).sort((x, y) => x - y), p = of(a), q = of(b);
                if (p.some((t, i) => i < q.length && !near(t, q[i]))) say(b, "titles are not aligned with those next to them: they belong in Pairs");
            }
            const rows = {};
            for (const r of all) {
                if (r.kind === "panel") continue;
                // the top bar reaches the window edge even if there is a panel below
                const right = r.zone ? r.zone.r : near(r.t, rim) ? W - rim : R, left = r.zone ? r.zone.l : L;
                if (r.r > right + 0.6) say(r, "goes past the right line " + right);
                if (r.kind === "wide") { if (!near(r.l, left)) say(r, "does not start at " + left); if (!near(r.r, right)) say(r, "does not end at " + right); continue; }
                const k = Math.round(r.t) + (r.zone ? "/" + r.zone.l : ""); (rows[k] = rows[k] || []).push(r);
            }
            const tiles = [];
            for (const k in rows) {
                const row = rows[k].sort((a, b) => a.l - b.l), zone = row[0].zone, top = !zone && near(row[0].t, rim), last = row[row.length - 1];
                const from = zone ? zone.l : top && !panels.some(p => near(p.l, rim) && near(p.t, rim)) ? rim : L;
                if (!near(row[0].l, from)) say(row[0], "row does not start at " + from);
                if (top) { if (!near(last.r, W - rim)) say(last, "bar does not end at " + (W - rim)); continue; }
                if (row[0].kind === "row") continue;
                const gaps = row.slice(1).map((r, i) => r.l - row[i].r);
                if (gaps.some(g => g < 11.4 || g > 13.6)) say(last, "row is not evenly spaced (" + gaps.map(g => Math.round(g * 10) / 10) + ")");
                tiles.push({ w: Math.round(row[0].r - row[0].l), last: last, R: zone ? zone.r : R });
            }
            // in a grid, a row with another identical one below it is full: it ends on the right line
            for (const a of tiles) if (!near(a.last.r, a.R) && tiles.some(b => b.w === a.w && b.R === a.R && b.last.t - a.last.b > 10 && b.last.t - a.last.b < 20)) say(a.last, "grid does not reach " + a.R);
            return (all.length < 2 ? "almost nothing to measure (" + all.length + ")\n" : "") + bad.slice(0, 8).join("\n");
        }
    }
