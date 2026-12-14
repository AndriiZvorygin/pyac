//! Choose a mantissa denominator for a base-D float.
//!
//! ```text
//! value = (-1)^s * (1 + m/D) * 2^(e-bias),   0 <= m < D
//! ```
//!
//! Two properties trade off, and they are different in kind:
//!
//! - **step**: `1/(2D)`. Larger `D` is finer. A scalar.
//! - **coverage**: which rationals `p/q` are exactly representable. A *set*.
//!
//! The set has no total order. Two bases that each cover denominators the other
//! misses are incomparable on coverage alone; only a weighting makes them
//! comparable, and the weighting is a claim about the workload.
//!
//! # What "exact" means
//!
//! A value `v` is exact iff, after normalising into `[1,2)` as `v = v' * 2^p`,
//! `(v' - 1) * D` is an integer. Consequences:
//!
//! - `1/2`, `1/4`, `1/8` are exact for **any** `D`, because the exponent
//!   supplies the power of two. In a float, dyadic factors are free.
//! - `1/6` is exact iff `3 | D`, not `6 | D`.
//! - `1/9` is exact iff `9 | D`, so higher powers need matching powers.
//!
//! So only the **odd part** of a denominator needs mantissa support, and this
//! is why a base like `840 = 2^3 * 3 * 5 * 7` is wrong for a float: its three
//! factors of two buy nothing the exponent does not already give. `945 = 3^3 *
//! 5 * 7` is both finer and covers more.
//!
//! # Weighting
//!
//! Satz (2024), arXiv:2403.12773, "Integers & Prime Numbers: Deriving Zipf's
//! Law": in a prime factorisation of integers the occurrence frequency of a
//! prime is
//!
//! ```text
//! f(N, p) = N (1/p + 1/p^2 + ...) = N / (p - 1)
//! ```
//!
//! so primes follow a Zipf law by rank. Normalising over the primes below a cap
//! gives each prime a share of total prime-factor occurrences. This is a
//! measured and derived prior over **integers**, not a measurement of trained
//! tensor values.
//!
//! # Usage
//!
//! ```text
//! best-mantissa-base --bits 10 16 25
//! best-mantissa-base --bits 25 --primes 3 5 7 11 13
//! best-mantissa-base --bits 16 --int
//! ```

#![allow(non_snake_case)]

use std::collections::BTreeMap;

/// Outcome of scoring one candidate denominator.
struct Candidate {
    d: u64,
    label: String,
    /// Weighted coverage of odd primes, in [0, 1). This is what `D` pays for.
    odd_share: f64,
    /// Weighted coverage including the free dyadic mass.
    total_share: f64,
    /// Highest power of each odd prime dividing `D`.
    primes: BTreeMap<u64, u32>,
    /// Total divisor count: the HCN criterion.
    divisors: u64,
    /// Divisors of the **odd part** only. This is the number that matters for a
    /// float, because the exponent supplies every power of two for free.
    ///
    /// Total divisors is a misleading criterion here: it rewards factors of 2,
    /// which buy nothing. `840 = 2^3*3*5*7` has 32 divisors to `945 = 3^3*5*7`'s
    /// 16, yet 945 has twice the odd divisors (16 vs 8) and strictly better
    /// coverage. Ranking floats by total divisors would pick the worse number.
    odd_divisors: u64,
}

