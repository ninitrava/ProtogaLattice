use super::*;
use crate::layout::pack_digits;

fn fixture() -> (
    ProtocolParams,
    CommitmentKey,
    RangeInputs,
    RangeAccumulator,
    RangeWitnesses,
) {
    let params = ProtocolParams {
        ring: RingContext::new(97, 4).unwrap(),
        witness_width: 2,
        commitment_rank: 1,
        fold_arity: 1,
        boot_arity: 2,
        relation_degree: 2,
        fresh_bound: 1,
        main_bound: 6,
        folded_bound: 8,
        base: 3,
        challenge_l1_bound: 1,
        challenge_coefficient_bound: 1,
        max_cycles: 4,
    };
    let layout = Layout::new(&params).unwrap();
    let ctx = &params.ring;
    let key = CommitmentKey {
        rows: vec![(0..layout.extended_width)
            .map(|j| {
                Ring(
                    (0..ctx.n)
                        .map(|r| (j as u128 * 13 + r as u128 * 7 + 1) % ctx.q)
                        .collect(),
                )
            })
            .collect()],
    };
    let incoming = vec![vec![-6, 0, 1, 6], vec![2, -3, 4, 0]];
    let folded = vec![vec![-8, 7, -4, 3], vec![8, -1, 0, 5]];
    let fresh = vec![vec![vec![-1, 0, 1, 1], vec![1, -1, 0, 1]]];
    let commit = |w: &Witness| {
        key.commit(ctx, &pad_witness(ctx, w, layout.extended_width).unwrap())
            .unwrap()
    };
    let inputs = RangeInputs {
        incoming: MainAccumulator {
            commitment: commit(&incoming),
            beta: vec![],
            error: ctx.zero(),
        },
        folded: MainAccumulator {
            commitment: commit(&folded),
            beta: vec![],
            error: ctx.zero(),
        },
        fresh: fresh.iter().map(commit).collect(),
    };
    let side_w = vec![vec![0; ctx.n]; layout.extended_width];
    let side = RangeAccumulator {
        commitment: key.commit(ctx, &side_w).unwrap(),
        point: vec![2; layout.ell_hat],
        value: ctx.zero(),
    };
    (
        params,
        key,
        inputs,
        side,
        RangeWitnesses {
            incoming,
            folded,
            fresh,
            side: side_w,
        },
    )
}
fn tape(params: &ProtocolParams) -> Vec<Challenge> {
    let layout = Layout::new(params).unwrap();
    let mut tape = Vec::new();
    tape.extend((0..layout.mu).map(|i| Challenge::Scalar(2 + i as u128)));
    tape.push(Challenge::Scalar(9));
    tape.extend((0..layout.mu).map(|i| Challenge::Scalar(11 + i as u128)));
    for i in 0..params.fold_arity + 3 {
        let mut c = vec![0; params.ring.n];
        c[i % params.ring.n] = if i % 2 == 0 { 1 } else { -1 };
        tape.push(Challenge::Small(c));
    }
    tape.push(Challenge::Scalar(23));
    tape
}

#[test]
fn honest_round_trip_and_actual_integer_growth() {
    let (params, key, inputs, side, witnesses) = fixture();
    let mut pt = ScriptedTranscript::new(tape(&params));
    let (proof, expected, w) = prove(&params, &key, &inputs, &side, &witnesses, &mut pt).unwrap();
    let mut vt = ScriptedTranscript::new(tape(&params));
    let actual = verify(&params, &key, &inputs, &side, &proof, &mut vt).unwrap();
    assert_eq!(actual, expected);
    assert_eq!(pt.events(), vt.events());
    assert_eq!(pt.remaining(), 0);
    assert_eq!(vt.remaining(), 0);
    assert_eq!(key.commit(&params.ring, &w).unwrap(), actual.commitment);
    assert_eq!(
        mle_ring(
            &params.ring,
            &embed_witness(&params.ring, &w).unwrap(),
            &actual.point
        )
        .unwrap(),
        actual.value
    );
    assert!(witness_norm(&w).unwrap() <= params.delta().unwrap());
    // A nonzero side witness is carried with coefficient exactly one.
    let mut next_witnesses = witnesses.clone();
    next_witnesses.side = w;
    let mut pt = ScriptedTranscript::new(tape(&params));
    let (proof, next, w2) =
        prove(&params, &key, &inputs, &actual, &next_witnesses, &mut pt).unwrap();
    let mut vt = ScriptedTranscript::new(tape(&params));
    assert_eq!(
        verify(&params, &key, &inputs, &actual, &proof, &mut vt).unwrap(),
        next
    );
    assert_eq!(pt.events(), vt.events());
    validate_side_opening(&params, &key, &next, &w2, 2 * params.delta().unwrap()).unwrap();
    // Both invocations used the same batch and chi tape.
    for (x, y) in next_witnesses
        .side
        .iter()
        .flatten()
        .zip(w2.iter().flatten())
    {
        assert_eq!(2 * x, *y);
    }
}

