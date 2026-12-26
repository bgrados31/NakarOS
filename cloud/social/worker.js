// The cloud of Social: a mailbox and a shelf between friends. It only knows who is whose friend and how much each one takes up; everything else
// arrives encrypted from the computers (rust/desktop/src/social) and leaves the same way. Made to fit in the free plan of Cloudflare: see README.md.
import { DurableObject } from "cloudflare:workers";

const MB = 1_000_000;
const SPACE = 4500 * MB;                 // the free plan stores 5 GB; past this nothing else is accepted, and nothing is ever charged
const EACH = 2000 * MB;
const PEOPLE = 50;                       // who can share; whoever has just arrived has nobody yet, and nothing of theirs is kept
const ARRIVED = 500;
const CHUNK = 6 * MB;
const VERSIONS = 3;
const DAY = 86_400_000;
const WAITS = 30 * DAY;                  // how long something waits for whoever does not turn up
const ID = /^[A-Za-z0-9_-]{43}$/, HEX = /^[0-9a-f]{64}$/, POST = /^[0-9a-f]{32}$/, KIND = /^[a-z]{1,16}$/, USER = /^[a-z][a-z0-9_]{2,19}$/;

const json = (v, status = 200) => new Response(JSON.stringify(v), { status, headers: { "content-type": "application/json" } });
const no = (why, status = 400) => json({ no: why }, status);
const bytes = s => Uint8Array.from(atob(s.replaceAll("-", "+").replaceAll("_", "/")), c => c.charCodeAt(0));
const text = (s, most) => typeof s === "string" && s.length <= most;

// Who Google or GitHub say it is: the token that Clerk gives to the computer at the end of its sign-in. Only the number of the account is read.
let keys = new Map();
async function account(token, env) {
    if (!text(token, 8000)) return null;
    try {
        const [head, body, sign] = token.split("."), read = b => JSON.parse(new TextDecoder().decode(bytes(b)));
        const { alg, kid } = read(head), said = read(body);
        if (alg !== "RS256" || said.iss !== env.ISSUER || said.client_id !== env.CLIENT || !(said.exp * 1000 > Date.now()) || !text(said.sub, 100) || !said.sub) return null;
        if (!keys.has(kid)) keys = new Map((await (await fetch(`${env.ISSUER}/.well-known/jwks.json`)).json()).keys.map(k => [k.kid, k]));
        if (!keys.has(kid)) return null;
        const how = { name: "RSASSA-PKCS1-v1_5", hash: "SHA-256" }, key = await crypto.subtle.importKey("jwk", keys.get(kid), how, false, ["verify"]);
        return (await crypto.subtle.verify(how, key, bytes(sign), new TextEncoder().encode(`${head}.${body}`))) ? said.sub : null;
    } catch { return null; }
}
// Half of the lock of each PIN comes from a secret that is not among what is stored: a copy of everything the cloud keeps is not enough to try PINs with it
const hex = b => [...new Uint8Array(b)].map(x => x.toString(16).padStart(2, "0")).join("");
async function half(env, what) {
    if (!env.PEPPER) throw new Error("pepper");
    const enc = new TextEncoder(), key = await crypto.subtle.importKey("raw", enc.encode(env.PEPPER), { name: "HMAC", hash: "SHA-256" }, false, ["sign"]);
    return hex(await crypto.subtle.sign("HMAC", key, enc.encode(what)));
}
// What the PIN shuts, which nobody opens here
const boxed = b => text(b.box, 400) && b.box && /^[0-9a-f]{32}$/.test(b.salt) && HEX.test(b.proof);

