# Involution-split AIR: Rule 30 and symplectic Rule 30R

Goldilocks field `p = 2^64 - 2^32 + 1 = 18446744069414584321`.

Checked 2026-10-17. Boolean cube exhaustive. Ring image exhaustive for Rule 30, widths 1–14. Rule 30R pair-space exhaustive, widths 1–8.

## Constraints

Naive degree 3, one constraint, no aux column for the OR:

```
s' - (s_L ⊕ (s ∨ s_R)) ≡ 0
OR(a,b)  = a + b - a*b
XOR(a,b) = a + b - 2*a*b
```

Involution split, degree 2, zero auxiliary columns. XOR is an involution, so `s' = s_L ⊕ (s ∨ s_R)` is the same boolean statement as `s' ⊕ s_L = s ∨ s_R`:

```
(s' + s_L - 2*s'*s_L) - (s + s_R - s*s_R) ≡ 0
```

Rule 30R, degree 3, still no aux column. Update `s' = s_prev ⊕ s_L ⊕ (s ∨ s_R)`:

```
s' + s_prev + s_L
  - 2*(s'*s_prev + s'*s_L + s_prev*s_L)
  + 4*s'*s_prev*s_L
  - (s + s_R - s*s_R) ≡ 0
```

The pair map `(s^{t-1}, s^t) → (s^t, s^{t+1})` is an involution, hence bijective on every finite ring.

## Soundness on the cube

| Check | Result |
|---|---|
| Rule 30, 16 boolean 4-tuples | degree-2 split residue 0 iff the boolean rule holds (8 of 16) |
| Same tuples, degree-3 naive | agrees with the split on every boolean point |
| Rule 30R, 32 boolean 5-tuples | degree-3 reversible split residue 0 iff the boolean rule holds (16 of 32) |

They are not the same polynomial. Inside `{0,1,2,3,4}^4` (625 points) the degree-2 split has 8 boolean roots and **36 roots off the cube**. Teaching point: `(s', s_L, s, s_R) = (0, 2, 0, 2)` has split residue 0 and naive residue 4. Booleanity `x(x-1) = 0` on every wire is still required. "Zero auxiliary columns" means no OR/XOR witness, not an empty constraint system.

## Entropy, do not conflate

Local preimage ambiguity, uniform over the 8 neighborhoods:

`H(s_i | s_{i-1}, s_{i+1}, s_i') = 1/2 bit` exactly.

Contexts with two legal center bits, each probability 1/4: `(left, right, next) = (0,1,1)` and `(1,1,0)`. The other four occupied contexts are unique. Two contexts are empty.

This 1/2 bit is **not** the entropy the ring loses. Do not multiply it by the width.

Rule 30 on a periodic ring, exact image size:

| W | image / states | fraction | ring drop (bits) | per cell |
|---|---|---|---|---|
| 8 | 223 / 256 | 87.109375% | 0.1991 | 0.0249 |

Widths 1–14 were enumerated. The reachable fraction rises from 0.50 at W=1 toward the low 0.90s by W=12 (3816/4096). Global loss per cell falls as neighbor bits are shared.

Rule 30R: image fraction 1.000 on widths 1–8 (65,536 pair-states at W=8). Landauer floor is 0 if the pair is retained. Discarding `s^{t-1}` returns the irreversible marginal.

## Landauer at 300 K

`k_B = 1.380649e-23 J/K`. Floor is `H * k_B * T * ln 2`.

| Quantity | Bits | Joules / cell / step at 300 K |
|---|---|---|
| Local proxy `H = 1/2` | 0.5000 | 1.435e-21 |
| Ring drop per cell, W=8 | 0.0249 | 7.145e-23 |
| Rule 30R, pair kept | 0 | 0 |

The floor scales linearly with T. The algebra does not. 4 K and 77 K are the cryogenic reference points; 300 K is the room-temperature quote.

## What was executed

Boolean identities checked in exact integer arithmetic, then reduced mod p. Ring evolution uses periodic boundaries. Python `%` on a negative index is not the same as JavaScript `%`; the ring index for the left neighbor is `(i - 1 + W) mod W`.

Source of the checked port: `involution-kernel.ts` (same polynomials, same census asserts: 8 boolean zeros, 36 off-cube zeros, W=8 image 223, 30R bijective through W=8).
