//! G5: the treasury keeps each inflow (g5-treasury.lang, defs g5DistD and g5Tr).
//!
//! covN has the policy none, so fateOf covN is impossible (g5Impossible).
//! Under impossible, distribute is distRet: the measure does not change and
//! the treasury keeps a * 2^P of an inflow a (P = 32). The debreu arm of
//! distribute (G1 and G3) is not in the closure of the two defs, and no host
//! call is. g5M is makeMeasure with no holding, supply 100 and distributed
//! 0u. g5DistD distributes a rent inflow of 100u and gives distributed, 0u.
//! g5Tr is the treasury fold over a rent inflow of 100u and then a sale
//! inflow of 7u, and gives the sum, 107 * 2^32 = 459561500672. The program
//! prints the normal forms of g5DistD and g5Tr, in that order.
use std::fmt;

use k256::elliptic_curve::bigint::{CheckedAdd, CheckedMul, Encoding};
use k256::elliptic_curve::subtle::CtOption;
use k256::U256;

const TWO_P: U256 = U256::from_u64(1 << 32);
/// makeMeasure is full above this count of holdings.
const MAX_HOLDERS: usize = 1024;

/// A big-endian 32-byte word.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
struct Word([u8; 32]);

/// The word with these big-endian bytes at the end.
fn word(bytes: &[u8]) -> Word {
    let pad = 32usize.saturating_sub(bytes.len());
    Word(std::array::from_fn(|i| {
        i.checked_sub(pad).and_then(|k| bytes.get(k)).copied().unwrap_or(0)
    }))
}

impl fmt::Display for Word {
    /// The decimal text of the word.
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        let digits = self.0.iter().fold(Vec::<u32>::new(), |ds, b| {
            let (low, carry) = ds.iter().fold((Vec::new(), u32::from(*b)), |(acc, c), d| {
                let v = d * 256 + c;
                ([acc, vec![v % 10]].concat(), v / 10)
            });
            let high = std::iter::successors(Some(carry), |c| Some(c / 10))
                .take_while(|c| *c > 0)
                .map(|c| c % 10);
            low.into_iter().chain(high).collect()
        });
        let text: String = digits.iter().rev().map(u32::to_string).collect();
        f.write_str(if text.is_empty() { "0" } else { text.as_str() })
    }
}

fn u256_word(v: &U256) -> Word {
    word(&v.to_be_bytes())
}

fn opt(v: CtOption<U256>) -> Option<U256> {
    v.into()
}

/// The fail names of the domain Except (G5 fails only with full).
enum Fail {
    Full,
}

impl fmt::Display for Fail {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        f.write_str(match self {
            Fail::Full => "full",
        })
    }
}

/// An inflow, inflowOf kind amount: a rent or a sale of a U256 amount.
enum Inflow {
    Rent(U256),
    Sale(U256),
}

impl Inflow {
    /// amount: the U256 of the inflow, of either kind.
    fn amount(&self) -> U256 {
        match self {
            Inflow::Rent(a) | Inflow::Sale(a) => *a,
        }
    }
}

/// A holding of G1 to G4 is an identity and three ciphertexts. No holding is
/// in the closure of g5DistD and g5Tr (g5M has the empty bag, fmUnit), so the
/// G5 type has no value.
enum Holding {}

/// The measure: the bag of holdings, the supply and the distributed sum.
struct Measure {
    bag: Vec<Holding>,
    /// Only the debreu arm of distribute reads the supply. That arm is not in
    /// the G5 closure.
    #[allow(dead_code)]
    supply: U256,
    distributed: U256,
}

type Out = Result<(Measure, U256), Fail>;

/// makeMeasure: the measure, or full above MAX_HOLDERS holdings.
fn make_measure(bag: Vec<Holding>, supply: U256, distributed: U256) -> Result<Measure, Fail> {
    Some(Measure { bag, supply, distributed }).filter(|s| s.bag.len() <= MAX_HOLDERS).ok_or(Fail::Full)
}

/// distRet, the impossible arm of distribute: the measure s and a 2^P, or
/// full when a 2^P is not a U256.
fn dist_ret(s: Measure, i: &Inflow) -> Out {
    opt(i.amount().checked_mul(&TWO_P)).map(|t| (s, t)).ok_or(Fail::Full)
}

/// tyStep: distribute the inflow, then add its U256 to the sum.
fn ty_step((s, sum): (Measure, U256), i: &Inflow) -> Out {
    dist_ret(s, i).and_then(|(q, t)| opt(sum.checked_add(&t)).map(|n| (q, n)).ok_or(Fail::Full))
}

/// treasury: the steps in the ledger order from (s, 0u); a fail stays.
fn treasury(s: Measure, inflows: &[Inflow]) -> Out {
    inflows.iter().fold(Ok((s, U256::ZERO)), |e, i| e.and_then(|p| ty_step(p, i)))
}

/// The normal form of an Except U256.
fn show_except(e: &Result<U256, Fail>) -> String {
    e.as_ref().map_or_else(|fail| format!("exFail U256 {fail}"), |t| format!("exEta U256 {}u", u256_word(t)))
}

/// g5M: makeMeasure with no holding, supply 100 and distributed 0u.
fn g5_m() -> Result<Measure, Fail> {
    make_measure(Vec::new(), U256::from_u64(100), U256::ZERO)
}

/// g5DistD: distribute a rent inflow of 100u, then the distributed sum.
fn g5_dist_d() -> Result<U256, Fail> {
    g5_m().and_then(|s| dist_ret(s, &Inflow::Rent(U256::from_u64(100)))).map(|(r, _)| r.distributed)
}

/// g5Tr: the treasury over a rent of 100u and then a sale of 7u, then the sum.
fn g5_tr() -> Result<U256, Fail> {
    let inflows = [Inflow::Rent(U256::from_u64(100)), Inflow::Sale(U256::from_u64(7))];
    g5_m().and_then(|s| treasury(s, &inflows)).map(|(_, t)| t)
}

fn main() {
    println!("{}", show_except(&g5_dist_d()));
    println!("{}", show_except(&g5_tr()));
}