// Who is asking: the key is the person, and each request comes signed with it and with the time.
async function signed(req, url) {
    const from = url.pathname === "/1/listen" ? url.searchParams : req.headers;
    const who = from.get("nakar-who") || "", time = from.get("nakar-time") || "", sign = from.get("nakar-sign") || "";
    if (!ID.test(who) || !/^\d{13}$/.test(time) || Math.abs(Date.now() - Number(time)) > 300_000 || !/^[A-Za-z0-9_-]{86}$/.test(sign)) return null;
    try {
        const key = await crypto.subtle.importKey("raw", bytes(who), "Ed25519", false, ["verify"]);
        const said = new TextEncoder().encode(`${req.method}\n${url.pathname}\n${time}`);
        return (await crypto.subtle.verify("Ed25519", key, bytes(sign), said)) ? who : null;
    } catch { return null; }
}

export default {
    async fetch(req, env) {
        const url = new URL(req.url), [, one, what, arg] = url.pathname.split("/"), verb = `${req.method} ${what || ""}`;
        const person = id => env.PERSON.get(env.PERSON.idFromName(id)), hub = env.HUB.get(env.HUB.idFromName("all"));
        if (one !== "1") return no("where", 404);
        // Whoever knows the name of a piece can bring it: nobody guesses it, and without its key it says nothing
        if (verb === "GET chunks" && HEX.test(arg)) {
            const b = await env.SHELF.get(env.SHELF.idFromName(arg[0])).bring(arg);
            return b ? new Response(b, { headers: { "content-type": "application/octet-stream" } }) : no("gone", 404);
        }
        // Where one signs in. The computers ask every time, so it can move without updating them
        if (verb === "GET door") return json({ issuer: env.ISSUER, client: env.CLIENT, page: env.PAGE || undefined });
        const who = await signed(req, url);
        if (!who) return no("sign", 401);
        const me = person(who);
        const body = async () => { const t = await req.text(); if (t.length > 4 * MB) throw new Error("big"); return JSON.parse(t); };
        try {
            switch (verb) {
                case "POST account": {
                    const sub = await account((await body()).token, env);
                    return sub ? json(await hub.whose(sub)) : no("token", 403);
                }
                case "POST half": {
                    // The salt is always a new one chosen here, so nobody can ask for the half of somebody else's
                    const salt = hex(crypto.getRandomValues(new Uint8Array(16)));
                    return json({ salt, half: await half(env, `half ${salt}`) });
                }
                case "PUT account": {
                    const b = await body(), sub = await account(b.token, env);
                    if (!sub) return no("token", 403);
                    if (!USER.test(b.user) || !boxed(b)) return no("shape");
                    const r = await hub.arrive(sub, who, { ...b, proof: await half(env, `proof ${b.proof}`) });
                    if (r.no) return no(r.no, 409);
                    if (r.old) await person(r.old).forget();
                    await me.enter();
                    return json({ ok: true });
                }
                // Before asking who is in: if it is cut off halfway, it can be asked for again
                case "DELETE account":
                    await me.forget();
                    await hub.erase(who);
                    return json({ ok: true });
                case "POST open": {
                    const b = await body(), sub = await account(b.token, env);
                    if (!sub) return no("token", 403);
                    const r = await hub.open(sub, HEX.test(b.proof) ? await half(env, `proof ${b.proof}`) : "");
                    return r.box ? json({ box: r.box, half: await half(env, `half ${r.salt}`) }) : no(r.no, 403);
                }
            }
            const seat = req.headers.get("nakar-seat") || url.searchParams.get("nakar-seat") || "", state = await me.known(seat);
            if (state === "no") return no("unknown", 403);
            // Coming in on another computer takes the place of the one before: with two at once, each would undo what the other does
            if (verb === "PUT seat") return HEX.test(seat) ? json(await me.sit(seat)) : no("shape");
            if (state === "seat") return no("seat", 409);
            const member = state === "member";
            switch (verb) {
                case "POST found":
                    // The first one, who has nobody to accept them
                    if (!env.ROOT || req.headers.get("nakar-root") !== env.ROOT) return no("root", 403);
                    if (!(await hub.join(who))) return no("full", 507);
                    await me.admit();
                    return json({ ok: true });
                case "PUT link": {
                    const sub = await account((await body()).token, env);
                    if (!sub) return no("token", 403);
                    return (await hub.link(sub, who)) ? json({ ok: true }) : no("already", 409);
                }
                case "PUT pin": { const b = await body(); return boxed(b) ? json(await hub.pin(who, { ...b, proof: await half(env, `proof ${b.proof}`) })) : no("shape"); }
                case "GET people": {
                    const id = USER.test(arg) && await hub.called(arg);
                    return id ? json({ id }) : no("nobody", 404);
                }
                case "POST knock": {
                    const b = await body();
                    if (!ID.test(arg) || arg === who || !(b.token === null || HEX.test(b.token)) || !text(b.hello, 4000)) return no("shape");
                    const r = await person(arg).knocked(b.token, who, b.hello);
                    if (r !== "ok") return no(r, 403);
                    await me.befriend(arg);
                    return json({ ok: true });
                }
            }
            if (!member && /^(PUT friends|PUT invites|POST missing|PUT chunks|PUT posts)$/.test(verb)) return no("member", 403);
            switch (verb) {
                case "GET listen":
                    if (req.headers.get("upgrade") !== "websocket") return no("socket", 426);
                    return me.fetch(req);
                case "PUT invites": { const b = await body(); return HEX.test(b.token) ? json(await me.invite(b.token, DAY)) : no("shape"); }
                case "PUT friends":
                    if (!ID.test(arg) || arg === who) return no("shape");
                    if (await person(arg).known() === "no") return no("nobody", 404);
                    // Whoever is accepted by somebody who is in, is in
                    if (!(await hub.join(arg))) return no("full", 507);
                    await person(arg).admit();
                    return json(await me.befriend(arg));
                case "DELETE friends": return ID.test(arg) ? json(await me.leave(arg)) : no("shape");
                case "POST say": {
                    const b = await body();
                    if (!ID.test(arg) || !KIND.test(b.kind) || b.kind === "knock" || !text(b.body, 64_000)) return no("shape");
                    return (await person(arg).hear(who, b.kind, b.body)) ? json({ ok: true }) : no("friend", 403);
                }
                case "POST missing": {
                    const b = await body();
                    return Array.isArray(b.chunks) && b.chunks.length <= 5000 && b.chunks.every(c => HEX.test(c)) ? json({ missing: await me.missing(b.chunks) }) : no("shape");
                }
                case "PUT chunks": {
                    const post = req.headers.get("nakar-post") || "", long = Number(req.headers.get("content-length"));
                    if (!HEX.test(arg) || !POST.test(post) || !(long > 0 && long <= CHUNK)) return no("shape");
                    const r = await me.shelve(arg, post, await req.arrayBuffer());
                    return r === "ok" ? json({ ok: true }) : no(r, 507);
                }
                case "PUT posts": {
                    const b = await body();
                    const fine = POST.test(arg) && Number.isSafeInteger(b.version) && b.version > 0 && text(b.body, 1_500_000) && Array.isArray(b.chunks) && b.chunks.length <= 5000
                        && b.chunks.every(c => HEX.test(c)) && Array.isArray(b.to) && b.to.length <= PEOPLE && b.to.every(t => ID.test(t.who) && text(t.key, 400) && text(t.news, 8000));
                    if (!fine) return no("shape");
                    const r = await me.publish(who, arg, b);
                    return r === "ok" ? json({ ok: true }) : no(r, 409);
                }
                case "DELETE posts": return POST.test(arg) ? json(await me.withdraw(who, arg)) : no("shape");
                case "GET posts": {
                    if (!ID.test(arg)) return no("shape");
                    const l = await person(arg).posts(who, arg === who);
                    return l ? json({ posts: l }) : no("friend", 403);
                }
                case "PUT vault": { const b = await body(); return text(b.body, 200_000) ? json(await me.keep(b.body)) : no("shape"); }
                case "GET vault": return json({ body: await me.kept() });
                case "GET space": return json(await hub.space(who));
            }
            return no("where", 404);
        } catch (e) {
            return no("try", 400);
        }
    }
};