#[test]
fn malformed_and_altered_messages_fail_immediate_checks() {
    let (params, key, inputs, side, witnesses) = fixture();
    let (proof, _, _) = prove(
        &params,
        &key,
        &inputs,
        &side,
        &witnesses,
        &mut ScriptedTranscript::new(tape(&params)),
    )
    .unwrap();
    let check = |p: &RangeProof| {
        verify(
            &params,
            &key,
            &inputs,
            &side,
            p,
            &mut ScriptedTranscript::new(tape(&params)),
        )
    };
    let mut bad = proof.clone();
    bad.rounds[0].coefficients[0] = params.ring.fadd(bad.rounds[0].coefficients[0], 1);
    assert!(check(&bad).is_err());
    let mut bad = proof.clone();
    bad.rounds[0].coefficients.push(0);
    assert!(check(&bad).is_err());
    let mut bad = proof.clone();
    bad.rounds.pop();
    assert!(check(&bad).is_err());
    let mut bad = proof.clone();
    bad.terminal.digit_at_new.0[0] = params.ring.fadd(bad.terminal.digit_at_new.0[0], 1);
    assert!(check(&bad).is_err());
    let mut bad = proof.clone();
    bad.terminal.inputs_at_new.pop();
    assert!(check(&bad).is_err());
    let mut bad = proof.clone();
    bad.line.coefficients[0].0[0] = params.ring.fadd(bad.line.coefficients[0].0[0], 1);
    assert!(check(&bad).is_err());
    let mut bad = proof.clone();
    bad.line.coefficients.push(params.ring.zero());
    assert!(check(&bad).is_err());
    let mut bad = proof.clone();
    bad.first.digit_at_old.0[0] = params.ring.q;
    assert!(check(&bad).is_err());
}

#[test]
fn rejects_false_honest_inputs_and_bad_challenges() {
    let (params, key, inputs, side, witnesses) = fixture();
    let mut w = witnesses.clone();
    w.fresh[0][0][0] = 2;
    assert!(prove(
        &params,
        &key,
        &inputs,
        &side,
        &w,
        &mut ScriptedTranscript::new(tape(&params))
    )
    .is_err());
    let mut w = witnesses.clone();
    w.folded[0][0] = -9;
    assert!(prove(
        &params,
        &key,
        &inputs,
        &side,
        &w,
        &mut ScriptedTranscript::new(tape(&params))
    )
    .is_err());
    let mut changed = inputs.clone();
    changed.incoming.commitment.0[0].0[0] = 0;
    assert!(prove(
        &params,
        &key,
        &changed,
        &side,
        &witnesses,
        &mut ScriptedTranscript::new(tape(&params))
    )
    .is_err());
    let mut challenge_tape = tape(&params);
    challenge_tape[0] = Challenge::Scalar(params.ring.q);
    assert!(prove(
        &params,
        &key,
        &inputs,
        &side,
        &witnesses,
        &mut ScriptedTranscript::new(challenge_tape)
    )
    .is_err());
    let layout = Layout::new(&params).unwrap();
    let mut challenge_tape = tape(&params);
    challenge_tape[layout.mu * 2 + 1] = Challenge::Small(vec![2, 0, 0, 0]);
    assert!(prove(
        &params,
        &key,
        &inputs,
        &side,
        &witnesses,
        &mut ScriptedTranscript::new(challenge_tape)
    )
    .is_err());
}

