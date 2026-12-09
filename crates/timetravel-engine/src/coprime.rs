//! **Internal**: not part of the consumer API; it may change without notice.
//!
//! The tick-counting helpers of the engine: how many numerators in a range are
//! coprime to a denominator, that is, how many fractions with that denominator
//! are in lowest terms.

use timetravel_exact::ExactError;

/// The distinct prime factors of `n`, ascending: 12 gives `[2, 3]`, and 0 and 1
/// give none. Trial division, which is cheap for the denominators it serves (a
/// division is at most 1,000,000, so at most 1,000 candidates).
#[must_use]
pub fn distinct_prime_factors(n: u64) -> Vec<u64> {
    let mut primes = Vec::new();
    let mut rest = n;
    let mut candidate: u64 = 2;
    while candidate
        .checked_mul(candidate)
        .is_some_and(|square| square <= rest)
    {
        if rest.checked_rem(candidate) == Some(0) {
            primes.push(candidate);
            while rest.checked_rem(candidate) == Some(0) {
                rest = rest.checked_div(candidate).unwrap_or(1);
            }
        }
        let step = if candidate == 2 { 1 } else { 2 };
        candidate = candidate.saturating_add(step);
    }
    if rest > 1 {
        primes.push(rest);
    }
    primes
}

/// How many whole numbers `p` in `[lo, hi)` have no prime factor in `primes`,
/// as an alternating sum over the squarefree products `e` of the primes
/// (Moebius): the sum of `mu(e) x (floor((hi - 1) / e) - floor((lo - 1) / e))`.
/// For the distinct primes of a denominator `q` it is the number of numerators
/// in the range that are coprime to `q`; `p = 0` counts only when there are no
/// primes (`q = 1`, the fraction `0/1`). An empty or reversed range holds none.
///
/// # Errors
/// [`ExactError::Overflow`] only for more primes than any `u64` has.
pub fn coprime_count_by_primes(primes: &[u64], lo: u64, hi: u64) -> Result<u64, ExactError> {
    if hi <= lo {
        return Ok(0);
    }
    let upper = i128::from(hi).checked_sub(1).ok_or(ExactError::Overflow)?;
    let lower = i128::from(lo).checked_sub(1).ok_or(ExactError::Overflow)?;
    // The squarefree products of the primes, each with its sign (even count of
    // primes: positive).
    let mut products: Vec<(i128, bool)> = vec![(1, true)];
    for prime in primes {
        let prime = i128::from(*prime);
        let mut extended = Vec::with_capacity(products.len().saturating_mul(2));
        for (product, positive) in &products {
            extended.push((
                product.checked_mul(prime).ok_or(ExactError::Overflow)?,
                !positive,
            ));
        }
        products.extend(extended);
    }
    let mut total: i128 = 0;
    for (product, positive) in products {
        let above = upper
            .checked_div_euclid(product)
            .ok_or(ExactError::Overflow)?;
        let below = lower
            .checked_div_euclid(product)
            .ok_or(ExactError::Overflow)?;
        let term = above.checked_sub(below).ok_or(ExactError::Overflow)?;
        total = if positive {
            total.checked_add(term)
        } else {
            total.checked_sub(term)
        }
        .ok_or(ExactError::Overflow)?;
    }
    u64::try_from(total).map_err(|_| ExactError::Overflow)
}

/// How many numerators `p` in `[lo, hi)` are coprime to `denominator`: the
/// number of fractions `p / denominator` in lowest terms in that range of
/// numerators. `coprime_count(q, 0, q)` is Euler's totient of `q`.
///
/// # Errors
/// [`ExactError::DivisionByZero`] for a denominator of 0.
pub fn coprime_count(denominator: u64, lo: u64, hi: u64) -> Result<u64, ExactError> {
    if denominator == 0 {
        return Err(ExactError::DivisionByZero);
    }
    coprime_count_by_primes(&distinct_prime_factors(denominator), lo, hi)
}