fn main() -> std::process::ExitCode {
    let mut bits: Vec<u32> = vec![25];
    let mut prime_cap: u64 = 173;
    let mut integer_mode = false;
    let mut required: Vec<u64> = Vec::new();

    let args: Vec<String> = std::env::args().skip(1).collect();
    let mut index = 0;
    while index < args.len() {
        match args[index].as_str() {
            "--bits" => {
                index += 1;
                bits.clear();
                while index < args.len() && !args[index].starts_with("--") {
                    match args[index].parse() {
                        Ok(value) => bits.push(value),
                        Err(_) => {
                            eprintln!("--bits expects integers");
                            return std::process::ExitCode::FAILURE;
                        }
                    }
                    index += 1;
                }
                continue;
            }
            "--prime-cap" => {
                index += 1;
                prime_cap = args
                    .get(index)
                    .and_then(|v| v.parse().ok())
                    .unwrap_or(prime_cap);
            }
            "--int" => integer_mode = true,
            "--primes" => {
                index += 1;
                while index < args.len() && !args[index].starts_with("--") {
                    match args[index].parse() {
                        Ok(value) => required.push(value),
                        Err(_) => {
                            eprintln!("--primes expects integers");
                            return std::process::ExitCode::FAILURE;
                        }
                    }
                    index += 1;
                }
                continue;
            }
            other => {
                eprintln!("unknown argument {other}");
                eprintln!(
                    "usage: best-mantissa-base [--bits N...] [--prime-cap P] [--int] [--primes q...]"
                );
                return std::process::ExitCode::FAILURE;
            }
        }
        index += 1;
    }

    if bits.is_empty() {
        bits.push(25);
    }
    let (primes, shares) = zipf_shares(prime_cap);
    for bit_width in bits {
        examine(bit_width, &primes, &shares, integer_mode, &required);
    }
    std::process::ExitCode::SUCCESS
}

// ---------------------------------------------------------------------------
// primes and weighting
// ---------------------------------------------------------------------------

/// **separate-sieve**, Pyac identifier `pcap slif` (Open English WordNet 2025
/// `v:00677687-v`): *"distinguish and separate out"*. Computes every prime up
/// to `limit` by crossing out composites and keeping the survivors.
fn separateSieve(limit: u64) -> Vec<u64> {
    if limit < 2 {
        return Vec::new();
    }
    let mut flags = vec![true; limit as usize + 1];
    flags[0] = false;
    flags[1] = false;
    let mut i = 2u64;
    while i * i <= limit {
        if flags[i as usize] {
            let mut j = i * i;
            while j <= limit {
                flags[j as usize] = false;
                j += i;
            }
        }
        i += 1;
    }
    flags
        .iter()
        .enumerate()
        .filter(|(_, ok)| **ok)
        .map(|(value, _)| value as u64)
        .collect()
}

/// Primes below `cap`, and each one's share of total prime-factor occurrences.
///
/// Share is proportional to `1/(p-1)` (Satz eq. 3), normalised over the primes
/// in scope so the shares sum to 1.
fn zipf_shares(cap: u64) -> (Vec<u64>, BTreeMap<u64, f64>) {
    let primes = separateSieve(cap.saturating_sub(1));
    let normaliser: f64 = primes.iter().map(|p| 1.0 / (*p as f64 - 1.0)).sum();
    let shares = primes
        .iter()
        .map(|p| (*p, (1.0 / (*p as f64 - 1.0)) / normaliser))
        .collect();
    (primes, shares)
}

// ---------------------------------------------------------------------------
// exactness
// ---------------------------------------------------------------------------

/// **odd-integer**, Pyac identifier `drik hnuc` (Open English WordNet 2025
/// `a:00916568-a`): *"not divisible by two"*. Strips every factor of two from
/// `n`, returning the odd part.
fn oddInteger_part(mut n: u64) -> u64 {
    while n > 1 && n % 2 == 0 {
        n /= 2;
    }
    n
}

/// Highest power of each odd prime dividing `d`. `2` is excluded: in a float
/// the exponent supplies every power of two.
fn covered_primes(mut d: u64, primes: &[u64]) -> BTreeMap<u64, u32> {
    let mut out = BTreeMap::new();
    for &p in primes {
        if p == 2 {
            continue;
        }
        let mut e = 0;
        while d % p == 0 {
            d /= p;
            e += 1;
        }
        if e > 0 {
            out.insert(p, e);
        }
    }
    out
}

