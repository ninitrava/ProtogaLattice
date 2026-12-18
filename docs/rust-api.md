# Reference implementation interfaces

Scope: the base-field protocols in ProtogaLattice v4, Figures 2, 3 and 5, and the implementation specification produced in this chat. The reference returns pending main and range accumulators. It contains no decider or final argument.

The initial backend uses small prime moduli and checked `i128` integer arithmetic. It is an executable reference for protocol development, not the paper's 70/74-bit parameter backend. The integer witness and its modular image have separate types. No external Rust dependency is required.

## Shared core contract

All items below are exported by `pgl_core`. Operations that depend on untrusted dimensions or integer growth return `Result<T>`.

```rust
pub type Result<T> = std::result::Result<T, Error>;
pub enum Error {
    InvalidParameter(String), Dimension(String), InvalidProof(String),
    BoundExceeded(String), ArithmeticOverflow, Unsupported(String),
}
pub type IntegerPolynomial = Vec<i128>;
pub type Witness = Vec<IntegerPolynomial>;
pub type SmallChallenge = IntegerPolynomial;

pub struct Ring(pub Vec<u64>);
pub struct RingContext { pub q: u64, pub n: usize }
// RingContext methods:
// new(q,n)->Result<Self>; validate(&Ring)->Result<()>;
// zero()->Ring; one()->Ring; constant(i128)->Ring;
// from_integer(&[i128])->Result<Ring>; centered(&Ring)->Result<IntegerPolynomial>;
// add(&Ring,&Ring), sub(&Ring,&Ring), mul(&Ring,&Ring)->Result<Ring>;
// scale(&Ring,u64)->Result<Ring>; pow(&Ring,usize)->Result<Ring>;
// fadd(u64,u64), fsub(u64,u64), fmul(u64,u64), fpow(u64,usize)->u64;
// finv(u64)->Result<u64>.

pub struct Commitment(pub Vec<Ring>);
pub struct CommitmentKey { pub rows: Vec<Vec<Ring>> }
// Key methods: width()->usize; rank()->usize;
// validate(&RingContext)->Result<()>;
// commit(&RingContext,&Witness)->Result<Commitment>;
// ensure_prefix(&CommitmentKey)->Result<()>: self is the extended key.
pub fn combine_commitments(ctx:&RingContext, coefficients:&[Ring],
                           commitments:&[Commitment])->Result<Commitment>;
pub fn embed_witness(ctx:&RingContext,w:&Witness)->Result<Vec<Ring>>;
pub fn witness_norm(w:&Witness)->Result<i128>;
pub fn pad_witness(ctx:&RingContext,w:&Witness,width:usize)->Result<Witness>;
pub fn combine_witnesses(ctx:&RingContext,coefficients:&[IntegerPolynomial],
                         witnesses:&[Witness])->Result<Witness>;
pub fn validate_small(ctx:&RingContext,c:&SmallChallenge,bound:i128)->Result<()>;

pub struct MultiPoly {
    pub variables: usize,
    pub terms: std::collections::BTreeMap<Vec<usize>,Ring>,
}
// MultiPoly methods: zero(variables)->Self; constant(variables,Ring)->Self;
// variable(ctx,variables,index)->Result<Self>; degree()->usize;
// validate(&self,ctx)->Result<()>;
// add(&self,ctx,&Self), sub(&self,ctx,&Self), mul(&self,ctx,&Self)->Result<Self>;
// scale(&self,ctx,&Ring)->Result<Self>; evaluate(&self,ctx,&[Ring])->Result<Ring>;
// compose(&self,ctx,&[Self])->Result<Self>.
pub trait Relation {
    fn witness_width(&self)->usize;
    fn row_count(&self)->usize;
    fn degree(&self)->usize;
    fn evaluate(&self,ctx:&RingContext,w:&[Ring])->Result<Vec<Ring>>;
    fn evaluate_affine(&self,ctx:&RingContext,w:&[MultiPoly])->Result<Vec<MultiPoly>>;
    fn descriptor(&self,ctx:&RingContext)->Result<Vec<u8>>;
}
pub struct SparseRelation { pub width:usize, pub rows:Vec<MultiPoly> }
pub fn weighted_evaluation(ctx:&RingContext,beta:&[Ring],rows:&[Ring])->Result<Ring>;
pub fn weighted_polynomial(ctx:&RingContext,beta:&[Ring],rows:&[MultiPoly])->Result<MultiPoly>;
pub fn evaluate_univariate(ctx:&RingContext,coefficients:&[Ring],x:&Ring)->Result<Ring>;

pub fn mle_scalar(ctx:&RingContext,table:&[u64],point:&[u64])->Result<u64>;
pub fn mle_ring(ctx:&RingContext,table:&[Ring],point:&[u64])->Result<Ring>;
pub fn equality(ctx:&RingContext,a:&[u64],b:&[u64])->Result<u64>;
pub fn line_polynomial(ctx:&RingContext,table:&[Ring],r0:&[u64],r1:&[u64])->Result<Vec<Ring>>;

pub struct ProtocolParams {
    pub ring:RingContext, pub witness_width:usize, pub commitment_rank:usize,
    pub fold_arity:usize, pub boot_arity:usize, pub relation_degree:usize,
    pub fresh_bound:i128, pub main_bound:i128, pub folded_bound:i128,
    pub base:i128, pub challenge_l1_bound:i128, pub max_cycles:u64,
}
// Params methods: validate()->Result<()>; delta()->Result<i128>.
// The first RP implementation requires fresh_bound == 1.

pub struct MainAccumulator { pub commitment:Commitment, pub beta:Vec<Ring>, pub error:Ring }
pub struct RangeAccumulator { pub commitment:Commitment, pub point:Vec<u64>, pub value:Ring }

pub trait Transcript {
    fn absorb(&mut self,label:&'static str,data:&[u8])->Result<()>;
    fn challenge_small(&mut self,label:&'static str)->Result<SmallChallenge>;
    fn challenge_scalar(&mut self,label:&'static str)->Result<u64>;
}
pub enum Challenge { Small(SmallChallenge), Scalar(u64) }
pub struct TranscriptEvent { pub label:&'static str, pub data:Vec<u8> }
pub struct ScriptedTranscript { /* explicit deterministic test challenge tape */ }
// new(Vec<Challenge>)->Self; events()->&[TranscriptEvent]; remaining()->usize.
// ScriptedTranscript is only a test/example oracle, never Fiat-Shamir.

pub fn encode_rings(values:&[Ring])->Vec<u8>;
pub fn encode_scalars(values:&[u64])->Vec<u8>;
pub fn encode_commitments(values:&[Commitment])->Vec<u8>;
pub fn encode_polynomials(values:&[MultiPoly])->Vec<u8>;
```

