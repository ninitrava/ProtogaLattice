//! Exact uniform challenge sampling for the user-specified Figure 2 variant.
//! The bounded ball is sampled by integer counting/unranking, without bias.
//! OS randomness is used for live executions. Injected sources exist for tests.
use crate::{crt_field::CrtField, transcript::frame_event, *};
use std::cmp::Ordering;
use std::io::{BufReader, Read};

pub trait RandomSource {
    fn fill_bytes(&mut self, bytes: &mut [u8]) -> Result<()>;
}
impl<R: RandomSource + ?Sized> RandomSource for &mut R {
    fn fill_bytes(&mut self, bytes: &mut [u8]) -> Result<()> {
        (**self).fill_bytes(bytes)
    }
}

/// Buffered reads from the operating system CSPRNG on Unix hosts.
pub struct OsRandom(BufReader<std::fs::File>);
impl OsRandom {
    pub fn open() -> Result<Self> {
        #[cfg(unix)]
        {
            let f = std::fs::File::open("/dev/urandom")
                .map_err(|e| Error::Randomness(e.to_string()))?;
            Ok(Self(BufReader::with_capacity(65_536, f)))
        }
        #[cfg(not(unix))]
        {
            Err(Error::Unsupported(
                "OsRandom currently supports Unix hosts".into(),
            ))
        }
    }
}
impl RandomSource for OsRandom {
    fn fill_bytes(&mut self, bytes: &mut [u8]) -> Result<()> {
        self.0
            .read_exact(bytes)
            .map_err(|e| Error::Randomness(e.to_string()))
    }
}

/// Three little-endian limbs: 7^64 < 2^180, so all supported counts fit.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Count192([u64; 3]);
impl Ord for Count192 {
    fn cmp(&self, other: &Self) -> Ordering {
        self.0.iter().rev().cmp(other.0.iter().rev())
    }
}
impl PartialOrd for Count192 {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}
impl Count192 {
    pub const ZERO: Self = Self([0, 0, 0]);
    pub const ONE: Self = Self([1, 0, 0]);
    pub const fn from_u128(n: u128) -> Self {
        Self([n as u64, (n >> 64) as u64, 0])
    }
    pub fn from_le_bytes(bytes: [u8; 24]) -> Self {
        Self(std::array::from_fn(|i| {
            u64::from_le_bytes(bytes[i * 8..(i + 1) * 8].try_into().unwrap())
        }))
    }
    pub fn to_le_bytes(self) -> [u8; 24] {
        let mut bytes = [0; 24];
        for i in 0..3 {
            bytes[i * 8..(i + 1) * 8].copy_from_slice(&self.0[i].to_le_bytes());
        }
        bytes
    }
    fn add(self, rhs: Self) -> Result<Self> {
        let mut out = [0; 3];
        let mut carry = 0u128;
        for (i, limb) in out.iter_mut().enumerate() {
            let sum = self.0[i] as u128 + rhs.0[i] as u128 + carry;
            *limb = sum as u64;
            carry = sum >> 64;
        }
        if carry != 0 {
            return Err(Error::ArithmeticOverflow);
        }
        Ok(Self(out))
    }
    fn sub(self, rhs: Self) -> Result<Self> {
        if self < rhs {
            return Err(Error::ArithmeticOverflow);
        }
        let mut out = [0; 3];
        let mut borrow = false;
        for (i, limb) in out.iter_mut().enumerate() {
            let (v, b1) = self.0[i].overflowing_sub(rhs.0[i]);
            let (v, b2) = v.overflowing_sub(u64::from(borrow));
            *limb = v;
            borrow = b1 || b2;
        }
        Ok(Self(out))
    }
    fn bit_length(self) -> usize {
        (0..3)
            .rev()
            .find(|&i| self.0[i] != 0)
            .map_or(0, |i| i * 64 + (64 - self.0[i].leading_zeros() as usize))
    }
}
impl std::fmt::Display for Count192 {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let mut value = *self;
        let mut digits = Vec::new();
        loop {
            let mut remainder = 0u128;
            for limb in value.0.iter_mut().rev() {
                let numerator = (remainder << 64) + *limb as u128;
                *limb = (numerator / 10) as u64;
                remainder = numerator % 10;
            }
            digits.push(b'0' + remainder as u8);
            if value == Self::ZERO {
                break;
            }
        }
        digits.reverse();
        write!(f, "{}", std::str::from_utf8(&digits).unwrap())
    }
}