/// **coverage-extent**, Pyac identifier `tyun kwak` (Open English WordNet 2025
/// `n:05131025-n`): *"the extent to which something is covered"*. Weighted
/// coverage: `(total, odd_only)`.
///
/// A prime present to power `e` covers `1 - p^-e` of that prime's occurrence
/// mass, because `1/p .. 1/p^e` are exact and higher powers are not.
///
/// `odd_only` is the part `D` has to pay for, and is what discriminates
/// candidates. `total` includes the dyadic mass, which every float base gets
/// free, so it flattens the comparison.
fn coverageExtent(d: u64, shares: &BTreeMap<u64, f64>, integer_mode: bool) -> (f64, f64) {
    let primes: Vec<u64> = shares.keys().copied().collect();
    let covered = covered_primes(d, &primes);
    let mut total = 0.0;
    let mut odd = 0.0;
    for (&p, &share) in shares {
        if p == 2 {
            if !integer_mode {
                total += share;
            } else {
                let mut e = 0;
                let mut v = d;
                while v > 1 && v % 2 == 0 {
                    v /= 2;
                    e += 1;
                }
                if e > 0 {
                    total += share * (1.0 - 2f64.powi(-(e as i32)));
                }
            }
            continue;
        }
        if let Some(&e) = covered.get(&p) {
            let gained = share * (1.0 - (p as f64).powi(-(e as i32)));
            total += gained;
            odd += gained;
        }
    }
    (total, odd)
}

// ---------------------------------------------------------------------------
// candidates
// ---------------------------------------------------------------------------

/// **maximum**, Pyac identifier `klok hxit` (Open English WordNet 2025
/// `r:00105215-r`): *"not more than"*. The maximum multiple of `base` not
/// exceeding `limit`: `base * (limit / base)`, or `None` when `base` is zero or
/// above `limit`.
fn maximum_multiple(base: u64, limit: u64) -> Option<u64> {
    if base == 0 || base > limit {
        return None;
    }
    let k = limit / base;
    if k == 0 { None } else { Some(base * k) }
}

/// **coverage-extent**, Pyac identifier `tyun kwak` (Open English WordNet 2025
/// `n:05131025-n`): *"the extent to which something is covered"*. The
/// coverage-maximising denominator under `limit`, by incremental greedy on
/// a separable concave knapsack.
///
/// For an odd prime `p` the value of leaving it in to power `e` is
/// `share(p) * (1 - p^-e)`, a concave curve in `e`, and the cost is `e * log2(p)`.
/// Maximising a separable concave objective under one linear budget is solved by
/// taking increments in order of marginal value per bit — no search needed.
///
/// This family exists because the other constructions only ever take the
/// *largest multiple* of a base, which jumps over better shapes. At 57 bits it
/// finds `3^4*5^2*7^2*11*13*17*19*23*29*31*37*41`, which has both higher
/// coverage (49.85%) and a finer step than the largest highly composite number
/// under the limit (48.95%). No base/LCM/HCN family reaches it.
fn greedy_coverageExtent(limit: u64, shares: &BTreeMap<u64, f64>) -> u64 {
    let budget = (limit as f64).log2();
    let primes: Vec<u64> = shares.keys().copied().filter(|p| *p != 2).collect();
    // steps[i][k] is the increment from exponent k to k+1 for primes[i]:
    // (marginal gain, cost in bits).
    let mut steps: Vec<Vec<(f64, f64)>> = Vec::with_capacity(primes.len());
    for &p in &primes {
        let share = shares[&p];
        let cost = (p as f64).log2();
        let mut out = Vec::new();
        let mut prev = 0.0;
        let mut power = 1u64;
        loop {
            match power.checked_mul(p) {
                Some(next) if next <= limit => power = next,
                _ => break,
            }
            let exponent = out.len() as i32 + 1;
            let cur = share * (1.0 - (p as f64).powi(-exponent));
            out.push((cur - prev, cost));
            prev = cur;
        }
        steps.push(out);
    }
    let mut next = vec![0usize; primes.len()];
    let mut spent = 0.0f64;
    let mut d = 1u64;
    loop {
        let mut best: Option<(usize, f64)> = None;
        for i in 0..primes.len() {
            if next[i] >= steps[i].len() {
                continue;
            }
            let (gain, cost) = steps[i][next[i]];
            let ratio = gain / cost;
            if best.map_or(true, |(_, r)| ratio > r) {
                best = Some((i, ratio));
            }
        }
        let Some((i, _)) = best else { break };
        let (_, cost) = steps[i][next[i]];
        if spent + cost > budget + 1e-9 {
            // Costs are per-prime fixed, so no later increment of this prime fits.
            next[i] = steps[i].len();
            continue;
        }
        let Some(next_d) = d.checked_mul(primes[i]) else {
            next[i] = steps[i].len();
            continue;
        };
        spent += cost;
        d = next_d;
        next[i] += 1;
    }
    d
}