All state/message types derive `Clone`, `Debug`, `PartialEq`, and `Eq` where applicable. Encoders use fixed-width little-endian integers and explicit length framing. Polynomial exponent arrays have exactly the declared number of variables. MLE tables use most-significant-coordinate-first ordering.

## Protocol crate contracts

`pgl_fold::prove(params,key,relation,incoming,w_in,fresh_commitments,fresh_witnesses,transcript)` returns `(FoldProof, MainAccumulator, Witness)`. `pgl_fold::verify(params,key,relation,incoming,fresh_commitments,proof,transcript)` returns `MainAccumulator`.

`pgl_boot::prove(params,key,relation,incoming,w_in,transcript)` returns `(BootProof, MainAccumulator, Witness)`. `pgl_boot::verify(params,key,relation,incoming,proof,transcript)` returns `MainAccumulator`.

`pgl_range::Layout::new(params)` derives the two exact-sum ternary gadgets and their padded layout. Its public fields include `extended_width`, `ell_hat`, and `mu`.

`pgl_range::RangeInputs` contains `incoming: MainAccumulator`, `folded: MainAccumulator`, and `fresh: Vec<Commitment>`. `RangeWitnesses` contains `incoming: Witness`, `folded: Witness`, `fresh: Vec<Witness>`, and `side: Witness`.

`pgl_range::prove(params,extended_key,inputs,side,range_witnesses,transcript)` returns `(RangeProof, RangeAccumulator, Witness)`. `pgl_range::verify(params,extended_key,inputs,side,proof,transcript)` returns `RangeAccumulator`.

Each argument is borrowed (`&`); the transcript is `&mut impl Transcript`, and the relation is `&impl Relation`. Prover functions validate the supplied honest inputs and actual integer bounds. Verifiers receive no witness. They enforce every immediate Figure 2/3/5 check and return deferred accumulator statements. The coordinator binds public context, calls Fold then Boot then RP, enforces the finite horizon, and updates state transactionally.
