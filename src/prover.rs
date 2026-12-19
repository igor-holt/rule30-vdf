// =============================================================================
// Prover + Verifier wrappers for Rule 30 VDF.
// Winterfell 0.13.1 API.
// =============================================================================

use winterfell::matrix::ColMatrix;
use winterfell::AuxRandElements;
use winterfell::{
    crypto::{hashers::Sha3_256, DefaultRandomCoin, MerkleTree},
    math::{fields::f128::BaseElement, FieldElement, StarkField},
    AcceptableOptions, BatchingMethod, CompositionPoly, CompositionPolyTrace,
    ConstraintCompositionCoefficients, DefaultConstraintCommitment, DefaultConstraintEvaluator,
    DefaultTraceLde, FieldExtension, PartitionOptions, Proof, ProofOptions, Prover, StarkDomain,
    Trace, TraceInfo, TracePolyTable, TraceTable,
};

use crate::air::{Rule30Air, Rule30PublicInputs};

/// One hash for the Merkle commitments, public coin, prover and verifier.
pub type ProofHash = Sha3_256<BaseElement>;
pub const MIN_PROOF_BITS: u32 = 128;

pub fn valid_rows(rows: usize) -> bool {
    rows >= TraceInfo::MIN_TRACE_LENGTH
        && rows.is_power_of_two()
        && rows <= u32::MAX as usize / default_proof_options().blowup_factor()
}

fn check_statement(info: &TraceInfo, inputs: &Rule30PublicInputs) -> Result<(), String> {
    let n = inputs.num_cells;
    if !(1..=crate::MAX_CELLS).contains(&n)
        || inputs.init_state.len() != n
        || inputs.final_state.len() != n
        || !valid_rows(inputs.trace_rows)
        || inputs
            .init_state
            .iter()
            .chain(&inputs.final_state)
            .any(|&x| x != BaseElement::ZERO && x != BaseElement::ONE)
    {
        return Err("invalid Rule 30 public inputs".into());
    }
    let expected = TraceInfo::with_meta(2 * n + 1, inputs.trace_rows, crate::PROFILE.to_vec());
    if info != &expected {
        return Err("unexpected profile, trace length or layout".into());
    }
    Ok(())
}

// -- Prover -------------------------------------------------------------------

pub struct Rule30Prover {
    options: ProofOptions,
    pub_inputs: Rule30PublicInputs,
}

impl Rule30Prover {
    pub fn new(options: ProofOptions, pub_inputs: Rule30PublicInputs) -> Self {
        Self {
            options,
            pub_inputs,
        }
    }

    pub fn prove_trace(&self, trace: TraceTable<BaseElement>) -> Result<Proof, String> {
        check_statement(trace.info(), &self.pub_inputs)?;
        if self.options != default_proof_options() {
            return Err("unsupported proof options".into());
        }
        Prover::prove(self, trace).map_err(|e| format!("proof generation failed: {e}"))
    }
}

impl Prover for Rule30Prover {
    type BaseField = BaseElement;
    type Air = Rule30Air;
    type Trace = TraceTable<BaseElement>;
    type HashFn = ProofHash;
    type VC = MerkleTree<Self::HashFn>;
    type RandomCoin = DefaultRandomCoin<Self::HashFn>;
    type TraceLde<E: FieldElement<BaseField = Self::BaseField>> =
        DefaultTraceLde<E, Self::HashFn, Self::VC>;
    type ConstraintCommitment<E: FieldElement<BaseField = Self::BaseField>> =
        DefaultConstraintCommitment<E, Self::HashFn, Self::VC>;
    type ConstraintEvaluator<'a, E: FieldElement<BaseField = Self::BaseField>> =
        DefaultConstraintEvaluator<'a, Self::Air, E>;

    fn get_pub_inputs(&self, _trace: &Self::Trace) -> Rule30PublicInputs {
        self.pub_inputs.clone()
    }

    fn options(&self) -> &ProofOptions {
        &self.options
    }

    fn new_trace_lde<E: FieldElement<BaseField = Self::BaseField>>(
        &self,
        trace_info: &TraceInfo,
        main_trace: &ColMatrix<Self::BaseField>,
        domain: &StarkDomain<Self::BaseField>,
        partition_option: PartitionOptions,
    ) -> (Self::TraceLde<E>, TracePolyTable<E>) {
        DefaultTraceLde::new(trace_info, main_trace, domain, partition_option)
    }

    fn new_evaluator<'a, E: FieldElement<BaseField = Self::BaseField>>(
        &self,
        air: &'a Self::Air,
        aux_rand_elements: Option<AuxRandElements<E>>,
        composition_coefficients: ConstraintCompositionCoefficients<E>,
    ) -> Self::ConstraintEvaluator<'a, E> {
        DefaultConstraintEvaluator::new(air, aux_rand_elements, composition_coefficients)
    }

    fn build_constraint_commitment<E: FieldElement<BaseField = Self::BaseField>>(
        &self,
        composition_poly_trace: CompositionPolyTrace<E>,
        num_constraint_composition_columns: usize,
        domain: &StarkDomain<Self::BaseField>,
        partition_options: PartitionOptions,
    ) -> (Self::ConstraintCommitment<E>, CompositionPoly<E>) {
        DefaultConstraintCommitment::new(
            composition_poly_trace,
            num_constraint_composition_columns,
            domain,
            partition_options,
        )
    }
}

// -- Verification wrapper -----------------------------------------------------

pub fn verify_proof(proof: Proof, pub_inputs: Rule30PublicInputs) -> Result<(), String> {
    check_statement(proof.trace_info(), &pub_inputs)
        .map_err(|e| format!("verification failed: {e}"))?;
    // The context is supplied by the proof. Check it before the library evaluates
    // the security policy. The AIR has 4N+1 transitions and 2N+1 assertions.
    if proof.options() != &default_proof_options()
        || proof.context.field_modulus_bytes() != BaseElement::get_modulus_le_bytes()
        || proof.context.num_constraints() != 6 * pub_inputs.num_cells + 2
        || proof.trace_queries.len() != 1
        || proof.num_unique_queries == 0
        || usize::from(proof.num_unique_queries) > proof.options().num_queries()
    {
        return Err("verification failed: unexpected proof context".into());
    }
    // This is Winterfell's protocol policy, not a quantum-security category.
    let acceptable = AcceptableOptions::MinProvenSecurity(MIN_PROOF_BITS);
    winterfell::verify::<Rule30Air, ProofHash, DefaultRandomCoin<ProofHash>, MerkleTree<ProofHash>>(
        proof,
        pub_inputs,
        &acceptable,
    )
    .map_err(|e| format!("verification failed: {e}"))
}

pub fn default_proof_options() -> ProofOptions {
    ProofOptions::new(
        96, // num_queries
        16, // blowup_factor
        0,  // grinding_factor
        FieldExtension::Quadratic,
        8,                      // FRI folding factor
        31,                     // FRI max remainder poly degree
        BatchingMethod::Linear, // composition polynomial batching
        BatchingMethod::Linear, // DEEP polynomial batching
    )
}

#[cfg(test)]
mod tests {
    use super::ProofHash;
    use winterfell::crypto::{Digest, Hasher};

    #[test]
    fn sha3_256_known_answer() {
        assert_eq!(
            hex::encode(ProofHash::hash(b"abc").as_bytes()),
            "3a985da74fe225b2045c172d6bd390bd855f086e3e9d525b46bfe24511431532"
        );
    }
}