/// Candidate denominators, `D` -> construction label.
///
/// The useful shape is: pick a base for coverage, then multiply by the largest
/// multiplier that still fits. Coverage comes from the base; the multiplier
/// recovers step size at no coverage cost, though it may contribute extra
/// primes for free. The prime set is always read off `D`, never assumed.
fn candidates(
    limit: u64,
    primes: &[u64],
    shares: &BTreeMap<u64, f64>,
    integer_mode: bool,
) -> BTreeMap<u64, String> {
    let mut out = BTreeMap::new();
    let odd_primes: Vec<u64> = primes.iter().copied().filter(|p| *p != 2).collect();

    // products of the smallest r odd primes, then fill
    let mut base = 1u64;
    for r in 1..=odd_primes.len() {
        match base.checked_mul(odd_primes[r - 1]) {
            Some(next) if next <= limit => base = next,
            _ => break,
        }
        if let Some(d) = maximum_multiple(base, limit) {
            let mut label = format!("base {}", join_exponents(&odd_primes[..r]));
            if d != base {
                label.push_str(&format!(" x{}", d / base));
            }
            out.entry(d).or_insert(label);
        }
    }

    // contiguous LCMs, so the "cover 2..N" family is represented
    let mut lcm = 1u64;
    for q in 2..=63u64 {
        lcm = lcm / gcd(lcm, q) * q;
        if lcm > limit {
            break;
        }
        if let Some(d) = maximum_multiple(lcm, limit) {
            out.entry(d).or_insert(format!("LCM(1..{q})"));
        }
    }

    // Highly composite numbers up to the limit. An HCN has more divisors than
    // any smaller number, which is a *different* objective from Zipf coverage,
    // but the two overlap heavily and the largest HCN under the limit is often
    // the best coverage too. Without this family the search misses candidates
    // that no "largest multiple of a base" construction reaches: at 2^25 the
    // largest HCN is 32,432,400 = 2^4*3^4*5^2*7*11*13, whose 600 divisors beat
    // every other number under the limit, and the LCM family cannot produce it
    // because the largest multiple of LCM(1..13) is a different number.
    for (d, divisors) in highly_composite(limit) {
        out.entry(d)
            .or_insert_with(|| format!("HCN ({divisors} divisors)"));
    }

    // the coverage-maximising shape, which no base/LCM/HCN construction reaches
    if !integer_mode {
        out.entry(greedy_coverageExtent(limit, shares))
            .or_insert_with(|| "greedy coverage max".to_owned());
    }

    // the bare maximum, as the step-size extreme
    let max = if integer_mode && limit % 2 == 0 {
        limit - 1
    } else {
        limit
    };
    out.entry(max)
        .or_insert("max D (no divisor structure)".to_owned());
    out
}

/// Highly composite numbers `<= limit`, with their divisor counts.
///
/// An HCN is a number with more divisors than any smaller number, so it is a
/// record-breaker under the divisor-count order. Every HCN has non-increasing
/// exponents over increasing primes (2^a 3^b 5^c ... with a >= b >= c), which
/// makes a bounded depth-first walk over the exponent structure exhaustive.
fn highly_composite(limit: u64) -> Vec<(u64, u64)> {
    const WALK_PRIMES: [u64; 16] = [2, 3, 5, 7, 11, 13, 17, 19, 23, 29, 31, 37, 41, 43, 47, 53];
    let mut found: Vec<(u64, u64)> = Vec::new();
    walk_hcn(&WALK_PRIMES, 0, 1, 64, 1, limit, &mut found);
    found.sort_unstable();
    // keep only record-breakers by divisor count
    let mut records = Vec::new();
    let mut best = 0u64;
    for (value, divisors) in found {
        if divisors > best {
            best = divisors;
            records.push((value, divisors));
        }
    }
    records
}

