//! Run Figure 2 and a single Figure 5 invocation on a scaled R1CS instance.
//! This example does not run the Figure 3 bootstrap.
mod support;
use pgl_core::{paper_params::PAPER_PROFILES, sampling::OsRandom, *};
use pgl_range::*;

fn main() -> Result<()> {
    let mut args = std::env::args().skip(1);
    let mut index = 2;
    let mut width = 4;
    while let Some(flag) = args.next() {
        let v = args
            .next()
            .and_then(|s| s.parse::<usize>().ok())
            .ok_or_else(|| Error::InvalidParameter(format!("expected an integer after {flag}")))?;
        match flag.as_str() {
            "--profile" => index = v,
            "--width" => width = v,
            _ => return Err(Error::InvalidParameter(format!("unknown flag {flag}"))),
        }
    }
    if index >= 6 || width < 2 || !width.is_power_of_two() {
        return Err(Error::InvalidParameter(
            "use R1CS profile 0..5 and power-of-two width >= 2".into(),
        ));
    }
    let profile = PAPER_PROFILES[index];
    let mut params = profile.protocol_params()?;
    params.witness_width = width;
    let layout = Layout::new(&params)?;
    let raw_key_bytes =
        layout.extended_width as u128 * params.commitment_rank as u128 * params.ring.n as u128 * 16;
    if raw_key_bytes > 512 * 1024 * 1024 {
        return Err(Error::Unsupported(format!(
            "raw extension key needs {raw_key_bytes} bytes, above the example's 512 MiB limit"
        )));
    }
    let mut rng = OsRandom::open()?;
    let f = support::folded_fixture(profile, width, &mut rng)?;
    let side = initial_side(&f.params)?;
    let mut prover = RangeTranscript::new(&f.params, &mut rng)?;
    let (proof, expected, opening) = prove(
        &f.params,
        &f.extended_key,
        &f.inputs,
        &side,
        &f.witnesses,
        &mut prover,
    )?;
    let mut verifier = prover.replay()?;
    let actual = verify(
        &f.params,
        &f.extended_key,
        &f.inputs,
        &side,
        &proof,
        &mut verifier,
    )?;
    if actual != expected || verifier.events() != prover.events() || verifier.remaining() != 0 {
        return Err(Error::InvalidProof("Figure 5 replay mismatch".into()));
    }
    validate_side_opening(
        &f.params,
        &f.extended_key,
        &actual,
        &opening,
        f.params.delta()?,
    )?;
    println!("Figure 2 and Figure 5 replay and witness checks passed");
    println!("profile={index} target_m={} m={width} N={} k={} q_bits={} rank={} extended_m={} rounds={} side_norm={} delta={}",
        profile.witness_width(), params.ring.n, params.fold_arity, profile.modulus_bits, params.commitment_rank,
        layout.extended_width, proof.rounds.len(), witness_norm(&opening)?, params.delta()?);
    Ok(())
}