#[test]
fn coefficient_ring_mle_identity_and_gadget_padding() {
    let (params, _, _, _, witnesses) = fixture();
    let ctx = &params.ring;
    let layout = Layout::new(&params).unwrap();
    assert_eq!(
        (
            layout.blocks,
            layout.extended_width,
            layout.ell_hat,
            layout.mu
        ),
        (8, 16, 4, 6)
    );
    let digits = pack_digits(ctx, &layout, &witnesses.incoming, Some(&witnesses.folded)).unwrap();
    assert!(digits[12..].iter().flatten().all(|v| *v == 0));
    let table: Vec<_> = embed_witness(ctx, &digits)
        .unwrap()
        .into_iter()
        .flat_map(|r| r.0)
        .collect();
    let ring = embed_witness(ctx, &digits).unwrap();
    let r1 = vec![3, 4, 5, 6];
    let r2 = vec![7, 8];
    let mut point = r1.clone();
    point.extend(&r2);
    assert_eq!(
        mle_scalar(ctx, &table, &point).unwrap(),
        mle_scalar(ctx, &mle_ring(ctx, &ring, &r1).unwrap().0, &r2).unwrap()
    );
}

#[test]
fn every_round_matches_the_literal_boolean_sum() -> Result<()> {
    let (mut p, key, mut inputs, side, mut w) = fixture();
    let ctx = &p.ring;
    // Two distinct fresh witnesses exercise rho^1, rho^2 and the two
    // reconstruction powers rho^3, rho^4.
    p.fold_arity = 2;
    let second = vec![vec![0, 1, -1, 0], vec![-1, -1, 0, 0]];
    inputs.fresh.push(key.commit_padded(ctx, &second)?);
    w.fresh.push(second);
    let l = Layout::new(&p)?;
    let (proof, _, next) = prove(
        &p,
        &key,
        &inputs,
        &side,
        &w,
        &mut ScriptedTranscript::new(tape(&p)),
    )?;
    let digits = pack_digits(ctx, &l, &w.incoming, Some(&w.folded))?;
    let pad = |w: &Witness| pad_witness(ctx, w, l.extended_width);
    let vectors = [
        digits,
        pad(&w.folded)?,
        pad(&w.incoming)?,
        pad(&w.fresh[0])?,
        pad(&w.fresh[1])?,
    ];
    let tables: Vec<Vec<u128>> = vectors
        .iter()
        .map(|w| {
            w.iter()
                .flatten()
                .map(|&x| x.rem_euclid(97) as u128)
                .collect()
        })
        .collect();
    let tau: Vec<_> = (0..l.mu).map(|i| 2 + i as u128).collect();
    let rho = 9u128;
    let g0 = [1, 3, 2, 0, 0, 0, 0, 0];
    let g_mid = [0, 0, 0, 1, 3, 4, 0, 0];
    // Evaluate the expression from Figure 5 directly, without combining
    // tables or using the prover's symbolic expansion or terminal check.
    let polynomial = |x: &[u128]| -> Result<u128> {
        let y = tables
            .iter()
            .map(|t| mle_scalar(ctx, t, x))
            .collect::<Result<Vec<_>>>()?;
        let t = |a: u128| a * (a * a + 96) % 97;
        let a = mle_scalar(ctx, &g0, &x[..3])?;
        let b = mle_scalar(ctx, &g_mid, &x[..3])?;
        let ternary = t(y[0]) + rho * t(y[3]) + rho.pow(2) * t(y[4]);
        let consistency = rho.pow(3) * (a * y[0] + 97 - y[2]) + rho.pow(4) * (b * y[0] + 97 - y[1]);
        Ok(
            (equality(ctx, &tau, x)? * ternary + equality(ctx, &tau[3..], &x[3..])? * consistency)
                % 97,
        )
    };
    for (i, round) in proof.rounds.iter().enumerate() {
        let remaining = l.mu - i - 1;
        for r in [0u128, 1, 2, 3, 4] {
            let mut sum = 0;
            for tail in 0..1usize << remaining {
                let mut x: Vec<_> = (0..i).map(|j| 11 + j as u128).collect();
                x.push(r);
                x.extend((0..remaining).rev().map(|bit| ((tail >> bit) & 1) as u128));
                sum = (sum + polynomial(&x)?) % 97;
            }
            let actual = round
                .coefficients
                .iter()
                .rev()
                .fold(0, |acc, &c| (acc * r + c) % 97);
            assert_eq!(sum, actual, "round {i}, evaluation at {r}");
        }
    }
    let chi: Vec<_> = tape(&p)
        .into_iter()
        .filter_map(|c| match c {
            Challenge::Small(v) => Some(v),
            _ => None,
        })
        .collect();
    assert_eq!(next, combine_witnesses(ctx, &chi, &vectors)?);
    Ok(())
}

