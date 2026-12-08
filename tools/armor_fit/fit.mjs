// Measures each robot frame's body round the bones the worn armor sits on (DIRECTION_LOG 51) and prints the
// `fits` block of game/assets/data/armor_look.ron. Run from the repo root:
//   node tools/armor_fit/fit.mjs rain r6 c3 sc2
// Everything is in the bind pose (glTF: +Y up, +Z the body's front, -X its right), in metres, from the bone named
// (each fit's comment). Percentiles, not extremes, so a stray antenna or cable does not size a plate.
import fs from 'fs';

const CT = { 5121: 1, 5123: 2, 5125: 4, 5126: 4 };
const NC = { SCALAR: 1, VEC2: 2, VEC3: 3, VEC4: 4, MAT4: 16 };

function load(file) {
  const b = fs.readFileSync(file);
  if (b.readUInt32LE(0) !== 0x46546c67) throw new Error(`${file}: not a GLB (a Git LFS pointer?)`);
  const jl = b.readUInt32LE(12);
  const j = JSON.parse(b.slice(20, 20 + jl).toString());
  const bin = 20 + jl + 8;
  const acc = (i) => {
    const a = j.accessors[i];
    const bv = j.bufferViews[a.bufferView];
    const sz = CT[a.componentType];
    const n = NC[a.type];
    const stride = bv.byteStride || n * sz;
    const base = bin + (bv.byteOffset || 0) + (a.byteOffset || 0);
    const out = [];
    for (let k = 0; k < a.count; k++) {
      const row = [];
      for (let c = 0; c < n; c++) {
        const o = base + k * stride + c * sz;
        let v = 0;
        if (a.componentType === 5126) v = b.readFloatLE(o);
        else if (a.componentType === 5121) v = b.readUInt8(o) / (a.normalized ? 255 : 1);
        else if (a.componentType === 5123) v = b.readUInt16LE(o) / (a.normalized ? 65535 : 1);
        else if (a.componentType === 5125) v = b.readUInt32LE(o);
        row.push(v);
      }
      out.push(row);
    }
    return out;
  };
  return { j, acc };
}

// The bind pose's bone positions: the inverse bind matrices' inverses (only their translations are needed: every
// matrix here is a rotation and a translation, so -R^T t).
function bindPositions(j, acc) {
  const skin = j.skins[0];
  const ibm = acc(skin.inverseBindMatrices);
  const names = skin.joints.map((n) => j.nodes[n].name.replace(/^.*:/, ''));
  const pos = {};
  names.forEach((n, i) => {
    const m = ibm[i];
    const t = [m[12], m[13], m[14]];
    // columns of R: m[0..3], m[4..7], m[8..11]; -R^T t
    pos[n] = [0, 1, 2].map((c) => -(m[c * 4] * t[0] + m[c * 4 + 1] * t[1] + m[c * 4 + 2] * t[2]));
  });
  return { pos, names };
}

const sub = (a, b) => a.map((v, i) => v - b[i]);
const dot = (a, b) => a.reduce((s, v, i) => s + v * b[i], 0);
const scale = (a, s) => a.map((v) => v * s);
const norm = (a) => scale(a, 1 / Math.hypot(...a));
const cross = (a, b) => [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]];
const reject = (a, n) => norm(sub(a, scale(n, dot(a, n))));
const pct = (xs, p) => {
  if (!xs.length) return 0;
  const s = [...xs].sort((x, y) => x - y);
  return s[Math.min(s.length - 1, Math.max(0, Math.round(p * (s.length - 1))))];
};
const r3 = (v) => (Math.round(v * 1000) / 1000).toFixed(3);

