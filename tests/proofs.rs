//! STARK proof tests for the Rule 30 VDF.
//!
//! Trace checks that do not build a proof live in `src/trace.rs`. These tests
//! run the real prover and verifier, so they are slower.

use rule30_vdf::prover::{ProofHash, MIN_PROOF_BITS};
use winterfell::math::fields::f128::BaseElement;
use winterfell::math::FieldElement;
use winterfell::Proof;

use rule30_vdf::air::Rule30PublicInputs;
use rule30_vdf::prover::{default_proof_options, verify_proof, Rule30Prover};
use rule30_vdf::trace::{build_trace, rule30_plain};

fn to_field(bits: &[u8]) -> Vec<BaseElement> {
    bits.iter()
        .map(|&bit| {
            assert!(bit <= 1, "tests only use boolean cells");
            if bit == 0 {
                BaseElement::ZERO
            } else {
                BaseElement::ONE
            }
        })
        .collect()
}

fn to_bits(cells: &[BaseElement]) -> Vec<u8> {
    cells
        .iter()
        .map(|cell| u8::from(*cell == BaseElement::ONE))
        .collect()
}

fn center_seed(num_cells: usize) -> Vec<u8> {
    let mut init = vec![0u8; num_cells];
    init[num_cells / 2] = 1;
    init
}

fn prove(init: &[u8], steps: usize) -> (Proof, Rule30PublicInputs) {
    let (trace, final_state) = build_trace(init, steps);
    let expected = rule30_plain(init, steps - 1);
    assert_eq!(
        to_bits(&final_state),
        expected,
        "prover trace diverged from the naive simulation"
    );

    let pub_inputs = Rule30PublicInputs {
        init_state: to_field(init),
        final_state,
        num_cells: init.len(),
        trace_rows: steps,
        challenge: None,
    };
    let prover = Rule30Prover::new(default_proof_options(), pub_inputs.clone());
    let proof = prover.prove_trace(trace).expect("proof generation failed");
    (proof, pub_inputs)
}

fn assert_verifies(proof: &Proof, pub_inputs: &Rule30PublicInputs) {
    assert_eq!(proof.trace_info().meta(), rule30_vdf::PROFILE);
    assert_eq!(proof.options(), &default_proof_options());
    assert!(proof
        .proven_security::<ProofHash>()
        .is_at_least(MIN_PROOF_BITS));
    let decoded = Proof::from_bytes(&proof.to_bytes()).expect("round-trip decode");
    assert_eq!(decoded, *proof);
    verify_proof(proof.clone(), pub_inputs.clone()).expect("honest proof was rejected");
}

#[test]
fn proofs_verify_for_several_delay_lengths() {
    // Trace length is the delay parameter. Row 0 is the input, so the proved
    // computation is `steps - 1` Rule 30 transitions.
    for steps in [8_usize, 32, 128] {
        let init = center_seed(8);
        let (proof, pub_inputs) = prove(&init, steps);
        assert_eq!(
            to_bits(&pub_inputs.final_state),
            rule30_plain(&init, steps - 1)
        );
        assert_verifies(&proof, &pub_inputs);
    }
}

#[test]
fn production_width_short_delay_verifies() {
    let init = center_seed(64);
    let (proof, pub_inputs) = prove(&init, 16);
    assert_verifies(&proof, &pub_inputs);
}

#[test]
fn edge_initial_states_verify() {
    // The all-zero ring and the N=2 pattern [1, 0] are fixed points. Their
    // Rule 30 columns are constant, which used to panic inside Winterfell.
    let cases: &[Vec<u8>] = &[
        vec![0, 0, 0, 0, 0, 0, 0, 0],
        vec![1, 1, 1, 1, 1, 1, 1, 1],
        vec![1],
        vec![1, 0],
        vec![1, 0, 0, 0, 0, 0, 0, 0],
        vec![0, 0, 0, 0, 0, 0, 0, 1],
    ];
    for init in cases {
        let (proof, pub_inputs) = prove(init, 16);
        assert_verifies(&proof, &pub_inputs);
    }
}

#[test]
fn wrong_output_is_rejected() {
    let init = center_seed(8);
    let (proof, pub_inputs) = prove(&init, 16);
    assert_verifies(&proof, &pub_inputs);

    let mut wrong = pub_inputs.clone();
    let first = wrong.final_state[0];
    wrong.final_state[0] = if first == BaseElement::ZERO {
        BaseElement::ONE
    } else {
        BaseElement::ZERO
    };
    let err = verify_proof(proof.clone(), wrong).expect_err("flipped output was accepted");
    assert!(
        err.contains("verification failed"),
        "unexpected rejection: {err}"
    );

    let mut wrong_init = pub_inputs.clone();
    wrong_init.init_state[1] = BaseElement::ONE;
    let err = verify_proof(proof, wrong_init).expect_err("flipped input was accepted");
    assert!(
        err.contains("verification failed"),
        "unexpected rejection: {err}"
    );
}

