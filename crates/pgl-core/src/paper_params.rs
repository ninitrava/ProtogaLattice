//! ProtogaLattice v4, Section 6.1 (Tables 2 and 3).
//!
//! The manuscript specifies modulus bit lengths, not exact primes. `Q70` and
//! `Q74` are explicit implementation choices with the specified bit lengths and
//! q = 33 (mod 64), as required by Lemma 2 with d' = 16. The constants include
//! complete Lucas primality certificates. They are not values quoted from the
//! paper. The profiles reproduce paper parameters, not a security certification.
//!
//! The user specified uniform C_{64,3,48} for y and uniform diagonal F_(q^4)
//! for delta/alpha; see sampling.rs and crt_field.rs. The 70-bit small-ball
//! strong-set justification remains unresolved by the paper's sufficient bound.
//! These profiles do not certify protocol soundness or concrete security.

use crate::{ProtocolParams, Result, RingContext};

pub const SOURCE_SHA256: &str = "4c9536f1b9d0c25eac7722be67ffa1de3b9633fe15b3e6bf8167c92cd20ee3b6";
pub const Q70: u128 = 1_167_984_008_789_062_500_001;
pub const Q74: u128 = 18_845_094_946_289_062_500_001;
pub const RING_DEGREE: usize = 64;
/// Number of irreducible factors of X^64 + 1; each factor has degree 4.
pub const NTT_SPLITTING_COUNT: usize = 16;
pub const CHALLENGE_OPERATOR_BOUND: i128 = 48;
pub const CHALLENGE_COEFFICIENT_BOUND: i128 = 3;
pub const FRESH_BOUND: i128 = 1;
pub const BOOT_ARITY: usize = 2;
pub const DECOMPOSITION_BASE: i128 = 6_912;
pub const MAIN_BOUND: i128 = 995_184;

/// One factor p^e of q-1 and a Lucas witness a. Checking the product of all
/// factors equals q-1, a^(q-1)=1 and gcd(a^((q-1)/p)-1,q)=1 for each p proves
/// primality, because every p listed here is one of 2,3,5,7.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PrimeCertificateFactor {
    pub prime: u128,
    pub exponent: u32,
    pub witness: u128,
}

pub const Q70_CERTIFICATE: [PrimeCertificateFactor; 4] = [
    PrimeCertificateFactor {
        prime: 2,
        exponent: 5,
        witness: 11,
    },
    PrimeCertificateFactor {
        prime: 3,
        exponent: 7,
        witness: 2,
    },
    PrimeCertificateFactor {
        prime: 5,
        exponent: 22,
        witness: 2,
    },
    PrimeCertificateFactor {
        prime: 7,
        exponent: 1,
        witness: 2,
    },
];
pub const Q74_CERTIFICATE: [PrimeCertificateFactor; 4] = [
    PrimeCertificateFactor {
        prime: 2,
        exponent: 5,
        witness: 11,
    },
    PrimeCertificateFactor {
        prime: 3,
        exponent: 8,
        witness: 3,
    },
    PrimeCertificateFactor {
        prime: 5,
        exponent: 17,
        witness: 3,
    },
    PrimeCertificateFactor {
        prime: 7,
        exponent: 6,
        witness: 2,
    },
];

/// One row of Table 3. Sizes and depths are transcribed paper claims; they are
/// kept separate from implementation serialization lengths and measurements.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PaperProfile {
    pub relation_degree: usize,
    pub log2_scalar_witness_length: u32,
    pub fold_arity: usize,
    pub modulus_bits: u32,
    pub commitment_rank: usize,
    pub accumulator_kib: f64,
    pub fold_kib: f64,
    pub boot_kib: f64,
    pub range_kib: f64,
    pub amortized_kib: f64,
    pub oracle_calls_per_cycle: usize,
    pub paper_depth: u64,
}