// Who is in, with which account, and how much each one takes up.
export class Hub extends DurableObject {
    constructor(ctx, env) {
        super(ctx, env);
        this.sql = ctx.storage.sql;
        this.sql.exec("CREATE TABLE IF NOT EXISTS people (id TEXT PRIMARY KEY, since INTEGER, used INTEGER DEFAULT 0) WITHOUT ROWID");
        this.sql.exec("CREATE TABLE IF NOT EXISTS accounts (sub TEXT PRIMARY KEY, user TEXT UNIQUE, id TEXT UNIQUE, box TEXT, salt TEXT, proof TEXT, tries INTEGER DEFAULT 0, until INTEGER DEFAULT 0) WITHOUT ROWID");
    }
    erase(id) {
        this.sql.exec("DELETE FROM accounts WHERE id = ?", id);
        this.sql.exec("DELETE FROM people WHERE id = ?", id);
    }
    whose(sub) {
        const a = this.sql.exec("SELECT user, salt FROM accounts WHERE sub = ?", sub).toArray()[0];
        return { user: a?.user || null, salt: a?.salt || null };
    }
    called(user) { return this.sql.exec("SELECT id FROM accounts WHERE user = ?", user).toArray()[0]?.id || null; }
    // A new person for that account. `again`: the one there was is left behind, because its PIN was forgotten
    arrive(sub, id, { user, box, salt, proof, again }) {
        const old = this.sql.exec("SELECT id FROM accounts WHERE sub = ?", sub).toArray()[0];
        if (old && old.id !== id && !again) return { no: "already" };
        if (this.sql.exec("SELECT 1 FROM accounts WHERE user = ? AND sub <> ?", user, sub).toArray().length) return { no: "taken" };
        if (this.sql.exec("SELECT 1 FROM accounts WHERE id = ? AND sub <> ?", id, sub).toArray().length) return { no: "already" };
        if (!old && this.sql.exec("SELECT count(*) n FROM accounts").one().n >= ARRIVED) return { no: "full" };
        this.sql.exec("INSERT OR REPLACE INTO accounts (sub, user, id, box, salt, proof) VALUES (?, ?, ?, ?, ?, ?)", sub, user, id, box, salt, proof);
        if (!old || old.id === id) return {};
        this.sql.exec("DELETE FROM people WHERE id = ?", old.id);
        return { old: old.id };
    }
    // The same person signs in with another account from now on, with the same PIN: they showed that they have both
    link(sub, id) {
        const other = this.sql.exec("SELECT id FROM accounts WHERE sub = ?", sub).toArray()[0];
        if (other && other.id !== id) return false;
        return this.sql.exec("UPDATE accounts SET sub = ? WHERE id = ? RETURNING id", sub, id).toArray().length > 0;
    }
    // The PIN is short, so it can't be tried many times: after five, an hour of waiting, and double each time
    open(sub, proof) {
        const a = this.sql.exec("SELECT box, salt, proof, tries, until FROM accounts WHERE sub = ?", sub).toArray()[0];
        if (!a) return { no: "nobody" };
        if (a.until > Date.now()) return { no: "wait" };
        if (a.proof === proof) {
            this.sql.exec("UPDATE accounts SET tries = 0, until = 0 WHERE sub = ?", sub);
            return { box: a.box, salt: a.salt };
        }
        const tries = a.tries + 1, until = tries < 5 ? 0 : Date.now() + 3_600_000 * 2 ** Math.min(tries - 5, 6);
        this.sql.exec("UPDATE accounts SET tries = ?, until = ? WHERE sub = ?", tries, until, sub);
        return { no: until ? "wait" : "pin" };
    }
    pin(id, { box, salt, proof }) {
        this.sql.exec("UPDATE accounts SET box = ?, salt = ?, proof = ?, tries = 0, until = 0 WHERE id = ?", box, salt, proof, id);
        return { ok: true };
    }
    total() { return this.sql.exec("SELECT count(*) n, coalesce(sum(used), 0) used FROM people").one(); }
    join(id) {
        if (this.sql.exec("SELECT 1 FROM people WHERE id = ?", id).toArray().length) return true;
        if (this.total().n >= PEOPLE) return false;
        this.sql.exec("INSERT INTO people (id, since) VALUES (?, ?)", id, Date.now());
        return true;
    }
    grow(id, by) {
        if (by > 0) {
            const mine = this.sql.exec("SELECT used FROM people WHERE id = ?", id).toArray()[0];
            if (!mine || mine.used + by > EACH || this.total().used + by > SPACE) return false;
        }
        this.sql.exec("UPDATE people SET used = max(0, used + ?) WHERE id = ?", by, id);
        return true;
    }
    space(id) {
        const mine = this.sql.exec("SELECT used FROM people WHERE id = ?", id).toArray()[0]?.used || 0;
        return { used: mine, left: Math.max(0, Math.min(EACH - mine, SPACE - this.total().used)) };
    }
}

