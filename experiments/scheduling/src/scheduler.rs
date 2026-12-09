//! The caller-side scheduling policy. The engine answers exact, stateless
//! queries; everything here (what is committed, where an edit may start, which
//! cached windows survive it) is the caller's own rule.

use crate::engine;
use crate::model::{Def, Event, Map};
use crate::oracle::Rat;
use timetravel_contract::{Assign, Position};

/// One cached lookahead window and what it holds.
pub struct Cached {
    pub first: i128,
    pub end: i128,
    pub positions: Vec<Position>,
    pub committed: bool,
}

/// How many entry-point calls the schedule has made.
#[derive(Default, Clone, Copy)]
pub struct Calls {
    pub window: usize,
    pub resolve: usize,
}

/// Where an edit takes effect: the first bar start at or after the horizon.
pub struct EditPoint {
    pub bar: i64,
    pub at: Event,
}

/// What an applied edit did to the cache, by window index.
pub struct EditOutcome {
    pub committed: Vec<usize>,
    pub retained: Vec<usize>,
    pub replaced: Vec<usize>,
}

pub struct Schedule {
    pub map: Map,
    pub assign: Assign,
    pub divisions: Vec<u64>,
    pub windows: Vec<Cached>,
    pub calls: Calls,
}

/// The first bars the edit-point search looks at, in one `resolve` call.
const SEARCH_BARS: i64 = 100;

impl Schedule {
    /// Query every window of `bounds` (adjacent `[first, end)` pairs) once.
    pub fn build(
        map: Map,
        bounds: &[(i128, i128)],
        divisions: &[u64],
        assign: Assign,
    ) -> Result<Schedule, String> {
        let mut schedule = Schedule {
            map,
            assign,
            divisions: divisions.to_vec(),
            windows: Vec::new(),
            calls: Calls::default(),
        };
        for (first, end) in bounds {
            let cached = schedule.query(&schedule.map, *first, *end)?;
            schedule.windows.push(cached);
            schedule.calls.window += 1;
        }
        Ok(schedule)
    }

    fn query(&self, map: &Map, first: i128, end: i128) -> Result<Cached, String> {
        let result = engine::window(map, first, end, &self.divisions, self.assign)?;
        Ok(Cached {
            first,
            end,
            positions: result.positions,
            committed: false,
        })
    }

    /// Mark every window that ends at or before `horizon` as handed over. The
    /// horizon must be a window boundary.
    pub fn commit(&mut self, horizon: i128) -> Result<(), String> {
        if !self.windows.iter().any(|w| w.end == horizon) {
            return Err(format!("horizon {horizon} is not a window boundary"));
        }
        for window in &mut self.windows {
            window.committed = window.end <= horizon;
        }
        Ok(())
    }

    pub fn horizon(&self) -> Option<i128> {
        self.windows
            .iter()
            .filter(|w| w.committed)
            .map(|w| w.end)
            .max()
    }

    /// The edit rule: the first bar (from bar 2, the first a change may name)
    /// whose start is at or after the horizon.
    pub fn edit_point(&mut self, horizon: i128) -> Result<EditPoint, String> {
        let bars: Vec<i64> = (2..=SEARCH_BARS).collect();
        let result = engine::resolve_bar_starts(&self.map, &bars)?;
        self.calls.resolve += 1;
        for (bar, position) in bars.iter().zip(&result.points) {
            let at = engine::event(position)?;
            if at.time() >= Rat::int(horizon) {
                return Ok(EditPoint { bar: *bar, at });
            }
        }
        Err(format!(
            "no bar start at or after {horizon} in bars 2..={SEARCH_BARS}"
        ))
    }

    /// Change the timeline from `bar` on. Committed windows are never touched,
    /// and the edit must start at or after the horizon. A window ending at or
    /// before the edit bar's start frame cannot hold a tick that moves, so it is
    /// kept; every other uncommitted window is queried again on the new map.
    pub fn apply_edit(&mut self, bar: i64, def: Def) -> Result<EditOutcome, String> {
        let horizon = self.horizon().ok_or("nothing is committed yet")?;
        let start = engine::resolve_bar_starts(&self.map, &[bar])?;
        self.calls.resolve += 1;
        let at = engine::event(&start.points[0])?;
        if at.time() < Rat::int(horizon) {
            return Err(format!(
                "refused by the scheduler: bar {bar} starts at frame {} before the committed horizon {horizon}",
                at.frame
            ));
        }
        let new_map = self.map.with_change(bar, def);
        let (mut committed, mut retained, mut replaced) = (Vec::new(), Vec::new(), Vec::new());
        for index in 0..self.windows.len() {
            let (first, end) = (self.windows[index].first, self.windows[index].end);
            if self.windows[index].committed {
                committed.push(index);
            } else if end <= at.frame {
                retained.push(index);
            } else {
                let fresh = self.query(&new_map, first, end)?;
                self.calls.window += 1;
                self.windows[index] = fresh;
                replaced.push(index);
            }
        }
        self.map = new_map;
        Ok(EditOutcome {
            committed,
            retained,
            replaced,
        })
    }

    /// Every cached position, window by window.
    pub fn positions(&self) -> Vec<Position> {
        self.windows
            .iter()
            .flat_map(|w| w.positions.iter().cloned())
            .collect()
    }
}
