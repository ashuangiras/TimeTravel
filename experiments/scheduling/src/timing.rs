//! Native timing of the entry points. Informational only: nothing here decides a
//! pass or a fail.

use std::time::Instant;

pub struct Stats {
    pub calls: usize,
    pub min: f64,
    pub p50: f64,
    pub p95: f64,
    pub p99: f64,
    pub max: f64,
}

/// Time `calls` runs of `f` after `warmup` untimed runs; `f` gets the call index
/// so a caller can cycle through inputs. Times are in milliseconds.
pub fn measure(warmup: usize, calls: usize, mut f: impl FnMut(usize)) -> Stats {
    for i in 0..warmup {
        f(i);
    }
    let mut times = Vec::with_capacity(calls);
    for i in 0..calls {
        let started = Instant::now();
        f(i);
        times.push(started.elapsed().as_secs_f64() * 1000.0);
    }
    times.sort_by(|a, b| a.total_cmp(b));
    let at = |p: f64| times[((times.len() - 1) as f64 * p).round() as usize];
    Stats {
        calls,
        min: times[0],
        p50: at(0.50),
        p95: at(0.95),
        p99: at(0.99),
        max: times[times.len() - 1],
    }
}

pub fn print_header() {
    println!(
        "  {:<46} {:>6} {:>8} {:>8} {:>8} {:>8} {:>8}",
        "case", "calls", "min ms", "p50 ms", "p95 ms", "p99 ms", "max ms"
    );
}

pub fn print_row(label: &str, s: &Stats) {
    println!(
        "  {:<46} {:>6} {:>8.4} {:>8.4} {:>8.4} {:>8.4} {:>8.4}",
        label, s.calls, s.min, s.p50, s.p95, s.p99, s.max
    );
}
