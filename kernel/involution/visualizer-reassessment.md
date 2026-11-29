# Reassessment: the Rule 30 involution AIR is not the Aquarius visualizer

2026-11-29. Against https://visualizer.aquariuslab.org/.

The census posted this morning stands. It does not describe the visualizer, and its Landauer quotes must not be pasted onto that machine.

## What the visualizer is

Its own description: "The exact Aquarius circulation in twelve coupled vessels, rendered live from the paper's equations. Explore the stream surfaces, the A9 travelling wave, the field and junctions, universal program networks, and the 180,737-junction AQ-8R machine."

The live client colors each junction from the carry, not from a cellular-automaton neighborhood. The bundle states: "Each junction sets particle speed, direction, density and colour from (a + b)/3: cobalt kill (0), silver propagate (1), amber generate (2)."

That is Theorem A10. Two bits and a bias window. Pressure (a+b)/3 in units of delta_P, carry trit a+b in {0, 1, 2}, detector bit NAND or NOR. The paper's circulation is the streamfunction Psi(u,w) = u(1-u-w^2) inside a closed ellipsoid, exact for Euler and Navier-Stokes at every viscosity. Twelve vessels on a ring, Z/12Z congruent to Trit x Z/4Z. The program sits in the field; the wiring is fixed. Controlled swaps permute wires and the stages run backward. The machine on screen is AQ-8R, 180,737 junctions.

Sources, not re-measured here:

- Visualizer: https://visualizer.aquariuslab.org/
- Paper page: https://aquariuslab.org/
- Article id on the visualizer: https://doi.org/10.5281/zenodo.24620018
- Junction API: https://api.aquariuslab.org/ (POST /v1/junction)
- Browser array: https://computer.aquariuslab.org/
- Engine: https://github.com/aquariuslab/aquarius
- Device CAD credit in the visualizer HTML: Kovach Enterprises, aquarius-a12-physical-prototype, CC BY 4.0. The scholarly article on the page is by lmtlssss. This note does not move that byline.

Published receipts on https://aquariuslab.org/research, cited as the site states them, not re-run in this pass:

- Bit-sliced netlist about 1.1x the speed and the energy efficiency of matched-width native code on a Tesla T4 (NVML, idle-subtracted). Peak quoted near 1.084e13 ticks/s and 1.456e11 ticks/J on two T4s.
- Full AQ-8R: about 4.031e13 junction evaluations/s and 1.028e12 evaluations/J on one T4.
- Fluidic controlled-swap means in the paper's simulations: 0.741, 0.826, and 0.950 kT ln 2 (S1, S2, S3). Separate quotes of 0.432 and 0.724 kT ln 2 for a Fredkin cell and a controlled swap.

Those are board joules and simulated fluid joules. They are not the Rule 30 ring drop.

## What the AIR census still says

Not re-executed in this reassessment. The checked port is `kernel/involution/involution-kernel.ts`, written up in `kernel/involution/involution-air-audit.md`. Goldilocks p = 2^64 - 2^32 + 1.

- Involution split of Rule 30 is degree 2 and boolean-sound: residue 0 on exactly 8 of 16 boolean 4-tuples.
- The same polynomial has 36 roots off the cube inside {0,1,2,3,4}^4. Booleanity x(x-1)=0 on every wire is still required. "No auxiliary column" is not "no booleanity constraint."
- Periodic Rule 30, width 8: image 223/256, drop 0.1991 bits/step, 0.0249 bits/cell. The local conditional entropy is 1/2 bit. Do not multiply 1/2 by the width.
- Rule 30R is bijective on pair-space through width 8. Landauer floor is 0 if the pair is kept. Discarding s^{t-1} returns the irreversible marginal.
- At 300 K, kT ln 2 times those bit counts is 1.435e-21 J/cell (local proxy) and 7.145e-23 J/cell (W=8 ring drop). The algebra does not scale with T. The floor does.

## What does not transfer

| Do not say of the visualizer | Why |
|---|---|
| Energy is 1.435e-21 or 7.145e-23 J per cell | Those are Rule 30 bit-counts times kT ln 2. Aquarius quotes kT ln 2 fractions for fluidic swaps, and NVML joules for the GPU. |
| 30R bijective through W=8 proves the circulation | Keeping a CA pair and keeping two vessels are the same bookkeeping idea. They are not the same map. |
| The degree-2 split certifies A10 | A10 is (a+b)/3 and a bias window. Rule 30 is s' = s_L XOR (s OR s_R). |
| Scale the 1/2 bit by 180,737 junctions | Already false on the ring. The per-cell drop fell as neighbors were shared. |
| The dyadic-tension Lagrangian is what the visualizer integrates | `Arbitration-Kernel-Dyadic-Tension.md` is a representation Lagrangian (motive vs context). The visualizer integrates Psi. |

## The one honest contact

Both refuse to bill an erasure they did not perform.

- Rule 30R: the pair (s^{t-1}, s^t) -> (s^t, s^{t+1}) is an involution, so the floor is 0 while the pair is retained.
- Aquarius: each wire is a pair of vessels; open channels exchange, the root pair holds the answer, stages run backward, and the controlled-swap network is the zero-erasure claim.

Quote either one. Do not add them. A local 1/2 bit is not a machine energy, and a simulated 0.74 kT ln 2 is not a STARK constraint.

The off-cube warning stays in force for the AIR only. If that polynomial is used inside a Goldilocks proof, the 36 non-boolean roots are still roots. That says nothing about the WebGPU picture of the twelve vessels.

## Arbitration kernel

Left where it was, as a separate note. It is not an equation of the visualizer and not a constraint of the involution split.