// The pieces of the files, spread over sixteen of these by how their name starts.
export class Shelf extends DurableObject {
    constructor(ctx, env) {
        super(ctx, env);
        this.sql = ctx.storage.sql;
        this.sql.exec("CREATE TABLE IF NOT EXISTS chunks (id TEXT PRIMARY KEY, data BLOB)");
    }
    put(id, data) { this.sql.exec("INSERT OR REPLACE INTO chunks (id, data) VALUES (?, ?)", id, data); }
    bring(id) { return this.sql.exec("SELECT data FROM chunks WHERE id = ?", id).toArray()[0]?.data || null; }
    drop(ids) { for (const id of ids) this.sql.exec("DELETE FROM chunks WHERE id = ?", id); }
}

// One person: their friends, what they share with each one, and the mailbox where things wait until their computer picks them up.
export class Person extends DurableObject {
    constructor(ctx, env) {
        super(ctx, env);
        this.sql = ctx.storage.sql;
        this.sql.exec(`
            CREATE TABLE IF NOT EXISTS own (k TEXT PRIMARY KEY, v TEXT) WITHOUT ROWID;
            CREATE TABLE IF NOT EXISTS invites (token TEXT PRIMARY KEY, until INTEGER) WITHOUT ROWID;
            CREATE TABLE IF NOT EXISTS friends (id TEXT PRIMARY KEY) WITHOUT ROWID;
            CREATE TABLE IF NOT EXISTS posts (post TEXT, version INTEGER, body TEXT, chunks TEXT, time INTEGER, PRIMARY KEY (post, version));
            CREATE TABLE IF NOT EXISTS grants (post TEXT, who TEXT, key TEXT, PRIMARY KEY (post, who)) WITHOUT ROWID;
            CREATE TABLE IF NOT EXISTS chunks (id TEXT PRIMARY KEY, post TEXT, size INTEGER) WITHOUT ROWID;
            CREATE TABLE IF NOT EXISTS mail (n INTEGER PRIMARY KEY AUTOINCREMENT, who TEXT, kind TEXT, body TEXT, time INTEGER);`);
        ctx.setWebSocketAutoResponse(new WebSocketRequestResponsePair("ping", "pong"));
    }
    all(q, ...a) { return this.sql.exec(q, ...a).toArray(); }
    other(id) { return this.env.PERSON.get(this.env.PERSON.idFromName(id)); }
    hub() { return this.env.HUB.get(this.env.HUB.idFromName("all")); }