impl PaperProfile {
    pub const fn modulus(&self) -> u128 {
        if self.modulus_bits == 70 {
            Q70
        } else {
            Q74
        }
    }

    /// n=m packed ring constraints, with mN=2^27 or 2^30.
    pub const fn witness_width(&self) -> usize {
        1usize << (self.log2_scalar_witness_length - 6)
    }

    pub const fn row_count(&self) -> usize {
        self.witness_width()
    }

    pub const fn beta_length(&self) -> usize {
        (self.log2_scalar_witness_length - 6) as usize
    }

    /// Theorem 2: gamma' = T gamma + ((2k-1)T+1)B.
    pub const fn folded_bound(&self) -> i128 {
        CHALLENGE_OPERATOR_BOUND * MAIN_BOUND
            + ((2 * self.fold_arity as i128 - 1) * CHALLENGE_OPERATOR_BOUND + 1) * FRESH_BOUND
    }

    /// These are full Table 3 dimensions. Tests and calibration workloads may
    /// explicitly reduce witness_width, but must label that result as scaled.
    pub fn protocol_params(&self) -> Result<ProtocolParams> {
        let params = ProtocolParams {
            ring: RingContext::new(self.modulus(), RING_DEGREE)?,
            witness_width: self.witness_width(),
            commitment_rank: self.commitment_rank,
            fold_arity: self.fold_arity,
            boot_arity: BOOT_ARITY,
            relation_degree: self.relation_degree,
            fresh_bound: FRESH_BOUND,
            main_bound: MAIN_BOUND,
            folded_bound: self.folded_bound(),
            base: DECOMPOSITION_BASE,
            // Coefficient l1 is the exact induced infinity norm for negacyclic
            // multiplication over Z. This bound alone does not specify C.
            challenge_l1_bound: CHALLENGE_OPERATOR_BOUND,
            challenge_coefficient_bound: CHALLENGE_COEFFICIENT_BOUND,
            max_cycles: self.paper_depth,
        };
        params.validate()?;
        Ok(params)
    }
}

/// Table 2's extension degree. Figure 5 as printed uses base-field
/// challenges, which is the variant implemented in `pgl-range`.
pub const RANGE_EXTENSION_DEGREE: usize = 2;
pub const RANGE_EXTENSION_LOG_BLOCKS: usize = 5;
pub const MAIN_TERNARY_DIGITS: usize = 14;
pub const FOLDED_TERNARY_DIGITS: usize = 17;