fn walk_hcn(
    primes: &[u64],
    index: usize,
    value: u64,
    max_exponent: u32,
    divisors: u64,
    limit: u64,
    out: &mut Vec<(u64, u64)>,
) {
    // Records every non-increasing exponent vector, not just the record
    // breakers; the caller filters.
    if index >= primes.len() {
        return;
    }
    let mut v = value;
    for exponent in 1..=max_exponent {
        match v.checked_mul(primes[index]) {
            Some(next) if next <= limit => v = next,
            _ => break,
        }
        let next_divisors = divisors * (u64::from(exponent) + 1);
        out.push((v, next_divisors));
        walk_hcn(primes, index + 1, v, exponent, next_divisors, limit, out);
    }
}

/// Number of divisors of `n`, by trial division. Exact, and cheap at these
/// magnitudes.
fn divisor_count(mut n: u64) -> u64 {
    let mut count = 1u64;
    let mut p = 2u64;
    while p * p <= n {
        if n % p == 0 {
            let mut e = 0u64;
            while n % p == 0 {
                n /= p;
                e += 1;
            }
            count *= e + 1;
        }
        p += if p == 2 { 1 } else { 2 };
    }
    if n > 1 {
        count *= 2;
    }
    count
}

fn gcd(a: u64, b: u64) -> u64 {
    if b == 0 { a } else { gcd(b, a % b) }
}

fn join_exponents(primes: &[u64]) -> String {
    primes
        .iter()
        .map(u64::to_string)
        .collect::<Vec<_>>()
        .join("·")
}

// ---------------------------------------------------------------------------
// feasibility
// ---------------------------------------------------------------------------

/// Field width, and whether the exact-integer decode path fits a machine word.
///
/// Decode without division: a value is `(D + m)/D`, so the numerator is
/// `D + m < 2D`. No reciprocal precision question arises.
fn feasibility(bits: u32, d: u64) -> (bool, bool, bool) {
    let field_ok = d.checked_sub(1).is_some_and(|v| v < (1u64 << bits));
    let scratch = d.saturating_mul(2).saturating_sub(1);
    (field_ok, scratch < (1u64 << 32), scratch <= u64::MAX)
}

// ---------------------------------------------------------------------------
// report
// ---------------------------------------------------------------------------

