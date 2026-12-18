//! Reference benchmark with live OS-random interactive verifier challenges.
mod support;
use pgl_core::{
    paper_params::*,
    sampling::{InteractiveTranscript, OsRandom},
    *,
};
use pgl_fold::*;
use std::time::Instant;

fn argument(args: &[String], name: &str, default: usize) -> Result<usize> {
    match args.iter().position(|a| a == name) {
        None => Ok(default),
        Some(i) => args
            .get(i + 1)
            .and_then(|v| v.parse().ok())
            .ok_or_else(|| Error::InvalidParameter(format!("missing or invalid {name}"))),
    }
}

fn main() -> Result<()> {
    let args: Vec<_> = std::env::args().skip(1).collect();
    let index = argument(&args, "--profile", 0)?;
    let width = argument(&args, "--width", 16)?;
    let repetitions = argument(&args, "--repetitions", 3)?;
    let max_key_mib = argument(&args, "--max-key-mib", 512)?;
    let profile = *PAPER_PROFILES
        .get(index)
        .ok_or_else(|| Error::InvalidParameter("profile index must be 0..11".into()))?;
    if profile.relation_degree != 2 || repetitions == 0 || width < 2 {
        return Err(Error::InvalidParameter(
            "use R1CS profile 0..5, width>=2, repetitions>=1".into(),
        ));
    }
    // Check BEFORE allocating the key or witness; this is a raw-coefficient
    // limit, not a claim about the process's total resident memory.
    let key_bytes = (width as u128) * profile.commitment_rank as u128 * 64 * 16;
    if key_bytes > (max_key_mib as u128) * 1024 * 1024 {
        return Err(Error::Unsupported(format!(
            "raw key needs {key_bytes} bytes, above configured limit; no allocation attempted"
        )));
    }
    let setup_start = Instant::now();
    let f = support::random_fixture(profile, width, &mut OsRandom::open()?)?;
    let setup_s = setup_start.elapsed().as_secs_f64();
    // One untimed warm-up, fully checked. No warm-up result enters the CSV.
    let mut warm_transcript = InteractiveTranscript::new(&f.params, OsRandom::open()?)?;
    let (warm, expected, witness) = prove(
        &f.params,
        &f.key,
        &f.relation,
        &f.incoming,
        &f.witness,
        &f.fresh_commitments,
        &f.fresh_witnesses,
        &mut warm_transcript,
    )?;
    let got = verify(
        &f.params,
        &f.key,
        &f.relation,
        &f.incoming,
        &f.fresh_commitments,
        &warm,
        &mut warm_transcript.replay()?,
    )?;
    if got != expected {
        return Err(Error::InvalidProof("warm-up public state mismatch".into()));
    }
    support::check_output(&f, &got, &witness)?;
    drop((warm_transcript, warm, got, expected, witness));
    println!("profile,target_log2_mN,k,q_bits,kappa,N,m,n,trial,fixture_setup_s,sampler_setup_s,input_validation_s,folding_s,total_prover_s,verifier_s,output_check_s,proof_encoding_bytes,raw_key_bytes");
    for trial in 0..repetitions {
        let sampler_setup = Instant::now();
        let mut pt = InteractiveTranscript::new(&f.params, OsRandom::open()?)?;
        let sampler_setup_s = sampler_setup.elapsed().as_secs_f64();
        let (proof, expected, witness, timing) = prove_profiled(
            &f.params,
            &f.key,
            &f.relation,
            &f.incoming,
            &f.witness,
            &f.fresh_commitments,
            &f.fresh_witnesses,
            &mut pt,
        )?;
        let mut vt = pt.replay()?;
        let verify_start = Instant::now();
        let output = verify(
            &f.params,
            &f.key,
            &f.relation,
            &f.incoming,
            &f.fresh_commitments,
            &proof,
            &mut vt,
        )?;
        let verifier_s = verify_start.elapsed().as_secs_f64();
        if output != expected || pt.events() != vt.events() || !pt.complete() || vt.remaining() != 0
        {
            return Err(Error::InvalidProof(
                "prover/verifier state or transcript mismatch".into(),
            ));
        }
        let check_start = Instant::now();
        support::check_output(&f, &output, &witness)?;
        let output_check_s = check_start.elapsed().as_secs_f64();
        let proof_bytes =
            encode_rings(&proof.f_coefficients).len() + encode_polynomials(&proof.quotients).len();
        println!("{index},{},{},{},{},64,{width},{},{trial},{setup_s:.9},{sampler_setup_s:.9},{:.9},{:.9},{:.9},{verifier_s:.9},{output_check_s:.9},{proof_bytes},{key_bytes}",
            profile.log2_scalar_witness_length, profile.fold_arity, profile.modulus_bits, profile.commitment_rank,
            f.relation.row_count(), timing.input_validation.as_secs_f64(), timing.folding.as_secs_f64(), timing.total.as_secs_f64());
    }
    Ok(())
}