#[test]
fn empty_fresh_batch_and_zero_field_challenges() -> Result<()> {
    let (mut p, key, mut inputs, side, mut w) = fixture();
    p.fold_arity = 0;
    w.fresh.clear();
    inputs.fresh.clear();
    let layout = Layout::new(&p)?;
    for alpha in [0, 1, 23] {
        let mut challenges = tape(&p);
        challenges[layout.mu] = Challenge::Scalar(0);
        challenges[layout.mu + 1] = Challenge::Scalar(1);
        *challenges.last_mut().unwrap() = Challenge::Scalar(alpha);
        let mut pt = ScriptedTranscript::new(challenges.clone());
        let (proof, expected, next) = prove(&p, &key, &inputs, &side, &w, &mut pt)?;
        let mut vt = ScriptedTranscript::new(challenges);
        let actual = verify(&p, &key, &inputs, &side, &proof, &mut vt)?;
        assert_eq!(expected, actual);
        assert_eq!(vt.remaining(), 0);
        if alpha == 0 {
            assert_eq!(side.point, actual.point);
        }
        if alpha == 1 {
            assert_eq!(actual.point[0], 1);
        }
        validate_side_opening(&p, &key, &actual, &next, p.delta()?)?;
    }
    Ok(())
}

#[test]
fn verifier_checks_terminal_and_each_line_endpoint_before_challenging() -> Result<()> {
    let (p, key, inputs, side, w) = fixture();
    let ctx = &p.ring;
    let (proof, _, _) = prove(
        &p,
        &key,
        &inputs,
        &side,
        &w,
        &mut ScriptedTranscript::new(tape(&p)),
    )?;
    let reject = |bad: &RangeProof, message: &str, remaining| {
        let mut vt = ScriptedTranscript::new(tape(&p));
        assert_eq!(
            verify(&p, &key, &inputs, &side, bad, &mut vt),
            Err(err(message))
        );
        assert_eq!(vt.remaining(), remaining);
    };
    for i in 0..4 {
        let mut bad = proof.clone();
        let v = match i {
            0 => &mut bad.terminal.digit_at_new,
            1 => bad.terminal.folded_at_new.as_mut().unwrap(),
            j => &mut bad.terminal.inputs_at_new[j - 2],
        };
        v.0[0] = ctx.fadd(v.0[0], 1);
        reject(&bad, "sumcheck terminal scalar equation", p.fold_arity + 4);
    }
    let mut bad = proof.clone();
    bad.first.inputs_at_old[0] = ctx.add(&bad.first.inputs_at_old[0], &ctx.one())?;
    reject(&bad, "line polynomial endpoints", 1);
    let mut bad = proof.clone();
    bad.terminal.side_at_new = ctx.add(&bad.terminal.side_at_new, &ctx.one())?;
    reject(&bad, "line polynomial endpoints", 1);
    Ok(())
}

#[test]
fn pending_claim_still_requires_an_opening() -> Result<()> {
    let (p, key, inputs, side, w) = fixture();
    let ctx = &p.ring;
    let (mut proof, expected, opening) = prove(
        &p,
        &key,
        &inputs,
        &side,
        &w,
        &mut ScriptedTranscript::new(tape(&p)),
    )?;
    // Adding X(1-X) leaves both endpoint checks unchanged. Replay is
    // deterministic and still yields a different pending claim at alpha.
    let line = &mut proof.line.coefficients;
    line[1] = ctx.add(&line[1], &ctx.one())?;
    line[2] = ctx.sub(&line[2], &ctx.one())?;
    let changed = verify(
        &p,
        &key,
        &inputs,
        &side,
        &proof,
        &mut ScriptedTranscript::new(tape(&p)),
    )?;
    assert_eq!(changed.commitment, expected.commitment);
    assert_ne!(changed.value, expected.value);
    assert!(validate_side_opening(&p, &key, &changed, &opening, p.delta()?).is_err());
    Ok(())
}

