//! Binary payload helper for tools/receipt.py. This process handles no signing keys.
//! "check" is a STARK check only. The Python verifier authenticates before parsing.
use std::io::{self, Read, Write};

use rule30_vdf::{
    air::Rule30PublicInputs,
    prover::{default_proof_options, valid_rows, verify_proof, ProofHash, Rule30Prover},
    trace::build_trace,
    PROFILE,
};
use winterfell::{
    crypto::{Digest, Hasher},
    math::{fields::f128::BaseElement, FieldElement},
    Proof,
};

const N: usize = 64;
const MAX_PAYLOAD: usize = 1 << 20;

fn field(bits: &[u8]) -> Vec<BaseElement> {
    bits.iter().map(|&b| BaseElement::from(b as u32)).collect()
}

fn main() -> Result<(), String> {
    let args: Vec<_> = std::env::args().collect();
    let [_, action, rows, challenge] = args.as_slice() else {
        return Err("expected emit|check ROWS CHALLENGE_HEX".into());
    };
    let rows = rows.parse::<usize>().map_err(|_| "bad row count")?;
    if !valid_rows(rows) || rows > 65536 {
        return Err("receipt requires 8 to 65536 rows, power of two".into());
    }
    let mut nonce = [0_u8; 32];
    hex::decode_to_slice(challenge, &mut nonce).map_err(|_| "expected 32 challenge bytes")?;

    // All 32 bytes are separately committed as public inputs, even though the
    // demo ring has only 64 cells. This seed is not a randomness beacon.
    let digest = ProofHash::hash(&[b"rule30/seed/v1\0".as_slice(), &nonce].concat()).as_bytes();
    let seed: [u8; N] = std::array::from_fn(|i| (digest[i / 8] >> (7 - i % 8)) & 1);
    let inputs = |final_state| Rule30PublicInputs {
        init_state: field(&seed),
        final_state,
        num_cells: N,
        trace_rows: rows,
        challenge: Some(nonce),
    };

    let mut prefix = b"rule30/receipt/v1\0".to_vec();
    prefix.extend_from_slice(PROFILE);
    prefix.push(0);
    prefix.extend_from_slice(&(rows as u32).to_be_bytes());
    prefix.extend_from_slice(&nonce);
    prefix.extend_from_slice(&seed);

    match action.as_str() {
        "emit" => {
            let (trace, end) = build_trace(&seed, rows);
            let statement = inputs(end);
            let prover = Rule30Prover::new(default_proof_options(), statement.clone());
            let proof = prover.prove_trace(trace)?;
            prefix.extend(
                statement
                    .final_state
                    .iter()
                    .map(|x| u8::from(*x == BaseElement::ONE)),
            );
            prefix.extend(proof.to_bytes());
            verify_proof(proof, statement)?;
            if prefix.len() > MAX_PAYLOAD {
                return Err("oversize receipt".into());
            }
            io::stdout().write_all(&prefix).map_err(|e| e.to_string())
        }
        "check" => {
            let mut data = Vec::new();
            io::stdin()
                .take(MAX_PAYLOAD as u64 + 1)
                .read_to_end(&mut data)
                .map_err(|e| e.to_string())?;
            if data.len() > MAX_PAYLOAD
                || data.len() <= prefix.len() + N
                || !data.starts_with(&prefix)
            {
                return Err("invalid receipt or different request".into());
            }
            let (end, bytes) = data[prefix.len()..].split_at(N);
            if end.iter().any(|&b| b > 1) {
                return Err("non-boolean final state".into());
            }
            let proof = Proof::from_bytes(bytes).map_err(|_| "invalid proof encoding")?;
            if proof.to_bytes() != bytes {
                return Err("non-canonical or trailing proof data".into());
            }
            verify_proof(proof, inputs(field(end)))?;
            println!("{}", hex::encode(end));
            Ok(())
        }
        _ => Err("expected emit or check".into()),
    }
}
