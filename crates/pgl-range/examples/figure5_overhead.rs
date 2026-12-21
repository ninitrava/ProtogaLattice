//! Paired timings for Fold, PGL-RP with one fresh witness, and PGL-RP
//! on the same two accumulators with the fresh input omitted.
#[path = "../../pgl-fold/examples/support/mod.rs"]
mod fold;
use pgl_core::{
    paper_params::PAPER_PROFILES,
    sampling::{uniform_scalar, InteractiveTranscript, OsRandom},
    *,
};
use pgl_range::{
    initial_side, validate_side_opening, Layout, RangeInputs, RangeTranscript, RangeWitnesses,
};
use std::time::Instant;

struct Cost {
    prove: u128,
    validation: u128,
    verify: u128,
    bytes: usize,
    first: u128,
    sumcheck: u128,
    update: u128,
}

// Count the actual prover payloads. TranscriptEvent adds one tag, two
// eight-byte lengths and the label, which are outside the message encoding.
fn payload_bytes(events: &[TranscriptEvent]) -> usize {
    events
        .iter()
        .filter(|e| {
            matches!(
                e.label,
                "fold/F" | "fold/K" | "rp/first" | "rp/sumcheck" | "rp/terminal" | "rp/line"
            )
        })
        .map(|e| e.data.len() - 17 - e.label.len())
        .sum()
}

fn run_fold(f: &fold::Fixture, rng: &mut OsRandom) -> Result<(MainAccumulator, Witness, Cost)> {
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
    let cost = Cost {
        prove: t.total.as_nanos(),
        validation: t.input_validation.as_nanos(),
        verify,
        bytes: payload_bytes(pt.events()),
        first: 0,
        sumcheck: 0,
        update: 0,
    };
    Ok((actual, w, cost))
}

fn run_range(
    f: &fold::Fixture,
    key: &CommitmentKey,
    folded: &MainAccumulator,
    opening: &Witness,
    k: usize,
    rng: &mut OsRandom,
) -> Result<Cost> {
    let mut params = f.params.clone();
    // Hold gamma, gamma', m, rank and the actual folded state fixed.
    params.fold_arity = k;
    let layout = Layout::new(&params)?;
    let side = initial_side(&params)?;
    let inputs = RangeInputs {
        incoming: f.incoming.clone(),
        folded: folded.clone(),
        fresh: f.fresh_commitments[..k].to_vec(),
    };
    let w = RangeWitnesses {
        incoming: f.witness.clone(),
        folded: opening.clone(),
        fresh: f.fresh_witnesses[..k].to_vec(),
        side: vec![vec![0; params.ring.n]; layout.extended_width],
    };
    let mut pt = RangeTranscript::new(&params, rng)?;
    let (proof, expected, next, t) =
        pgl_range::prove_profiled(&params, key, &inputs, &side, &w, &mut pt)?;
    let mut vt = pt.replay()?;
    let start = Instant::now();
    let actual = pgl_range::verify(&params, key, &inputs, &side, &proof, &mut vt)?;
    let verify = start.elapsed().as_nanos();
    if actual != expected || pt.events() != vt.events() || vt.remaining() != 0 {
        return Err(Error::InvalidProof("range replay".into()));
    }
    validate_side_opening(&params, key, &actual, &next, params.delta()?)?;
    Ok(Cost {
        prove: t.total.as_nanos(),
        validation: t.input_validation.as_nanos(),
        verify,
        bytes: payload_bytes(pt.events()),
        first: t.first_message.as_nanos(),
        sumcheck: t.sumcheck.as_nanos(),
        update: t.side_update.as_nanos(),
    })
}

fn main() -> Result<()> {
    let args: Vec<usize> = std::env::args()
        .skip(1)
        .map(|s| s.parse().map_err(|_| Error::InvalidParameter(s)))
        .collect::<Result<_>>()?;
    if args.len() < 2 || args[0] == 0 {
        return Err(Error::InvalidParameter(
            "usage: figure5_overhead REPS WIDTH...".into(),
        ));
    }
    let mut rng = OsRandom::open()?;
    let profile = PAPER_PROFILES[0];
    println!("m,mN,trial,first_k,stage,prove_ns,validation_ns,verify_ns,message_bytes,first_ns,sumcheck_ns,update_ns");
    for &m in &args[1..] {
        let mut p = profile.protocol_params()?;
        p.witness_width = m;
        let l = Layout::new(&p)?;
        if m < 2
            || (l.extended_width as u128) * p.commitment_rank as u128 * p.ring.n as u128 * 16
                > 512 << 20
        {
            return Err(Error::InvalidParameter(
                "need m >= 2 and a raw key of at most 512 MiB".into(),
            ));
        }
        let f = fold::random_fixture(profile, m, &mut rng)?;
        let mut key = f.key.clone();
        for row in &mut key.rows {
            for _ in m..l.extended_width {
                row.push(Ring(
                    (0..p.ring.n)
                        .map(|_| uniform_scalar(&mut rng, p.ring.q))
                        .collect::<Result<_>>()?,
                ));
            }
        }
        key.ensure_prefix(&f.key)?;
        // Trial 0 is a full warm-up, retained in CSV and excluded in plots.
        for trial in 0..=args[0] {
            let (folded, opening, cost) = run_fold(&f, &mut rng)?;
            let first = trial % 2;
            let report = |stage: &str, c: &Cost| {
                println!(
                    "{m},{},{trial},{first},{stage},{},{},{},{},{},{},{}",
                    m * p.ring.n,
                    c.prove,
                    c.validation,
                    c.verify,
                    c.bytes,
                    c.first,
                    c.sumcheck,
                    c.update
                );
            };
            report("fold", &cost);
            for k in [first, 1 - first] {
                let c = run_range(&f, &key, &folded, &opening, k, &mut rng)?;
                report(if k == 1 { "rp1" } else { "rp0" }, &c);
            }
        }
    }
    Ok(())
}