#[test]
fn reject_invalid_shapes_openings_and_challenge_domains() -> Result<()> {
    let (mut p, key, inputs, side, w) = fixture();
    p.challenge_l1_bound = 2;
    let ctx = &p.ring;
    let l = Layout::new(&p)?;
    let (proof, _, _) = prove(
        &p,
        &key,
        &inputs,
        &side,
        &w,
        &mut ScriptedTranscript::new(tape(&p)),
    )?;
    let check = |s: &RangeAccumulator, key: &CommitmentKey, proof: &RangeProof, tape| {
        verify(
            &p,
            key,
            &inputs,
            s,
            proof,
            &mut ScriptedTranscript::new(tape),
        )
    };
    for i in [0, l.mu, l.mu + 1, 2 * l.mu, tape(&p).len() - 1] {
        let mut t = tape(&p);
        t[i] = Challenge::Scalar(ctx.q);
        assert!(check(&side, &key, &proof, t).is_err());
    }
    for c in [vec![2, 0, 0, 0], vec![1, 1, 1, 0], vec![1]] {
        let mut t = tape(&p);
        t[2 * l.mu + 1] = Challenge::Small(c);
        assert!(check(&side, &key, &proof, t).is_err());
    }
    let mut bad = proof.clone();
    bad.rounds[0].coefficients[1] = ctx.q;
    assert!(check(&side, &key, &bad, tape(&p)).is_err());
    let mut bad = proof.clone();
    bad.line.coefficients[1].0[0] = ctx.q;
    assert!(check(&side, &key, &bad, tape(&p)).is_err());
    let mut short = key.clone();
    short.rows[0].pop();
    assert!(check(&side, &short, &proof, tape(&p)).is_err());
    let mut bad = side.clone();
    bad.point[0] = ctx.q;
    assert!(check(&bad, &key, &proof, tape(&p)).is_err());
    bad.point.pop();
    assert!(check(&bad, &key, &proof, tape(&p)).is_err());
    let mut bad = side.clone();
    bad.value = ctx.one();
    let mut pt = ScriptedTranscript::new(tape(&p));
    assert!(prove(&p, &key, &inputs, &bad, &w, &mut pt).is_err());
    assert!(pt.events().is_empty());
    let mut large = w.clone();
    large.incoming[0][0] += ctx.q as i128;
    assert!(matches!(
        prove(&p, &key, &inputs, &side, &large, &mut pt),
        Err(Error::BoundExceeded(_))
    ));
    large = w.clone();
    large.side[0][0] = p.delta()? * i128::from(p.max_cycles) + 1;
    assert!(matches!(
        prove(&p, &key, &inputs, &side, &large, &mut pt),
        Err(Error::BoundExceeded(_))
    ));
    assert!(pt.events().is_empty());
    Ok(())
}

