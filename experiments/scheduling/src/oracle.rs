//! An independent expectation: the same timeline worked out with a few lines of
//! exact rational arithmetic, sharing no code with the engine.

use crate::model::{Event, Map};
use std::cmp::Ordering;
use std::collections::BTreeMap;
use timetravel_contract::Assign;

/// An exact rational number in lowest terms with a positive denominator.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Rat {
    n: i128,
    d: i128,
}

fn gcd(a: i128, b: i128) -> i128 {
    let (mut a, mut b) = (a.abs(), b.abs());
    while b != 0 {
        (a, b) = (b, a % b);
    }
    a
}

impl Rat {
    pub fn new(n: i128, d: i128) -> Rat {
        assert!(d != 0, "zero denominator");
        let g = gcd(n, d).max(1);
        let sign = if d < 0 { -1 } else { 1 };
        Rat {
            n: sign * n / g,
            d: sign * d / g,
        }
    }

    pub fn int(n: i128) -> Rat {
        Rat { n, d: 1 }
    }

    pub fn add(self, o: Rat) -> Rat {
        Rat::new(self.n * o.d + o.n * self.d, self.d * o.d)
    }

    pub fn sub(self, o: Rat) -> Rat {
        Rat::new(self.n * o.d - o.n * self.d, self.d * o.d)
    }

    pub fn mul(self, o: Rat) -> Rat {
        Rat::new(self.n * o.n, self.d * o.d)
    }

    pub fn div(self, o: Rat) -> Rat {
        Rat::new(self.n * o.d, self.d * o.n)
    }

    pub fn floor(self) -> i128 {
        self.n.div_euclid(self.d)
    }

    pub fn numer(self) -> i128 {
        self.n
    }

    pub fn denom(self) -> i128 {
        self.d
    }

    /// Frames as seconds at a sample rate, for display only.
    pub fn seconds(self, sample_rate: u64) -> f64 {
        self.n as f64 / self.d as f64 / sample_rate as f64
    }
}

impl PartialOrd for Rat {
    fn partial_cmp(&self, other: &Rat) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl Ord for Rat {
    fn cmp(&self, other: &Rat) -> Ordering {
        (self.n * other.d).cmp(&(other.n * self.d))
    }
}

/// The tempo text (digits with an optional decimal point) as an exact rational.
fn parse_tempo(text: &str) -> Rat {
    match text.split_once('.') {
        None => Rat::int(text.parse().expect("tempo digits")),
        Some((whole, part)) => {
            let scale = 10_i128.pow(part.len() as u32);
            let all: i128 = format!("{whole}{part}").parse().expect("tempo digits");
            Rat::new(all, scale)
        }
    }
}

/// Frames in a whole note: 4 quarters of 60 / tempo seconds each.
fn whole_note_frames(map: &Map, tempo: &str) -> Rat {
    Rat::int(240 * map.sample_rate as i128).div(parse_tempo(tempo))
}

/// The start of every bar from `lo` to `hi + 1`.
fn bar_starts(map: &Map, lo: i64, hi: i64) -> BTreeMap<i64, Rat> {
    let length = |bar: i64| {
        let def = map.def_at(bar);
        whole_note_frames(map, &def.tempo).mul(Rat::new(def.num as i128, def.den as i128))
    };
    let mut starts = BTreeMap::new();
    starts.insert(1, Rat::int(0));
    for bar in 1..=hi {
        let next = starts[&bar].add(length(bar));
        starts.insert(bar + 1, next);
    }
    // The pre-roll repeats the definition that holds at bar 1.
    for bar in (lo..=0).rev() {
        let previous = starts[&(bar + 1)].sub(length(bar));
        starts.insert(bar, previous);
    }
    starts
}

/// Every beat-span start from bar `lo` to bar `hi`, in order.
pub fn ticks(map: &Map, lo: i64, hi: i64) -> Vec<Event> {
    let starts = bar_starts(map, lo, hi);
    let mut out = Vec::new();
    for bar in lo..=hi {
        let def = map.def_at(bar);
        let whole = whole_note_frames(map, &def.tempo);
        let mut at = starts[&bar];
        for (index, group) in def.grouping.iter().enumerate() {
            out.push(Event {
                bar,
                span: index as u64 + 1,
                frame: at.floor(),
                rem: at.sub(Rat::int(at.floor())),
            });
            at = at.add(whole.mul(Rat::new(*group as i128, def.den as i128)));
        }
    }
    out
}

/// The start of a bar, exactly.
pub fn bar_start(map: &Map, bar: i64) -> Rat {
    bar_starts(map, bar.min(0), bar.max(1))[&bar]
}

/// The ticks a window `[first, end)` holds under the assignment rule.
pub fn window(map: &Map, first: i128, end: i128, assign: Assign) -> Vec<Event> {
    ticks(map, -3, 40)
        .into_iter()
        .filter(|event| {
            let time = event.time();
            let key = match assign {
                Assign::Time => time.floor(),
                // An exact half goes to the later frame.
                Assign::NearestFrame => time.add(Rat::new(1, 2)).floor(),
            };
            first <= key && key < end
        })
        .collect()
}
