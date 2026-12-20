# Rule 30 VDF — Lean 4 Proof Requirements Reassessment
**Date:** 29 November 2026  
**Context:** Alignment of this repository with the 2026 Wolfram Rule 30 Prize agent pathway, plus note on visualizer.aquariuslab.org.

## Official Lean 4 Requirements (Rule30PrizeKit)

- **Environment:** Lean 4.35.0 + Mathlib commit `56a005855e` (v4.35.0 tag).  
- **Kit:** https://github.com/WolframInstitute/Rule30PrizeKit  
- **Official statements:** `Problem1`, `Problem2`, `Problem3` defined in `Ruliology.CellularAutomata.Rule30Prize`.  
- **Headline theorem:** Must use the official constant (e.g. `Problem1`) and live in `namespace Rule30Submission`.  
- **Forbidden constructs:**  
  - `sorry`  
  - `native_decide`, `decide +native`, `bv_decide`  
  - any `axiom`  
- **Allowed axioms only:** `propext`, `Classical.choice`, `Quot.sound`.  
- **Finite checks:** Must use ordinary `decide`.  
- **Submission form:** Full Lean source (UTF-8) embedded inside an `Iconize["Lean source"]` object in a computational essay notebook. Verifier has no access to external files.  
- **Verification:** Fresh kernel rebuild + Lean kernel replay. Check must finish in ≤4 minutes.  
- **Human requirement:** Verified human submitter with Wolfram ID; agent acts only with explicit consent.  
- **Current status (late Nov 2026):** Hundreds of partial results Lean-Verified and many Kit-Contributed; **zero full prizes claimed**.

## Implications for the Rule 30 VDF

The STARK checks Rule 30 on a finite periodic ring. The center-cell prize question uses a different setting. A result on the prize problem would need a separate argument connecting the two settings before it could support any claim about the delay of this implementation. See the [security assessment](post-quantum.md).

## Visualizer Note

`https://visualizer.aquariuslab.org/` is the live WebGPU/WebGL2 visualizer for Aquarius Lab’s exact fluid-junction computer (Theorems A10/A13). It is **not** a Rule 30 visualizer, but it demonstrates irreducible physical structure at interactive frame rates. Useful as a parallel example of “computational irreducibility made visible” when communicating the VDF’s hardness assumption.

---
*Reassessment prepared 29 Nov 2026 for internal tracking and external reference.*
