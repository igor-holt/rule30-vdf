// =============================================================================
// Rule 30 VDF — Winterfell STARK Implementation
// Schema: ESF-2026-GEN-V3 / Rule30_VDF_Fp_Arithmetization
// Author: Igor Holt
//
// Trace layout (width = 2*N + 1 columns):
//   Columns 0..N-1      : spatial cells x_i  (boolean in F_p)
//   Columns N..2*N-1    : intermediate w_i   (OR gate output, boolean in F_p)
//   Column  2*N         : row index t        (0, 1, ..., T-1), degree anchor
//
// AIR constraints:
//   AIR-12  P_bool(x_i)  = x_i^2 - x_i                              == 0
//   AIR-12  P_bool(w_i)  = w_i^2 - w_i                              == 0
//   AIR-14  P_or(x,w)    = w_i - (x_i + x_{i+1} - x_i * x_{i+1})   == 0
//   AIR-15  P_xor(x,w,y) = y_i - (x_{i-1} + w_i - 2*x_{i-1}*w_i)  == 0
//   row     t' - (t + 1) = 0                                         (degree 1)
// =============================================================================

pub mod air;
pub mod prover;
pub mod trace;

/// Embedded in Winterfell trace metadata, which seeds the Fiat–Shamir transcript.
pub const PROFILE: &[u8] = b"rule30-vdf/winterfell/sha3-256/v2";

/// Keep the trace width strictly below 255 for Winterfell 0.13.1 deserialization.
pub const MAX_CELLS: usize = (winterfell::TraceInfo::MAX_TRACE_WIDTH - 2) / 2;

pub const DEFAULT_NUM_CELLS: usize = 64;