fn uniform_below(rng: &mut impl RandomSource, bound: Count192) -> Result<Count192> {
    if bound == Count192::ZERO {
        return Err(Error::InvalidParameter("empty sampling range".into()));
    }
    let bits = bound.sub(Count192::ONE)?.bit_length();
    if bits == 0 {
        return Ok(Count192::ZERO);
    }
    let bytes = bits.div_ceil(8);
    loop {
        let mut buffer = [0u8; 24];
        rng.fill_bytes(&mut buffer[..bytes])?;
        if bits % 8 != 0 {
            buffer[bytes - 1] &= (1 << (bits % 8)) - 1;
        }
        let value = Count192::from_le_bytes(buffer);
        if value < bound {
            return Ok(value);
        }
    }
}

/// Exact uniform scalar sampling by masked-bit rejection; no modular bias.
pub fn uniform_scalar(rng: &mut impl RandomSource, q: u128) -> Result<u128> {
    if !(3..(1 << 80)).contains(&q) {
        return Err(Error::InvalidParameter(
            "unsupported scalar sampling modulus".into(),
        ));
    }
    let value = uniform_below(rng, Count192::from_u128(q))?;
    Ok(value.0[0] as u128 | ((value.0[1] as u128) << 64))
}

#[derive(Clone, Debug)]
pub struct BallSampler {
    n: usize,
    coefficient_bound: usize,
    budget: usize,
    counts: Vec<Vec<Count192>>,
}
impl BallSampler {
    /// Bounds cap allocation and ensure that 192-bit counting is sufficient.
    pub fn new(n: usize, coefficient_bound: usize, budget: usize) -> Result<Self> {
        if n == 0 || n > 64 || coefficient_bound > 3 || budget > 48 {
            return Err(Error::Unsupported(
                "ball sampler supports 1<=N<=64, c_max<=3, T<=48".into(),
            ));
        }
        let mut counts = vec![vec![Count192::ZERO; budget + 1]; n + 1];
        counts[0].fill(Count192::ONE);
        for length in 1..=n {
            for b in 0..=budget {
                let mut count = counts[length - 1][b];
                for a in 1..=coefficient_bound.min(b) {
                    count = count
                        .add(counts[length - 1][b - a])?
                        .add(counts[length - 1][b - a])?;
                }
                counts[length][b] = count;
            }
        }
        Ok(Self {
            n,
            coefficient_bound,
            budget,
            counts,
        })
    }
    pub fn cardinality(&self) -> Count192 {
        self.counts[self.n][self.budget]
    }
    pub fn contains(&self, c: &[i128]) -> bool {
        c.len() == self.n
            && c.iter()
                .all(|v| v.unsigned_abs() <= self.coefficient_bound as u128)
            && c.iter().map(|v| v.unsigned_abs()).sum::<u128>() <= self.budget as u128
    }
    /// Lexicographic block order 0,-1,+1,-2,+2,-3,+3 at each coordinate.
    pub fn unrank(&self, mut rank: Count192) -> Result<SmallChallenge> {
        if rank >= self.cardinality() {
            return Err(Error::InvalidParameter("ball rank out of range".into()));
        }
        let mut budget = self.budget;
        let mut result = Vec::with_capacity(self.n);
        for position in 0..self.n {
            let remaining = self.n - position - 1;
            let mut chosen = None;
            'coefficient: for magnitude in 0..=self.coefficient_bound.min(budget) {
                let signs: &[i128] = if magnitude == 0 { &[0] } else { &[-1, 1] };
                for sign in signs {
                    let count = self.counts[remaining][budget - magnitude];
                    if rank < count {
                        chosen = Some(sign * magnitude as i128);
                        budget -= magnitude;
                        break 'coefficient;
                    }
                    rank = rank.sub(count)?;
                }
            }
            result.push(
                chosen.ok_or_else(|| Error::InvalidParameter("ball unranking invariant".into()))?,
            );
        }
        Ok(result)
    }
    pub fn sample(&self, rng: &mut impl RandomSource) -> Result<SmallChallenge> {
        self.unrank(uniform_below(rng, self.cardinality())?)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Stage {
    Context,
    Delta,
    F,
    Alpha,
    K,
    Y(usize),
    Done,
}

/// In-process interactive verifier challenge source. Challenges are drawn only
/// after the preceding prover message is absorbed. This is NOT Fiat-Shamir.
pub struct InteractiveTranscript<R: RandomSource> {
    rng: R,
    field: CrtField,
    ball: BallSampler,
    q: u128,
    k: usize,
    stage: Stage,
    domain: Vec<u8>,
    tape: Vec<Challenge>,
    events: Vec<TranscriptEvent>,
}
impl<R: RandomSource> InteractiveTranscript<R> {
    pub fn new(params: &ProtocolParams, rng: R) -> Result<Self> {
        params.validate_fold()?;
        if params.challenge_coefficient_bound != 3 || params.challenge_l1_bound != 48 {
            return Err(Error::Unsupported(
                "live Figure2 profile requires c_max=3 and T=48".into(),
            ));
        }
        let field = CrtField::new(&params.ring)?;
        let ball = BallSampler::new(64, 3, 48)?;
        let mut domain = b"PGLv4/interactive/uniform-C64-3-48/diagonal-CRT16/v1".to_vec();
        domain.extend_from_slice(&params.ring.q.to_le_bytes());
        domain.extend_from_slice(&field.omega().to_le_bytes());
        domain.extend_from_slice(&encode_rings(std::slice::from_ref(field.generator())));
        domain.extend_from_slice(&ball.cardinality().to_le_bytes());
        Ok(Self {
            rng,
            field,
            ball,
            q: params.ring.q,
            k: params.fold_arity,
            stage: Stage::Context,
            domain,
            tape: Vec::new(),
            events: Vec::new(),
        })
    }
    pub fn events(&self) -> &[TranscriptEvent] {
        &self.events
    }
    pub fn challenges(&self) -> &[Challenge] {
        &self.tape
    }
    pub fn complete(&self) -> bool {
        self.stage == Stage::Done
    }
    /// Public verifier replay of the actual independently drawn challenges.
    pub fn replay(&self) -> Result<ScriptedTranscript> {
        if !self.complete() {
            return Err(Error::InvalidProof(
                "incomplete interactive transcript".into(),
            ));
        }
        Ok(ScriptedTranscript::with_domain(
            self.tape.clone(),
            self.domain.clone(),
        ))
    }
}
impl<R: RandomSource> Transcript for InteractiveTranscript<R> {
    fn domain_descriptor(&self) -> Vec<u8> {
        self.domain.clone()
    }
    fn absorb(&mut self, label: &'static str, data: &[u8]) -> Result<()> {
        self.stage = match (self.stage, label) {
            (Stage::Context, "fold/context") => Stage::Delta,
            (Stage::F, "fold/F") => Stage::Alpha,
            (Stage::K, "fold/K") => Stage::Y(0),
            _ => {
                return Err(Error::InvalidProof(
                    "unexpected interactive message order".into(),
                ))
            }
        };
        self.events.push(frame_event(0, label, data));
        Ok(())
    }
    fn challenge_ring(&mut self, label: &'static str) -> Result<Ring> {
        let next = match (self.stage, label) {
            (Stage::Delta, "fold/delta") => Stage::F,
            (Stage::Alpha, "fold/alpha") => Stage::K,
            _ => {
                return Err(Error::InvalidProof(
                    "unexpected field challenge order".into(),
                ))
            }
        };
        let mut coefficients = [0; 4];
        for a in &mut coefficients {
            *a = uniform_scalar(&mut self.rng, self.q)?;
        }
        let value = self.field.embed(&coefficients)?;
        self.stage = next;
        self.events.push(frame_event(
            3,
            label,
            &encode_rings(std::slice::from_ref(&value)),
        ));
        self.tape.push(Challenge::Ring(value.clone()));
        Ok(value)
    }
    fn challenge_small(&mut self, label: &'static str) -> Result<SmallChallenge> {
        let index = match self.stage {
            Stage::Y(i) if label == "fold/y" => i,
            _ => {
                return Err(Error::InvalidProof(
                    "unexpected small challenge order".into(),
                ))
            }
        };
        let value = self.ball.sample(&mut self.rng)?;
        self.stage = if index + 1 == self.k {
            Stage::Done
        } else {
            Stage::Y(index + 1)
        };
        let mut bytes = (value.len() as u64).to_le_bytes().to_vec();
        for c in &value {
            bytes.extend_from_slice(&c.to_le_bytes());
        }
        self.events.push(frame_event(1, label, &bytes));
        self.tape.push(Challenge::Small(value.clone()));
        Ok(value)
    }
    fn challenge_scalar(&mut self, _: &'static str) -> Result<u128> {
        Err(Error::Unsupported(
            "Figure2 has no base-field scalar challenge".into(),
        ))
    }
}