    own(k) { return this.all("SELECT v FROM own WHERE k = ?", k)[0]?.v || null; }
    set(k, v) { this.sql.exec("INSERT OR REPLACE INTO own VALUES (?, ?)", k, v); }
    known(seat) {
        if (!this.own("in")) return "no";
        const mine = this.own("seat");
        return seat !== undefined && mine && mine !== seat ? "seat" : this.own("in");
    }
    enter() { if (!this.own("in")) this.set("in", "arrived"); }
    admit() { this.set("in", "member"); }
    sit(seat) {
        this.set("seat", seat);
        for (const s of this.ctx.getWebSockets()) try { s.close(4009, "seat"); } catch {}
        return { ok: true };
    }
    async forget() {
        const posts = this.all("SELECT DISTINCT post FROM posts UNION SELECT DISTINCT post FROM chunks").map(p => p.post);
        this.sql.exec("DELETE FROM posts");
        for (const p of posts) await this.tidy(p);
        const me = this.ctx.id.name;
        for (const f of this.all("SELECT id FROM friends")) await this.other(f.id).gone(me);
        for (const t of ["own", "invites", "friends", "grants", "mail"]) this.sql.exec(`DELETE FROM ${t}`);
        for (const s of this.ctx.getWebSockets()) try { s.close(4009, "seat"); } catch {}
    }
    keep(body) { this.set("vault", body); return { ok: true }; }
    kept() { return this.own("vault"); }

