use super::*;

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
    let (_, next, w2) = prove(&params, &key, &inputs, &actual, &next_witnesses, &mut pt).unwrap();
    assert_eq!(key.commit(&params.ring, &w2).unwrap(), next.commitment);
    assert!(witness_norm(&w2).unwrap() <= 2 * params.delta().unwrap());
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
    let digits = pack_digits(ctx, &layout, &witnesses.incoming, &witnesses.folded).unwrap();
    assert!(digits[12..].iter().flatten().all(|v| *v == 0));
    let table = coefficient_table(ctx, &digits).unwrap();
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