/// Table 3 in its printed order. All sizes are KiB and exclude fresh commitments.
pub const PAPER_PROFILES: [PaperProfile; 12] = [
    PaperProfile {
        relation_degree: 2,
        log2_scalar_witness_length: 27,
        fold_arity: 1,
        modulus_bits: 70,
        commitment_rank: 37,
        accumulator_kib: 54.0,
        fold_kib: 12.0,
        boot_kib: 22.4,
        range_kib: 59.6,
        amortized_kib: 94.1,
        oracle_calls_per_cycle: 39,
        paper_depth: 537,
    },
    PaperProfile {
        relation_degree: 2,
        log2_scalar_witness_length: 27,
        fold_arity: 2,
        modulus_bits: 70,
        commitment_rank: 38,
        accumulator_kib: 55.1,
        fold_kib: 13.1,
        boot_kib: 23.0,
        range_kib: 62.3,
        amortized_kib: 49.2,
        oracle_calls_per_cycle: 39,
        paper_depth: 549,
    },
    PaperProfile {
        relation_degree: 2,
        log2_scalar_witness_length: 27,
        fold_arity: 3,
        modulus_bits: 74,
        commitment_rank: 54,
        accumulator_kib: 76.8,
        fold_kib: 15.6,
        boot_kib: 33.5,
        range_kib: 77.5,
        amortized_kib: 42.2,
        oracle_calls_per_cycle: 39,
        paper_depth: 63_192,
    },
    PaperProfile {
        relation_degree: 2,
        log2_scalar_witness_length: 30,
        fold_arity: 1,
        modulus_bits: 70,
        commitment_rank: 37,
        accumulator_kib: 55.7,
        fold_kib: 13.7,
        boot_kib: 22.4,
        range_kib: 63.1,
        amortized_kib: 99.2,
        oracle_calls_per_cycle: 42,
        paper_depth: 537,
    },
    PaperProfile {
        relation_degree: 2,
        log2_scalar_witness_length: 30,
        fold_arity: 2,
        modulus_bits: 70,
        commitment_rank: 38,
        accumulator_kib: 56.8,
        fold_kib: 14.8,
        boot_kib: 23.0,
        range_kib: 65.8,
        amortized_kib: 51.8,
        oracle_calls_per_cycle: 42,
        paper_depth: 549,
    },
    PaperProfile {
        relation_degree: 2,
        log2_scalar_witness_length: 30,
        fold_arity: 3,
        modulus_bits: 74,
        commitment_rank: 54,
        accumulator_kib: 78.6,
        fold_kib: 17.3,
        boot_kib: 33.5,
        range_kib: 81.2,
        amortized_kib: 44.0,
        oracle_calls_per_cycle: 42,
        paper_depth: 63_192,
    },
    PaperProfile {
        relation_degree: 5,
        log2_scalar_witness_length: 27,
        fold_arity: 1,
        modulus_bits: 70,
        commitment_rank: 38,
        accumulator_kib: 55.1,
        fold_kib: 13.7,
        boot_kib: 37.7,
        range_kib: 60.2,
        amortized_kib: 111.6,
        oracle_calls_per_cycle: 39,
        paper_depth: 561,
    },
    PaperProfile {
        relation_degree: 5,
        log2_scalar_witness_length: 27,
        fold_arity: 2,
        modulus_bits: 70,
        commitment_rank: 38,
        accumulator_kib: 55.1,
        fold_kib: 27.9,
        boot_kib: 37.7,
        range_kib: 62.3,
        amortized_kib: 64.0,
        oracle_calls_per_cycle: 39,
        paper_depth: 561,
    },
    PaperProfile {
        relation_degree: 5,
        log2_scalar_witness_length: 27,
        fold_arity: 3,
        modulus_bits: 74,
        commitment_rank: 54,
        accumulator_kib: 76.8,
        fold_kib: 81.5,
        boot_kib: 49.1,
        range_kib: 77.5,
        amortized_kib: 69.4,
        oracle_calls_per_cycle: 39,
        paper_depth: 63_192,
    },
    PaperProfile {
        relation_degree: 5,
        log2_scalar_witness_length: 30,
        fold_arity: 1,
        modulus_bits: 70,
        commitment_rank: 38,
        accumulator_kib: 56.8,
        fold_kib: 15.3,
        boot_kib: 37.7,
        range_kib: 63.6,
        amortized_kib: 116.7,
        oracle_calls_per_cycle: 42,
        paper_depth: 561,
    },
    PaperProfile {
        relation_degree: 5,
        log2_scalar_witness_length: 30,
        fold_arity: 2,
        modulus_bits: 70,
        commitment_rank: 38,
        accumulator_kib: 56.8,
        fold_kib: 29.5,
        boot_kib: 37.7,
        range_kib: 65.8,
        amortized_kib: 66.6,
        oracle_calls_per_cycle: 42,
        paper_depth: 561,
    },
    PaperProfile {
        relation_degree: 5,
        log2_scalar_witness_length: 30,
        fold_arity: 3,
        modulus_bits: 74,
        commitment_rank: 54,
        accumulator_kib: 78.6,
        fold_kib: 83.3,
        boot_kib: 49.1,
        range_kib: 81.2,
        amortized_kib: 71.2,
        oracle_calls_per_cycle: 42,
        paper_depth: 63_192,
    },
];