    // ── friends ──
    invite(token, lasts) {
        this.sql.exec("DELETE FROM invites WHERE until < ?", Date.now());
        if (this.all("SELECT 1 FROM invites").length >= 20) this.sql.exec("DELETE FROM invites WHERE token IN (SELECT token FROM invites ORDER BY until LIMIT 1)");
        const until = Date.now() + lasts;
        this.sql.exec("INSERT OR REPLACE INTO invites VALUES (?, ?)", token, until);
        return { ok: true, until };
    }
    // With the ticket of an invitation, or without it for whoever knows their name. Somebody who insists is still only one letter
    async knocked(token, who, hello) {
        if (!this.own("in")) return "nobody";
        if (token) {
            if (!this.all("SELECT 1 FROM invites WHERE token = ? AND until > ?", token, Date.now()).length) return "invite";
            this.sql.exec("DELETE FROM invites WHERE token = ?", token);
        } else if (this.all("SELECT 1 FROM mail WHERE kind = 'knock' AND who <> ?", who).length >= 50) return "full";
        this.sql.exec("DELETE FROM mail WHERE who = ? AND kind = 'knock'", who);
        await this.deliver(who, "knock", hello);
        return "ok";
    }
    befriend(id) { this.sql.exec("INSERT OR IGNORE INTO friends VALUES (?)", id); return { ok: true }; }
    // Somebody who is no longer anywhere. The last thing they say, that they are leaving, still arrives
    gone(id) {
        this.sql.exec("DELETE FROM friends WHERE id = ?", id); this.sql.exec("DELETE FROM grants WHERE who = ?", id); this.sql.exec("DELETE FROM mail WHERE who = ? AND kind <> 'bye'", id);
    }
    leave(id) {
        this.sql.exec("DELETE FROM friends WHERE id = ?", id); this.sql.exec("DELETE FROM grants WHERE who = ?", id); this.sql.exec("DELETE FROM mail WHERE who = ?", id);
        return { ok: true };
    }

    // ── the mailbox ──
    async hear(who, kind, body) {
        if (!this.all("SELECT 1 FROM friends WHERE id = ?", who).length) return false;
        await this.deliver(who, kind, body);
        return true;
    }
    async deliver(who, kind, body) {
        this.sql.exec("DELETE FROM mail WHERE n <= (SELECT max(n) - 2000 FROM mail)");
        const m = this.sql.exec("INSERT INTO mail (who, kind, body, time) VALUES (?, ?, ?, ?) RETURNING n, who, kind, body, time", who, kind, body, Date.now()).one();
        for (const s of this.ctx.getWebSockets()) try { s.send(JSON.stringify(m)); } catch {}
        if (!(await this.ctx.storage.getAlarm())) await this.ctx.storage.setAlarm(Date.now() + DAY);
    }
    async alarm() {
        this.sql.exec("DELETE FROM mail WHERE time < ?", Date.now() - WAITS);
        if (this.all("SELECT 1 FROM mail LIMIT 1").length) await this.ctx.storage.setAlarm(Date.now() + DAY);
    }
    async fetch() {
        const [mine, theirs] = Object.values(new WebSocketPair());
        this.ctx.acceptWebSocket(theirs);
        for (const m of this.all("SELECT n, who, kind, body, time FROM mail ORDER BY n LIMIT 2000")) theirs.send(JSON.stringify(m));
        return new Response(null, { status: 101, webSocket: mine });
    }
    webSocketMessage(s, m) { try { const n = JSON.parse(m).got; if (Number.isSafeInteger(n)) this.sql.exec("DELETE FROM mail WHERE n = ?", n); } catch {} }
    webSocketClose(s, code) { try { s.close(code === 1005 || code === 1006 ? 1000 : code); } catch {} }

