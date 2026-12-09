//! The caller's own description of a timeline, shared by the engine adapter and
//! the independent oracle.

use crate::oracle::Rat;

/// One timeline definition: a tempo (quarter notes a minute, as text), a meter and
/// its beat grouping.
#[derive(Clone, Debug)]
pub struct Def {
    pub tempo: String,
    pub num: u64,
    pub den: u64,
    pub grouping: Vec<u64>,
}

impl Def {
    pub fn new(tempo: &str, num: u64, den: u64, grouping: &[u64]) -> Def {
        Def {
            tempo: tempo.to_string(),
            num,
            den,
            grouping: grouping.to_vec(),
        }
    }
}

/// A timeline: the definition that holds from bar 1 (and through the pre-roll),
/// and the changes from bar 2 on, in ascending bars.
#[derive(Clone, Debug)]
pub struct Map {
    pub sample_rate: u64,
    pub top: Def,
    pub changes: Vec<(i64, Def)>,
}

impl Map {
    pub fn new(sample_rate: u64, top: Def) -> Map {
        Map {
            sample_rate,
            top,
            changes: Vec::new(),
        }
    }

    /// The map with one more change, or with the change at that bar replaced.
    pub fn with_change(&self, bar: i64, def: Def) -> Map {
        let mut next = self.clone();
        next.changes.retain(|(at, _)| *at != bar);
        next.changes.push((bar, def));
        next.changes.sort_by_key(|(at, _)| *at);
        next
    }

    /// The definition in force at a bar.
    pub fn def_at(&self, bar: i64) -> &Def {
        self.changes
            .iter()
            .rev()
            .find(|(at, _)| *at <= bar)
            .map_or(&self.top, |(_, def)| def)
    }
}

/// A tick of a window result: a beat-span start (fraction 0) at an exact time.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Event {
    pub bar: i64,
    pub span: u64,
    pub frame: i128,
    pub rem: Rat,
}

impl Event {
    /// The exact time, in frames.
    pub fn time(&self) -> Rat {
        Rat::int(self.frame).add(self.rem)
    }
}
