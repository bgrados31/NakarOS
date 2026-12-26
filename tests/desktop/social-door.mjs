// The sign-in of Clerk, as the tests need it: it lets in whoever the file says. Usage: node social-door.mjs PORT FILE   (FILE: {"sub":…,"name":…,"no":…})
import { createServer } from "node:http";
import { readFileSync } from "node:fs";
import { generateKeyPairSync, sign } from "node:crypto";
const [port, file] = process.argv.slice(2), me = `http://127.0.0.1:${port}`, { publicKey, privateKey } = generateKeyPairSync("rsa", { modulusLength: 2048 });
const b64 = v => Buffer.from(JSON.stringify(v)).toString("base64url"), who = () => JSON.parse(readFileSync(file));
const token = w => {
    const t = `${b64({ alg: "RS256", kid: "one", typ: "at+jwt" })}.${b64({ iss: me, sub: w.sub, client_id: w.client || "app", exp: Math.floor(Date.now() / 1000) + (w.lasts ?? 600) })}`;
    return `${t}.${sign("RSA-SHA256", Buffer.from(t), privateKey).toString("base64url")}`;
};
const asked = new Set();
createServer((q, r) => {
    let b = ""; q.on("data", d => b += d); q.on("end", () => {
        const say = (v, s = 200) => { r.writeHead(s, { "content-type": "application/json" }); r.end(JSON.stringify(v)); }, f = new URLSearchParams(b), w = who();
        if (q.url === "/.well-known/jwks.json") return say({ keys: [{ ...publicKey.export({ format: "jwk" }), kid: "one", alg: "RS256", use: "sig" }] });
        if (q.url === "/oauth/device_authorization") return say({ device_code: `d${Math.random()}`, user_code: "ABCD-EFGH", verification_uri_complete: `${me}/device?user_code=ABCD-EFGH`, expires_in: 60, interval: 1 });
        if (q.url === "/oauth/userinfo") return say({ given_name: w.name });
        const d = f.get("device_code");
        if (w.no) return say({ error: w.no }, 400);
        if (!asked.has(d)) { asked.add(d); return say({ error: "authorization_pending" }, 400); }
        say({ access_token: token(w), token_type: "Bearer" });
    });
}).listen(Number(port), "127.0.0.1");