#[test]
fn singleton_cube_and_live_transcript_order() -> Result<()> {
    struct Zeros;
    impl sampling::RandomSource for Zeros {
        fn fill_bytes(&mut self, data: &mut [u8]) -> Result<()> {
            data.fill(0);
            Ok(())
        }
    }

    let (mut p, _, _, _, _) = fixture();
    p.ring = RingContext::new(5, 1)?;
    p.witness_width = 1;
    p.main_bound = 0;
    p.folded_bound = 1;
    p.fold_arity = 0;
    let layout = Layout::new(&p)?;
    assert_eq!((layout.h, layout.ell_hat, layout.mu), (0, 0, 0));
    let key = CommitmentKey {
        rows: vec![vec![p.ring.one()]],
    };
    let side = initial_side(&p)?;
    let w = RangeWitnesses {
        incoming: vec![vec![0]],
        folded: vec![vec![-1]],
        fresh: vec![],
        side: vec![vec![0]],
    };
    let main = |v| MainAccumulator {
        commitment: Commitment(vec![p.ring.constant(v)]),
        beta: vec![],
        error: p.ring.zero(),
    };
    let inputs = RangeInputs {
        incoming: main(0),
        folded: main(-1),
        fresh: vec![],
    };
    let mut pt = RangeTranscript::new(&p, Zeros)?;
    assert!(pt.absorb("rp/line", &[]).is_err());
    assert!(pt.challenge_ring("fold/alpha").is_err());
    let mut mismatch = p.clone();
    mismatch.challenge_l1_bound = 2;
    assert!(absorb_context(&mismatch, &key, &(&inputs).into(), &side, &layout, &mut pt).is_err());
    let (proof, expected, next) = prove(&p, &key, &inputs, &side, &w, &mut pt)?;
    assert!(proof.rounds.is_empty());
    assert_eq!(proof.line.coefficients.len(), 1);
    let mut vt = pt.replay()?;
    assert_eq!(verify(&p, &key, &inputs, &side, &proof, &mut vt)?, expected);
    assert_eq!(vt.events(), pt.events());
    validate_side_opening(&p, &key, &expected, &next, p.delta()?)?;
    Ok(())
}

#[test]
fn reject_invalid_parameters_before_allocating_tables() {
    let (p, _, _, _, _) = fixture();
    for change in [
        |p: &mut ProtocolParams| p.ring.q = 3,
        |p: &mut ProtocolParams| p.witness_width = 3,
        |p: &mut ProtocolParams| p.fresh_bound = 2,
        |p: &mut ProtocolParams| p.main_bound = p.folded_bound,
        |p: &mut ProtocolParams| p.folded_bound = 49,
        |p: &mut ProtocolParams| p.commitment_rank = 0,
        |p: &mut ProtocolParams| p.challenge_coefficient_bound = 0,
        |p: &mut ProtocolParams| p.fold_arity = usize::MAX,
        |p: &mut ProtocolParams| p.witness_width = 1 << (usize::BITS - 1),
        |p: &mut ProtocolParams| p.challenge_l1_bound = i128::MAX,
    ] {
        let mut bad = p.clone();
        change(&mut bad);
        assert!(Layout::new(&bad).is_err());
    }
}

