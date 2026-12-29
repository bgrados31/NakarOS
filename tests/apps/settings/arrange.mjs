// How the screens are put in order (apps/settings/Arrange.js): node tests/apps/settings/arrange.mjs
import { readFileSync } from 'node:fs';
import assert from 'node:assert/strict';
const code = readFileSync(new URL('../../../apps/settings/Arrange.js', import.meta.url), 'utf8').replace('.pragma library', '');
const A = new Function(code + '; return { boxes, moved, resized, over, size };')();
const screen = (name, x, y, w = 1920, h = 1080, more = {}) => ({ name, x, y, scale: 1, rotation: 0, enabled: true, primary: name === 'A', currentModeId: 'm', modes: [{ id: 'old', w: 640, h: 480, current: true }, { id: 'm', w, h }], ...more });
const at = l => Object.fromEntries(l.map(o => [o.name, [o.x, o.y]]));
const copy = l => structuredClone(l);
const two = [screen('A', 0, 0), screen('B', 1920, 0)];

assert.deepEqual(A.size(two[0]), { w: 1920, h: 1080 }, 'the size is that of the chosen mode, not of the one there was');
assert.deepEqual(at(A.moved(copy(two), 'B', -1500, 40, 120)), { A: [1920, 0], B: [0, 0] }, 'to the other side, lined up');
assert.deepEqual(at(A.moved(copy(two), 'B', 100, -900, 120)), { A: [0, 1080], B: [0, 0] }, 'above');
assert.deepEqual(at(A.moved(copy(two), 'B', 6000, 400, 120)), { A: [0, 0], B: [1920, 400] }, 'from far away it comes back beside, at its height');
const bigger = copy(two); bigger[0].scale = 1.25;
assert.deepEqual(at(A.resized(two, bigger, 'A')), { A: [0, 0], B: [1536, 0] }, 'a larger scale leaves no gap');
const turned = copy(two); turned[1].rotation = 90;
assert.deepEqual(at(A.resized(two, turned, 'B')), { A: [0, 0], B: [1920, 0] }, 'turned, in its place');
const off = copy(two); off[1].enabled = false; off[1].x = 0;
const on = copy(off); on[1].enabled = true;
assert.deepEqual(at(A.resized(off, on, 'B')), { A: [0, 0], B: [1920, 0] }, 'turned on, to the right');
const three = [screen('A', 0, 0), screen('B', 1920, 0), screen('C', 3840, 0)], without = copy(three); without[1].enabled = false;
assert.deepEqual(at(A.resized(three, without, 'B')).C, [1920, 0], 'without the one in the middle, together');
assert.deepEqual(at(A.moved(copy(three), 'B', 9000, 0, 120)), { A: [0, 0], B: [3840, 0], C: [1920, 0] }, 'the middle one to the end');

// Whatever is done: none over another, none apart, the corner at 0,0, and doing it again changes nothing
let seed = 7; const r = n => (seed = seed * 48271 % 2147483647) % n;
const kinds = [[1920, 1080], [2560, 1440], [3840, 2160], [1280, 800], [1080, 1920]];
for (let i = 0; i < 20000; i++) {
    const all = Array.from({ length: 2 + r(3) }, (_, k) => { const [w, h] = kinds[r(5)]; return screen('ABCD'[k], r(9000) - 3000, r(5000) - 2000, w, h, { scale: 1 + r(5) / 4, rotation: r(4) * 90 }); });
    const name = all[r(all.length)].name, out = A.moved(copy(all), name, r(9000) - 3000, r(5000) - 2000, r(2) * 150), b = A.boxes(out), said = JSON.stringify(b);
    for (const p of b) for (const q of b) assert(p === q || !A.over(p, q), 'one over another: ' + said);
    const seen = new Set([b[0]]), beside = (p, q) => (p.x + p.w === q.x || q.x + q.w === p.x) && p.y < q.y + q.h && q.y < p.y + p.h || (p.y + p.h === q.y || q.y + q.h === p.y) && p.x < q.x + q.w && q.x < p.x + p.w;
    for (const p of seen) for (const q of b) if (beside(p, q)) seen.add(q);
    assert.equal(seen.size, b.length, 'one apart: ' + said);
    assert.deepEqual([Math.min(...b.map(p => p.x)), Math.min(...b.map(p => p.y))], [0, 0]);
    const me = out.find(o => o.name === name); assert.deepEqual(at(A.moved(copy(out), name, me.x, me.y, 0)), at(out), 'it does not stay still: ' + said);
}
console.log('✔ screens in order');