fn examine(
    bits: u32,
    primes: &[u64],
    shares: &BTreeMap<u64, f64>,
    integer_mode: bool,
    required: &[u64],
) {
    // `D = 2^bits` is representable: m ranges over 0..2^bits-1, which is exactly
    // `bits` bits. An earlier version used `2^bits - 1` and silently excluded the
    // maximum, which is the finest step a width can reach.
    let limit: u64 = if bits >= 64 { u64::MAX } else { 1u64 << bits };
    let mode = if integer_mode {
        "integer (D must be even to cover /2)"
    } else {
        "float (exponent supplies /2 free)"
    };

    println!("{}", "=".repeat(96));
    println!(
        "mantissa bits = {bits}    D <= {limit}    code space = {}",
        1u128 << bits.min(127)
    );
    println!("mode: {mode}");
    println!(
        "prime weighting: Zipf, share(p) ~ 1/(p-1), over {} primes below {}",
        primes.len(),
        primes.last().copied().unwrap_or(0) + 1
    );
    println!("{}", "=".repeat(96));

    println!("\n-- prime weights --");
    println!("{:>4} {:>8} {:>11}", "p", "share", "cumulative");
    let mut cumulative = 0.0;
    for &p in primes {
        cumulative += shares[&p];
        if p <= 23 || p == 97 || p == primes[primes.len() - 1] {
            println!(
                "{p:>4} {:>7.3}% {:>10.2}%",
                shares[&p] * 100.0,
                cumulative * 100.0
            );
        }
    }
    println!(
        "    (dyadic 2 = {:.2}% of mass {})",
        shares[&2] * 100.0,
        if integer_mode {
            "needs D even"
        } else {
            "free in float mode"
        }
    );

    let mut rows: Vec<Candidate> = Vec::new();
    for (d, label) in candidates(limit, primes, shares, integer_mode) {
        let (total_share, odd_share) = coverageExtent(d, shares, integer_mode);
        rows.push(Candidate {
            d,
            label,
            odd_share,
            total_share,
            primes: covered_primes(d, primes),
            divisors: divisor_count(d),
            odd_divisors: divisor_count(oddInteger_part(d)),
        });
    }

    // Pareto on (step, odd coverage). Larger D dominates on step, so the
    // frontier is where odd coverage strictly improves as D shrinks.
    rows.sort_by_key(|candidate| candidate.d);
    let mut frontier: Vec<&Candidate> = Vec::new();
    let mut best = -1.0f64;
    for candidate in rows.iter().rev() {
        if candidate.odd_share > best + 1e-12 {
            frontier.push(candidate);
            best = candidate.odd_share;
        }
    }
    frontier.reverse();

    let step_ceiling = 1.0 / (2.0 * rows.iter().map(|c| c.d).max().unwrap_or(1) as f64);

    println!("\n-- Pareto frontier: odd-prime coverage vs step --");
    println!(
        "   (total% includes the ~{}% dyadic share every float base gets free)",
        (shares[&2] * 100.0).round()
    );
    println!(
        "{:>12} {:>11} {:>6} {:>7} {:>8} {:>9} {:>5} {:>5}  {:<22} {}",
        "D",
        "half-step",
        "odd%",
        "total%",
        "vs max",
        "pts/1%",
        "divs",
        "oddD",
        "exact primes",
        "construction"
    );
    // Marginal value of each rung relative to the next-finer one. The finest
    // rung has none. This column is the one that matters: the frontier always
    // extends past the useful knee, and the last rung is invariably the worst
    // value, so a reader who takes "max exactness" is taking the bad end.
    for (position, candidate) in frontier.iter().enumerate() {
        let exact = candidate
            .primes
            .iter()
            .map(|(p, e)| {
                if *e > 1 {
                    format!("{p}^{e}")
                } else {
                    p.to_string()
                }
            })
            .collect::<Vec<_>>()
            .join(",");
        let value = if let Some(finer) = frontier.get(position + 1) {
            marginal_value(finer, candidate)
        } else {
            f64::NAN
        };
        let value_text = if value.is_nan() {
            "—".to_owned()
        } else if !value.is_finite() || value.abs() >= 10_000.0 {
            "free".to_owned()
        } else {
            format!("{value:+.1}")
        };
        println!(
            "{:>12} {:>11.3e} {:>5.1}% {:>6.1}% {:>7.3}x {:>9} {:>5} {:>5}  {:<22} {}",
            candidate.d,
            1.0 / (2.0 * candidate.d as f64),
            candidate.odd_share * 100.0,
            candidate.total_share * 100.0,
            (1.0 / (2.0 * candidate.d as f64)) / step_ceiling,
            value_text,
            candidate.divisors,
            candidate.odd_divisors,
            truncate(&exact, 22),
            candidate.label
        );
    }

    // Adjacent diffs. A summed coverage number hides what changed: two bases
    // can be near-identical in total while covering different primes. Each
    // line reads FINER -> COARSER.
    if frontier.len() >= 2 {
        println!("\n-- adjacent differences: what each step actually buys --");
        println!("   Reads FINER -> COARSER: step given up, exactness gained.");
        println!("   A new prime contributes its whole share; a deeper power of an");
        println!("   already-covered prime contributes only the p^-e tail.");
        // `frontier` is ascending by D, i.e. DESCENDING by coverage, so a
        // window reads coarse -> fine. Reverse the pair to present the natural
        // direction: finer -> coarser, showing what step buys what exactness.
        for pair in frontier.windows(2) {
            let (coarse, fine) = (pair[0], pair[1]);
            let step_cost =
                ((1.0 / (2.0 * coarse.d as f64)) / (1.0 / (2.0 * fine.d as f64)) - 1.0) * 100.0;
            let gain = (coarse.odd_share - fine.odd_share) * 100.0;
            println!("\n  D={} -> D={}", fine.d, coarse.d);
            println!("    step:  {step_cost:+.4}% coarser");
            println!("    cov:   {gain:+.3} points (odd-prime)");
            println!(
                "    gains: {}",
                describe_delta(shares, &fine.primes, &coarse.primes)
            );
            println!(
                "    loses: {}",
                describe_delta(shares, &coarse.primes, &fine.primes)
            );
            if step_cost.abs() > 1e-4 {
                println!("    value: {:+.2} points per 1% step", gain / step_cost);
            } else {
                println!("    value: step unchanged");
            }
        }
    }

    // Report three labelled points and stop there. There is no single right
    // answer: the frontier's coarse end always maximises exactness and always
    // has the worst marginal value, while its fine end has no divisor
    // structure at all. Naming all three, with the cost of each, is more
    // useful than picking one and hiding why.
    if frontier.len() >= 2 {
        let finest = frontier.last().expect("non-empty");
        let coarsest = frontier.first().expect("non-empty");
        let cost =
            |to: &Candidate| (1.0 / (2.0 * to.d as f64)) / (1.0 / (2.0 * finest.d as f64)) - 1.0;

        // The knee: the last rung reached while the trade is still worth making.
        // Value is coverage points per 1% of step; a rung at or above 1.0 is
        // "a point of exactness for a percent of resolution". Below that the
        // frontier is extending past usefulness, which is exactly what its
        // coarse end always does.
        let mut knee = *finest;
        for pair in frontier.windows(2).rev() {
            let (coarse, fine) = (pair[0], pair[1]);
            if worth_taking(fine, coarse) {
                knee = coarse;
            } else {
                break;
            }
        }

        println!("\n-- three labelled points --");
        println!(
            "  max exactness: D={:<14} {:.2}% odd, {:.2}% step cost, {:+.2} pts/1% — \
             the worst trade on the frontier",
            coarsest.d,
            coarsest.odd_share * 100.0,
            cost(coarsest) * 100.0,
            marginal_value(frontier.get(1).expect("has a neighbour"), coarsest)
        );
        println!(
            "  knee:          D={:<14} {:.2}% odd, {:.2}% step cost",
            knee.d,
            knee.odd_share * 100.0,
            cost(&knee) * 100.0
        );
        println!(
            "  finest step:   D={:<14} {:.2}% odd (the ceiling at this width)",
            finest.d,
            finest.odd_share * 100.0
        );
        if knee.d != coarsest.d {
            println!(
                "  Rejected above the knee: {} extra points for {:.1}% more step — \
                 not worth the resolution.",
                format!("{:.2}", (coarsest.odd_share - knee.odd_share) * 100.0),
                (cost(coarsest) - cost(&knee)) * 100.0
            );
        }
        println!("  At very low widths the step is already useless (1e-2 and coarser),");
        println!("  so take max exactness there; the knee rule assumes resolution has value.");
    } else if let Some(only) = frontier.first() {
        println!("\n-- single candidate --");
        println!(
            "  D={} ({:.2}% odd coverage)",
            only.d,
            only.odd_share * 100.0
        );
    }

    println!("\n-- feasibility --");
    for candidate in &frontier {
        let (field_ok, u32_ok, u64_ok) = feasibility(bits, candidate.d);
        println!(
            "  D={:>12}  field:{}  scratch u32:{} u64:{}",
            candidate.d,
            if field_ok { "ok" } else { "OVERFLOW" },
            if u32_ok { "ok" } else { "NO" },
            if u64_ok { "ok" } else { "NO" }
        );
    }

    if !required.is_empty() {
        println!("\n-- explicit denominator requirement --");
        println!("  required exactly: {required:?}");
        match frontier
            .iter()
            .rev()
            .find(|candidate| required.iter().all(|q| candidate.d % oddInteger_part(*q) == 0))
        {
            Some(candidate) => println!(
                "  -> D={} ({}), {:.3}% odd coverage, finest that satisfies it",
                candidate.d,
                candidate.label,
                candidate.odd_share * 100.0
            ),
            None => println!("  -> no candidate satisfies the requirement"),
        }
    }

    println!("\n-- caveat --");
    println!("  The Zipf weighting is over INTEGER prime factorisations (Satz 2024).");
    println!("  It is a prior for 'which denominators occur in nature', not a");
    println!("  measurement of trained tensor values. Verify against real tensors");
    println!("  before treating the coverage column as predictive.\n");
}