#[test]
fn tampered_proof_is_rejected() {
    let init = center_seed(8);
    let (proof, pub_inputs) = prove(&init, 16);
    let bytes = proof.to_bytes();
    assert!(bytes.len() > 8, "proof was unexpectedly tiny");

    let mut positions = vec![0, bytes.len() / 3, bytes.len() / 2, bytes.len() - 1];
    positions.sort_unstable();
    positions.dedup();

    for index in positions {
        let mut tampered = bytes.clone();
        tampered[index] ^= 0xff;
        match Proof::from_bytes(&tampered) {
            Err(_) => {}
            Ok(parsed) => {
                let err = verify_proof(parsed, pub_inputs.clone())
                    .expect_err("tampered proof at byte {index} was accepted");
                assert!(
                    err.contains("verification failed"),
                    "unexpected rejection at byte {index}: {err}"
                );
            }
        }
    }

    assert!(
        Proof::from_bytes(&[0_u8; 8]).is_err(),
        "a truncated all-zero blob deserialized as a proof"
    );
}

#[test]
fn verifier_rejects_other_lengths_even_when_the_endpoints_are_constant() {
    let (proof, mut inputs) = prove(&[0; 8], 16);
    inputs.trace_rows = 32;
    assert!(verify_proof(proof, inputs).is_err());
}

#[test]
fn verifier_requires_well_formed_endpoints_and_layout() {
    let (proof, inputs) = prove(&center_seed(8), 16);
    for invalid in 0..5 {
        let mut changed = inputs.clone();
        match invalid {
            0 => changed.num_cells = usize::MAX,
            1 => changed.init_state.clear(),
            2 => changed.final_state.push(BaseElement::ONE),
            3 => changed.final_state[0] = BaseElement::from(2_u32),
            _ => changed.trace_rows = 0,
        }
        assert!(verify_proof(proof.clone(), changed).is_err());
    }
}

#[test]
fn challenge_is_part_of_the_transcript() {
    let seed = center_seed(64);
    let (trace, final_state) = build_trace(&seed, 16);
    let inputs = Rule30PublicInputs {
        init_state: to_field(&seed),
        final_state,
        num_cells: seed.len(),
        trace_rows: 16,
        challenge: Some([0; 32]),
    };
    let proof = Rule30Prover::new(default_proof_options(), inputs.clone())
        .prove_trace(trace)
        .unwrap();
    assert_verifies(&proof, &inputs);
    let mut altered = [0; 32];
    altered[31] = 1;
    for challenge in [Some(altered), None] {
        let wrong = Rule30PublicInputs {
            challenge,
            ..inputs.clone()
        };
        assert!(verify_proof(proof.clone(), wrong).is_err());
    }
}

#[test]
fn only_the_pinned_profile_is_accepted() {
    use winterfell::{BatchingMethod::Linear, FieldExtension, ProofOptions, Prover};

    // Exercise the low-level prover independently of the checked prove_trace wrapper.
    let seed = center_seed(8);
    let (_, inputs) = prove(&seed, 16);
    for options in [
        ProofOptions::new(33, 8, 0, FieldExtension::None, 8, 31, Linear, Linear),
        ProofOptions::new(97, 16, 0, FieldExtension::Quadratic, 8, 31, Linear, Linear),
    ] {
        let prover = Rule30Prover::new(options, inputs.clone());
        let (trace, _) = build_trace(&seed, 16);
        assert!(prover.prove_trace(trace).is_err());
        let (trace, _) = build_trace(&seed, 16);
        let proof = prover.prove(trace).unwrap();
        assert!(verify_proof(proof, inputs.clone()).is_err());
    }
}

#[test]
fn missing_profile_tag_is_rejected() {
    use winterfell::{Prover, TraceTable};
    let (source, end) = build_trace(&[0; 4], 16);
    let mut untagged = TraceTable::new(9, 16);
    for row in 0..16 {
        for col in 0..9 {
            untagged.set(col, row, source.get(col, row));
        }
    }
    let inputs = Rule30PublicInputs {
        init_state: to_field(&[0; 4]),
        final_state: end,
        num_cells: 4,
        trace_rows: 16,
        challenge: None,
    };
    let prover = Rule30Prover::new(default_proof_options(), inputs.clone());
    let proof = prover.prove(untagged).unwrap();
    assert!(verify_proof(proof, inputs).is_err());
}

#[test]
fn largest_supported_width_round_trips() {
    let (proof, inputs) = prove(&center_seed(rule30_vdf::MAX_CELLS), 16);
    assert_verifies(&proof, &inputs);
}

#[test]
fn profile_constants_are_versioned() {
    use winterfell::{BatchingMethod::Linear, FieldExtension, ProofOptions};
    assert_eq!(rule30_vdf::PROFILE, b"rule30-vdf/winterfell/sha3-256/v2");
    assert_eq!(MIN_PROOF_BITS, 128);
    assert_eq!(
        default_proof_options(),
        ProofOptions::new(96, 16, 0, FieldExtension::Quadratic, 8, 31, Linear, Linear)
    );
}