#[test]
fn fold_inputs_omit_every_output_term() -> Result<()> {
    let (p, mut key, instances, _, w) = fixture();
    let ctx = &p.ring;
    let layout = Layout::for_fold_inputs(&p)?;
    assert_eq!((layout.blocks, layout.ell_hat, layout.mu), (4, 3, 5));
    assert!(layout.gadget_folded.is_empty());
    assert_eq!(fold_input_delta(&p)?, 8);
    key.rows[0].truncate(layout.extended_width);
    let inputs = BatchInputs {
        incoming: &instances.incoming,
        fresh: &instances.fresh,
        folded: None,
    };
    let side = initial_fold_input_side(&p)?;
    let witnesses = BatchWitnesses {
        incoming: &w.incoming,
        fresh: &w.fresh,
        folded: None,
        side: &vec![vec![0; ctx.n]; layout.extended_width],
    };
    let tau = vec![2, 3, 4, 5, 6];
    let point = [11, 12, 13, 14, 15];
    let rho = 9u128;
    let chi = [vec![1, 0, 0, 0], vec![0, -1, 0, 0], vec![0, 0, 1, 0]];
    let tape = || {
        ScriptedTranscript::new(
            tau.iter()
                .copied()
                .chain([rho])
                .chain(point)
                .map(Challenge::Scalar)
                .chain(chi.iter().cloned().map(Challenge::Small))
                .chain([Challenge::Scalar(23)])
                .collect(),
        )
    };
    let mut pt = tape();
    let (proof, expected, next) = prove(&p, &key, inputs, &side, witnesses, &mut pt)?;
    assert_eq!(pt.remaining(), 0);
    assert!(proof.first.folded_at_old.is_none() && proof.terminal.folded_at_new.is_none());
    assert_eq!(proof.first.inputs_at_old.len(), 2);
    assert_eq!(proof.terminal.inputs_at_new.len(), 2);
    let mut vt = tape();
    assert_eq!(verify(&p, &key, inputs, &side, &proof, &mut vt)?, expected);
    assert_eq!(pt.events(), vt.events());
    validate_fold_input_opening(&p, &key, &expected, &next, fold_input_delta(&p)?)?;

    // Check exactly chi_d d + chi_0 w_0 + chi_1 w_1, including padding.
    let digits = pack_digits(ctx, &layout, witnesses.incoming, None)?;
    let vectors = [
        digits,
        pad_witness(ctx, &w.incoming, 8)?,
        pad_witness(ctx, &w.fresh[0], 8)?,
    ];
    assert_eq!(combine_witnesses(ctx, &chi, &vectors)?, next);
    let tables: Vec<Vec<_>> = vectors
        .iter()
        .map(|v| {
            v.iter()
                .flatten()
                .map(|&x| x.rem_euclid(97) as u128)
                .collect()
        })
        .collect();
    // Independent evaluation of the standalone sumcheck on a small cube.
    // The only reconstruction term is rho^2 (g_0 z_d - z_0).
    for (j, round) in proof.rounds.iter().enumerate() {
        let remaining = layout.mu - j - 1;
        for r in 0u128..=4 {
            let mut sum = 0;
            for tail in 0..1usize << remaining {
                let mut x = point[..j].to_vec();
                x.push(r);
                x.extend((0..remaining).rev().map(|bit| ((tail >> bit) & 1) as u128));
                let d = mle_scalar(ctx, &tables[0], &x)?;
                let a = mle_scalar(ctx, &tables[1], &x)?;
                let f = mle_scalar(ctx, &tables[2], &x)?;
                let g = mle_scalar(ctx, &[1, 3, 2, 0], &x[..2])?;
                let t = |y: u128| y * (y * y + 96) % 97;
                sum += equality(ctx, &tau, &x)? * (t(d) + rho * t(f))
                    + equality(ctx, &tau[2..], &x[2..])? * rho * rho * (g * d + 97 - a);
            }
            let at_r = round
                .coefficients
                .iter()
                .rev()
                .fold(0, |v, &a| (r * v + a) % 97);
            assert_eq!(at_r, sum % 97);
        }
    }

    // The verifier controls the scope, regardless of optional prover fields.
    let mut bad = proof.clone();
    bad.first.folded_at_old = Some(ctx.zero());
    assert!(verify(&p, &key, inputs, &side, &bad, &mut tape()).is_err());
    let mut bad = proof.clone();
    bad.terminal.folded_at_new = Some(ctx.zero());
    assert!(verify(&p, &key, inputs, &side, &bad, &mut tape()).is_err());
    let extra = BatchWitnesses {
        folded: Some(&w.folded),
        ..witnesses
    };
    assert!(prove(&p, &key, inputs, &side, extra, &mut tape()).is_err());
    let mut unrelated = p.clone();
    unrelated.folded_bound = i128::MAX;
    let mut vt = tape();
    assert_eq!(
        verify(&unrelated, &key, inputs, &side, &proof, &mut vt)?,
        expected
    );
    assert_eq!(pt.events(), vt.events());

    let carried = BatchWitnesses {
        side: &next,
        ..witnesses
    };
    let (proof2, expected2, next2) = prove(&p, &key, inputs, &expected, carried, &mut tape())?;
    assert_eq!(
        verify(&p, &key, inputs, &expected, &proof2, &mut tape())?,
        expected2
    );
    validate_fold_input_opening(&p, &key, &expected2, &next2, 2 * fold_input_delta(&p)?)?;
    Ok(())
}

#[test]
fn cycle_still_requires_both_evaluations() -> Result<()> {
    let (p, key, inputs, side, w) = fixture();
    let script = || ScriptedTranscript::new(tape(&p));
    let (mut proof, _, _) = prove(&p, &key, &inputs, &side, &w, &mut script())?;
    let old = proof.first.folded_at_old.take();
    assert!(verify(&p, &key, &inputs, &side, &proof, &mut script()).is_err());
    proof.first.folded_at_old = old;
    proof.terminal.folded_at_new = None;
    assert!(verify(&p, &key, &inputs, &side, &proof, &mut script()).is_err());
    Ok(())
}
