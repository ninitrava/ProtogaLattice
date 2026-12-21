//! One Fold step and the standalone range proof of Definition 7.
//! Both invocations consume the same incoming accumulator and k fresh inputs.
//! Use --k 1, --k 2 or --k 3 to select the corresponding R1CS profile.
#[path = "../../pgl-fold/examples/support/mod.rs"]
mod fold;
use pgl_core::{
    paper_params::PAPER_PROFILES,
    sampling::{uniform_scalar, InteractiveTranscript, OsRandom},
    *,
};
use pgl_range::{
    fold_input_delta, initial_fold_input_side, validate_fold_input_opening, BatchInputs,
    BatchWitnesses, Layout, RangeTranscript,
};
use std::time::Instant;

fn run_fold(f: &fold::Fixture, rng: &mut OsRandom, trial: usize) -> Result<()> {
    let mut pt = InteractiveTranscript::new(&f.params, rng)?;
    let (proof, expected, w, t) = pgl_fold::prove_profiled(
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
    let start = Instant::now();
    let actual = pgl_fold::verify(
        &f.params,
        &f.key,
        &f.relation,
        &f.incoming,
        &f.fresh_commitments,
        &proof,
        &mut vt,
    )?;
    let verify = start.elapsed().as_nanos();
    if actual != expected || pt.events() != vt.events() || vt.remaining() != 0 {
        return Err(Error::InvalidProof("fold replay".into()));
    }
    fold::check_output(f, &actual, &w)?;
    let bytes =
        encode_rings(&proof.f_coefficients).len() + encode_polynomials(&proof.quotients).len();
    println!(
        "{},{},{},{trial},fold,{},{},{verify},{bytes},,,,",
        f.params.fold_arity,
        f.params.witness_width,
        f.params.witness_width * f.params.ring.n,
        t.folding.as_nanos(),
        t.input_validation.as_nanos()
    );
    Ok(())
}

fn run_range(
    f: &fold::Fixture,
    key: &CommitmentKey,
    rng: &mut OsRandom,
    trial: usize,
) -> Result<()> {
    let p = &f.params;
    let layout = Layout::for_fold_inputs(p)?;
    let side = initial_fold_input_side(p)?;
    let inputs = BatchInputs {
        incoming: &f.incoming,
        folded: None,
        fresh: &f.fresh_commitments,
    };
    let witnesses = BatchWitnesses {
        incoming: &f.witness,
        folded: None,
        fresh: &f.fresh_witnesses,
        side: &vec![vec![0; p.ring.n]; layout.extended_width],
    };
    let mut pt = RangeTranscript::for_fold_inputs(p, rng)?;
    let (proof, expected, next, t) =
        pgl_range::prove_profiled(p, key, inputs, &side, witnesses, &mut pt)?;
    let mut vt = pt.replay()?;
    let start = Instant::now();
    let actual = pgl_range::verify(p, key, inputs, &side, &proof, &mut vt)?;
    let verify = start.elapsed().as_nanos();
    let short = pt
        .challenges()
        .iter()
        .filter(|c| matches!(c, Challenge::Small(_)))
        .count();
    if actual != expected
        || pt.events() != vt.events()
        || vt.remaining() != 0
        || short != p.fold_arity + 2
        || proof.first.inputs_at_old.len() != p.fold_arity + 1
        || proof.terminal.inputs_at_new.len() != p.fold_arity + 1
        || proof.first.folded_at_old.is_some()
        || proof.terminal.folded_at_new.is_some()
        || proof.rounds.len() != layout.mu
        || !layout.gadget_folded.is_empty()
    {
        return Err(Error::InvalidProof(
            "standalone range replay or scope".into(),
        ));
    }
    // Count actual message payloads, excluding label, tag and two u64 lengths.
    let bytes: usize = pt
        .events()
        .iter()
        .filter(|e| {
            matches!(
                e.label,
                "rp/first" | "rp/sumcheck" | "rp/terminal" | "rp/line"
            )
        })
        .map(|e| e.data.len() - 17 - e.label.len())
        .sum();
    drop((pt, vt));
    validate_fold_input_opening(p, key, &actual, &next, fold_input_delta(p)?)?;
    let online = t.first_message + t.sumcheck + t.side_update;
    assert_eq!(t.total, online + t.input_validation);
    println!(
        "{},{},{},{trial},rp_inputs,{},{},{verify},{bytes},{},{},{},{}",
        p.fold_arity,
        p.witness_width,
        p.witness_width * p.ring.n,
        online.as_nanos(),
        t.input_validation.as_nanos(),
        t.first_message.as_nanos(),
        t.sumcheck.as_nanos(),
        t.side_update.as_nanos(),
        proof.rounds.len()
    );
    Ok(())
}

fn main() -> Result<()> {
    let args: Vec<_> = std::env::args().skip(1).collect();
    let k = match args.as_slice() {
        [] => 1,
        [flag, value] if flag == "--k" => value.parse::<usize>().unwrap_or(0),
        _ => 0,
    };
    if !(1..=3).contains(&k) {
        return Err(Error::InvalidParameter(
            "usage: fold_input_overhead [--k 1|2|3]".into(),
        ));
    }
    let mut rng = OsRandom::open()?;
    let profile = PAPER_PROFILES[k - 1];
    let width = 1024;
    let f = fold::random_fixture(profile, width, &mut rng)?;
    let p = &f.params;
    let layout = Layout::for_fold_inputs(p)?;
    assert_eq!(
        (
            p.fold_arity,
            p.ring.n,
            p.commitment_rank,
            layout.blocks,
            layout.mu
        ),
        (k, 64, profile.commitment_rank, 16, 20)
    );
    let mut key = f.key.clone();
    for row in &mut key.rows {
        row.reserve_exact(layout.extended_width - width);
        for _ in width..layout.extended_width {
            row.push(Ring(
                (0..p.ring.n)
                    .map(|_| uniform_scalar(&mut rng, p.ring.q))
                    .collect::<Result<_>>()?,
            ));
        }
    }
    key.ensure_prefix(&f.key)?;
    println!("k,m,mN,trial,stage,online_ns,validation_ns,verify_ns,message_bytes,first_ns,sumcheck_ns,update_ns,rounds");
    // Trial 0 is a full warm-up. The folded output stays local to run_fold.
    for trial in 0..=3 {
        run_fold(&f, &mut rng, trial)?;
        run_range(&f, &key, &mut rng, trial)?;
    }
    Ok(())
}
