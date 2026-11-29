/** Rule 30 / 30R AIR checks over the Goldilocks field. Exact on {0,1}; bigint mod p off the cube. */

export const P = (1n << 64n) - (1n << 32n) + 1n;
export const K_B = 1.380649e-23;
/** H(s_i | s_{i-1}, s_{i+1}, s_i') under the uniform 3-cell prior. Exactly 1/2. */
export const LOCAL_PREIMAGE_BITS = 0.5;

export function modp(x: bigint): bigint {
  const r = x % P;
  return r >= 0n ? r : r + P;
}

/** Naive composition s' − (s_L ⊕ (s ∨ s_R)). Degree 3. */
export function c30Naive(sn: bigint, sl: bigint, sm: bigint, sr: bigint): bigint {
  const orTerm = modp(sm + sr - sm * sr);
  const xorTerm = modp(sl + orTerm - 2n * sl * orTerm);
  return modp(sn - xorTerm);
}

/** Involution split: (s' ⊕ s_L) − (s ∨ s_R). Degree 2, no auxiliary column. */
export function c30Split(sn: bigint, sl: bigint, sm: bigint, sr: bigint): bigint {
  const lhs = sn + sl - 2n * sn * sl;
  const rhs = sm + sr - sm * sr;
  return modp(lhs - rhs);
}

/** (s' ⊕ s_prev ⊕ s_L) − (s ∨ s_R). Degree 3, no auxiliary column. */
export function c30rSplit(sn: bigint, sp: bigint, sl: bigint, sm: bigint, sr: bigint): bigint {
  const lhs =
    sn + sp + sl - 2n * (sn * sp + sn * sl + sp * sl) + 4n * sn * sp * sl;
  const rhs = sm + sr - sm * sr;
  return modp(lhs - rhs);
}

export function booleanity(x: bigint): bigint {
  return modp(x * (x - 1n));
}

/** Least-absolute residue when it is tiny; otherwise the canonical field element. */
export function residueText(r: bigint): string {
  if (r === 0n) return "0";
  if (r < 1000n) return r.toString();
  const neg = P - r;
  if (neg < 1000n) return `−${neg.toString()}`;
  return r.toString();
}

export type CubeRow = {
  sn: number;
  sl: number;
  sm: number;
  sr: number;
  sp: number;
  holds30: boolean;
  holdsR: boolean;
  split: bigint;
  naive: bigint;
  rev: bigint;
};

function cubeRow(sn: number, sl: number, sm: number, sr: number, sp: number): CubeRow {
  const split = c30Split(BigInt(sn), BigInt(sl), BigInt(sm), BigInt(sr));
  const naive = c30Naive(BigInt(sn), BigInt(sl), BigInt(sm), BigInt(sr));
  const rev = c30rSplit(BigInt(sn), BigInt(sp), BigInt(sl), BigInt(sm), BigInt(sr));
  const holds30 = sn === (sl ^ (sm | sr));
  const holdsR = sn === (sp ^ sl ^ (sm | sr));
  return { sn, sl, sm, sr, sp, holds30, holdsR, split, naive, rev };
}

export const AUDIT_30: CubeRow[] = (() => {
  const rows: CubeRow[] = [];
  for (let sn = 0; sn <= 1; sn++) {
    for (let sl = 0; sl <= 1; sl++) {
      for (let sm = 0; sm <= 1; sm++) {
        for (let sr = 0; sr <= 1; sr++) {
          const row = cubeRow(sn, sl, sm, sr, 0);
          if ((row.split === 0n) !== row.holds30 || (row.naive === 0n) !== row.holds30) {
            throw new Error(`Rule 30 unsound at ${sn},${sl},${sm},${sr}`);
          }
          rows.push(row);
        }
      }
    }
  }
  return rows;
})();

export const AUDIT_30R: CubeRow[] = (() => {
  const rows: CubeRow[] = [];
  for (let sn = 0; sn <= 1; sn++) {
    for (let sp = 0; sp <= 1; sp++) {
      for (let sl = 0; sl <= 1; sl++) {
        for (let sm = 0; sm <= 1; sm++) {
          for (let sr = 0; sr <= 1; sr++) {
            const row = cubeRow(sn, sl, sm, sr, sp);
            if ((row.rev === 0n) !== row.holdsR) {
              throw new Error(`Rule 30R unsound at ${sn},${sp},${sl},${sm},${sr}`);
            }
            rows.push(row);
          }
        }
      }
    }
  }
  return rows;
})();

export type OffCube = { scanned: number; booleanZeros: number; extraZeros: number };

/** Roots of the degree-2 split inside {0,1,2,3,4}^4. */
export const OFF_CUBE: OffCube = (() => {
  let booleanZeros = 0;
  let extraZeros = 0;
  const box = 5;
  for (let sn = 0; sn < box; sn++) {
    for (let sl = 0; sl < box; sl++) {
      for (let sm = 0; sm < box; sm++) {
        for (let sr = 0; sr < box; sr++) {
          if (c30Split(BigInt(sn), BigInt(sl), BigInt(sm), BigInt(sr)) !== 0n) continue;
          const onCube = sn < 2 && sl < 2 && sm < 2 && sr < 2;
          if (onCube) booleanZeros += 1;
          else extraZeros += 1;
        }
      }
    }
  }
  if (booleanZeros !== 8 || extraZeros !== 36) {
    throw new Error(`off-cube census changed: ${booleanZeros} boolean, ${extraZeros} extra`);
  }
  return { scanned: box ** 4, booleanZeros, extraZeros };
})();