/// Describe what `dest` covers that `src` does not, valued as the delta.
///
/// A prime absent from `src` contributes its whole share ("new"); a higher power
/// of an already-covered prime contributes only the `p^-e` tail ("deeper").
/// Coverage points gained per 1% of step size, moving `fine` -> `coarse`.
///
/// This is the number that decides whether a rung is worth taking. The frontier
/// always extends past the useful knee, and the final rung is always the worst
/// value, so "maximum exactness" is the wrong thing to select by default.
fn marginal_value(fine: &Candidate, coarse: &Candidate) -> f64 {
    let step_cost = ((1.0 / (2.0 * coarse.d as f64)) / (1.0 / (2.0 * fine.d as f64)) - 1.0) * 100.0;
    let gain = (coarse.odd_share - fine.odd_share) * 100.0;
    if step_cost.abs() < 1e-9 {
        f64::INFINITY
    } else {
        gain / step_cost
    }
}

/// Whether moving `fine` -> `coarse` is a fair trade: the **relative**
/// improvement in exactness must at least match the **relative** loss of
/// resolution. A one-for-one rule, so the threshold is not an invented
/// constant: gain a percent of exactness for a percent of step, or don't.
///
/// Relative rather than absolute because both quantities are ratios, so the
/// rule applies unchanged at 3 mantissa bits and at 52. It handles the two
/// regimes correctly, in opposite directions:
///
/// - at 3 bits, `D = 7 -> 6` gains 133% coverage for 17% step. Accepted,
///   because tripling the number of exact denominators is worth losing a sixth
///   of a resolution that is already useless (`1e-1`).
/// - at 25 bits, `33,513,480 -> 32,432,400` gains 2.0% coverage for 3.3% step.
///   Rejected, because paying more resolution than you gain exactness is a loss
///   even when both numbers are small.
fn worth_taking(fine: &Candidate, coarse: &Candidate) -> bool {
    if fine.odd_share <= 0.0 {
        return true;
    }
    let relative_gain = (coarse.odd_share / fine.odd_share - 1.0) * 100.0;
    let relative_cost = (fine.d as f64 / coarse.d as f64 - 1.0) * 100.0;
    relative_gain >= relative_cost
}

fn describe_delta(
    shares: &BTreeMap<u64, f64>,
    src: &BTreeMap<u64, u32>,
    dest: &BTreeMap<u64, u32>,
) -> String {
    let mut parts: Vec<(f64, String)> = Vec::new();
    for (&p, &e) in dest {
        let previous = src.get(&p).copied().unwrap_or(0);
        if e > previous {
            let share = shares[&p];
            let delta =
                share * ((p as f64).powi(-(previous as i32)) - (p as f64).powi(-(e as i32)));
            let label = if previous == 0 {
                format!("{p} {:.3}% new", delta * 100.0)
            } else {
                format!("{p}^{e} {:.3}% deeper", delta * 100.0)
            };
            parts.push((delta, label));
        }
    }
    if parts.is_empty() {
        return "none".to_owned();
    }
    parts.sort_by(|a, b| b.0.total_cmp(&a.0));
    parts
        .into_iter()
        .map(|(_, label)| label)
        .collect::<Vec<_>>()
        .join(", ")
}

fn truncate(text: &str, width: usize) -> String {
    if text.len() <= width {
        text.to_owned()
    } else {
        text[..width].to_owned()
    }
}