function fit(model) {
  const { j, acc } = load(`game/assets/characters/${model}/${model}.glb`);
  const { pos, names } = bindPositions(j, acc);
  // The body's frame, as the game builds it (render/armor.rs `BodyFrame`).
  const up = norm(sub(pos.neck_01, pos.pelvis));
  const right = reject(sub(pos.upperarm_r, pos.upperarm_l), up);
  const front = cross(up, right);
  // LOD0's vertices, each with the bone that moves it most.
  const node = j.nodes.find((n) => n.mesh !== undefined && /LOD0/.test(n.name));
  const verts = [];
  for (const p of j.meshes[node.mesh].primitives) {
    const P = acc(p.attributes.POSITION), J = acc(p.attributes.JOINTS_0), W = acc(p.attributes.WEIGHTS_0);
    for (let k = 0; k < P.length; k++) {
      let best = 0;
      for (let c = 1; c < 4; c++) if (W[k][c] > W[k][best]) best = c;
      verts.push([P[k], names[J[k][best]]]);
    }
  }
  const of = (bones) => verts.filter(([, b]) => bones.includes(b)).map(([p]) => p);
  // The head, from the head bone.
  const head = of(['head']).map((p) => sub(p, pos.head));
  const headFit = {
    half_w: pct(head.map((d) => Math.abs(dot(d, right))), 0.97),
    top: pct(head.map((d) => dot(d, up)), 0.99),
    front: pct(head.map((d) => dot(d, front)), 0.97),
    back: -pct(head.map((d) => dot(d, front)), 0.03),
  };
  // The chest, from spine_03: its band from 5 cm below the bone to the neck.
  const chestAll = of(['spine_03', 'spine_02']).map((p) => sub(p, pos.spine_03));
  const neckUp = dot(sub(pos.neck_01, pos.spine_03), up);
  const chest = chestAll.filter((d) => dot(d, up) > -0.05 && dot(d, up) < neckUp);
  const torsoFit = {
    half_w: pct(chest.map((d) => Math.abs(dot(d, right))), 0.95),
    front: pct(chest.map((d) => dot(d, front)), 0.97),
    back: -pct(chest.map((d) => dot(d, front)), 0.03),
    top: pct(chestAll.map((d) => dot(d, up)), 0.97),
    bottom: -pct(of(['spine_02', 'spine_01']).map((p) => dot(sub(p, pos.spine_03), up)), 0.03),
  };
  // A limb's cross-section over the middle of its bone: `out` toward the plate's face (arms: up in the T-pose, the
  // outside of an arm; legs: the front), `side` across it.
  const limb = (bone, child, face) => {
    const o = pos[bone];
    const axis = norm(sub(pos[child], o));
    const length = Math.hypot(...sub(pos[child], o));
    const p = reject(face, axis);
    const q = cross(axis, p);
    const all = of([bone, `${bone.replace(/_[lr]$/, '')}_twist_01${bone.slice(-2)}`, `${bone.replace(/_[lr]$/, '')}_twist_02${bone.slice(-2)}`])
      .map((v) => sub(v, o));
    // A rigid low-poly part can have no vertices mid-bone (a rod with vertices only at its ends): then all of it.
    const mid = all.filter((d) => dot(d, axis) > 0.2 * length && dot(d, axis) < 0.8 * length);
    const ds = mid.length >= 8 ? mid : all.filter((d) => dot(d, axis) > -0.02 && dot(d, axis) < length + 0.02);
    return {
      out: pct(ds.map((d) => dot(d, p)), 0.97),
      side: pct(ds.map((d) => Math.abs(dot(d, q))), 0.95),
    };
  };
  const side = (s) => ({
    upperarm: limb(`upperarm_${s}`, `lowerarm_${s}`, up),
    lowerarm: limb(`lowerarm_${s}`, `hand_${s}`, up),
    thigh: limb(`thigh_${s}`, `calf_${s}`, front),
    calf: limb(`calf_${s}`, `foot_${s}`, front),
  });
  return { head: headFit, torso: torsoFit, l: side('l'), r: side('r') };
}

const ron = (o) =>
  '(' + Object.entries(o).map(([k, v]) => `${k}: ${typeof v === 'number' ? r3(v) : ron(v)}`).join(', ') + ')';

const models = process.argv.slice(2);
console.log('    fits: {');
for (const m of models) {
  const f = fit(m);
  console.log(`        "${m}": (`);
  console.log(`            head: ${ron(f.head)},`);
  console.log(`            torso: ${ron(f.torso)},`);
  console.log(`            l: ${ron(f.l)},`);
  console.log(`            r: ${ron(f.r)},`);
  console.log('        ),');
}
console.log('    },');