    // ── what they share ──
    missing(ids) { const have = new Set(this.all("SELECT id FROM chunks").map(c => c.id)); return ids.filter(c => !have.has(c)); }
    shelf(id) { return this.env.SHELF.get(this.env.SHELF.idFromName(id[0])); }
    async shelve(id, post, data) {
        if (this.all("SELECT 1 FROM chunks WHERE id = ?", id).length) return "ok";
        if (!(await this.hub().grow(this.ctx.id.name, data.byteLength))) return "full";
        await this.shelf(id).put(id, data);
        this.sql.exec("INSERT OR IGNORE INTO chunks VALUES (?, ?, ?)", id, post, data.byteLength);
        return "ok";
    }
    async publish(me, post, { version, body, chunks, to }) {
        if (this.missing(chunks).length) return "missing";
        const last = this.all("SELECT max(version) v FROM posts WHERE post = ?", post)[0]?.v || 0;
        if (version < last) return "old";
        this.sql.exec("INSERT OR REPLACE INTO posts VALUES (?, ?, ?, ?, ?)", post, version, body, JSON.stringify(chunks), Date.now());
        this.sql.exec("DELETE FROM posts WHERE post = ? AND version <= ?", post, version - VERSIONS);
        this.sql.exec("DELETE FROM grants WHERE post = ?", post);
        const friends = new Set(this.all("SELECT id FROM friends").map(f => f.id));
        for (const t of to) if (friends.has(t.who)) this.sql.exec("INSERT INTO grants VALUES (?, ?, ?)", post, t.who, t.key);
        await this.tidy(post);
        for (const t of to) if (friends.has(t.who) && t.news) await this.other(t.who).hear(me, "post", t.news);
        return "ok";
    }
    async withdraw(me, post) {
        this.sql.exec("DELETE FROM posts WHERE post = ?", post); this.sql.exec("DELETE FROM grants WHERE post = ?", post);
        await this.tidy(post);
        return { ok: true };
    }
    // The pieces that no version names any more leave the shelf
    async tidy(post) {
        const named = new Set(this.all("SELECT chunks FROM posts WHERE post = ?", post).flatMap(p => JSON.parse(p.chunks)));
        const old = this.all("SELECT id, size FROM chunks WHERE post = ?", post).filter(c => !named.has(c.id));
        if (!old.length) return;
        const by = Map.groupBy(old, c => c.id[0]);
        for (const [k, l] of by) await this.shelf(k).drop(l.map(c => c.id));
        for (const c of old) this.sql.exec("DELETE FROM chunks WHERE id = ?", c.id);
        await this.hub().grow(this.ctx.id.name, -old.reduce((n, c) => n + c.size, 0));
    }
    posts(who, own) {
        if (!own && !this.all("SELECT 1 FROM friends WHERE id = ?", who).length) return null;
        const seen = own ? this.all("SELECT DISTINCT post, '' key FROM posts") : this.all("SELECT post, key FROM grants WHERE who = ?", who);
        return seen.map(p => ({ post: p.post, key: p.key, versions: this.all("SELECT version, body, time FROM posts WHERE post = ? ORDER BY version DESC", p.post) }));
    }
}