export type RingRow = {
  width: number;
  states: number;
  image: number;
  fraction: number;
  lossBits: number;
  perCell: number;
};

function rule30Image(width: number): number {
  const states = 1 << width;
  const seen = new Uint8Array(states);
  let count = 0;
  for (let state = 0; state < states; state++) {
    let next = 0;
    for (let i = 0; i < width; i++) {
      const sl = (state >> ((i - 1 + width) % width)) & 1;
      const sm = (state >> i) & 1;
      const sr = (state >> ((i + 1) % width)) & 1;
      next |= (sl ^ (sm | sr)) << i;
    }
    if (seen[next] === 0) {
      seen[next] = 1;
      count += 1;
    }
  }
  return count;
}

export const RING_SWEEP: RingRow[] = (() => {
  const rows: RingRow[] = [];
  for (let width = 1; width <= 14; width++) {
    const states = 1 << width;
    const image = rule30Image(width);
    const lossBits = Math.log2(states / image);
    rows.push({
      width,
      states,
      image,
      fraction: image / states,
      lossBits,
      perCell: lossBits / width,
    });
  }
  const w8 = rows[7];
  if (!w8 || w8.image !== 223 || w8.states !== 256) {
    throw new Error("W=8 image is no longer 223/256");
  }
  return rows;
})();

function rule30RBijective(width: number): boolean {
  const bits = 2 * width;
  const states = 1 << bits;
  const seen = new Uint8Array(states);
  let count = 0;
  const mask = (1 << width) - 1;
  for (let pair = 0; pair < states; pair++) {
    const curr = pair & mask;
    const prev = (pair >> width) & mask;
    let next = 0;
    for (let i = 0; i < width; i++) {
      const sl = (curr >> ((i - 1 + width) % width)) & 1;
      const sm = (curr >> i) & 1;
      const sr = (curr >> ((i + 1) % width)) & 1;
      const pb = (prev >> i) & 1;
      next |= (pb ^ sl ^ (sm | sr)) << i;
    }
    const image = (curr << width) | next;
    if (seen[image] === 0) {
      seen[image] = 1;
      count += 1;
    }
  }
  return count === states;
}

/** Exhaustive symplectic check. null means this width was not enumerated. */
export const REV_BIJECTIVE: Record<number, boolean> = (() => {
  const out: Record<number, boolean> = {};
  for (let width = 1; width <= 8; width++) {
    const ok = rule30RBijective(width);
    if (!ok) throw new Error(`Rule 30R failed bijectivity at W=${width}`);
    out[width] = ok;
  }
  return out;
})();

export function landauerJoules(bits: number, kelvin: number): number {
  return bits * K_B * kelvin * Math.LN2;
}

export type Probe = { sn: number; sl: number; sm: number; sr: number; sp: number };

export type ProbeView = {
  split: bigint;
  naive: bigint;
  rev: bigint;
  bools: bigint[];
  onCube: boolean;
  holds30: boolean;
  holdsR: boolean;
};

export function inspect(p: Probe): ProbeView {
  const sn = BigInt(p.sn);
  const sl = BigInt(p.sl);
  const sm = BigInt(p.sm);
  const sr = BigInt(p.sr);
  const sp = BigInt(p.sp);
  const bools = [sn, sl, sm, sr, sp].map(booleanity);
  const onCube = bools.every((b) => b === 0n);
  const rule30Wires = p.sn < 2 && p.sl < 2 && p.sm < 2 && p.sr < 2;
  const orBit = p.sm | p.sr;
  const holds30 = rule30Wires && p.sn === (p.sl ^ orBit);
  const holdsR = rule30Wires && p.sp < 2 && p.sn === (p.sp ^ p.sl ^ orBit);
  return {
    split: c30Split(sn, sl, sm, sr),
    naive: c30Naive(sn, sl, sm, sr),
    rev: c30rSplit(sn, sp, sl, sm, sr),
    bools,
    onCube,
    holds30,
    holdsR,
  };
}

export const PROBE_BOOLEAN: Probe = { sn: 0, sl: 0, sm: 0, sr: 0, sp: 0 };
/** Degree-2 split vanishes; naive degree-3 residue is 4. Off the cube. */
export const PROBE_SPLIT_ONLY: Probe = { sn: 0, sl: 2, sm: 0, sr: 2, sp: 0 };
export const PROBE_REJECT: Probe = { sn: 1, sl: 0, sm: 0, sr: 0, sp: 0 };

export function ringAt(width: number): RingRow {
  const row = RING_SWEEP[width - 1];
  if (!row) throw new Error(`ring width ${width} not enumerated`);
  return row;
}
