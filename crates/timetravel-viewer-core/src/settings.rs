//! `SettingsDraft`: what is typed into the settings bar, and the one request
//! it builds (BR7.1, BR7.2; FD S1 to S3b).
//!
//! Only Start bar, Bars to show and Sample rate are checked here, in the order
//! of the settings bar. Each is read by one fixed spelling rule: after leading
//! and trailing spaces are removed, one or more ASCII digits and nothing else.
//! Digits of any length are kept as an exact whole-number token and never
//! narrowed. Start bar is then 1 to 1,000,000 and Bars to show 1 to 1,000, and
//! the whole range stays at or below bar 1,000,000 (a viewer limit, S3b); the
//! Sample rate's value is the engine's to judge. Everything else (the tempo,
//! the note, the meter, the grouping, the values) is sent as typed and judged
//! by the engine (the tempo text is not even trimmed).

use timetravel_contract::{ContractVersion, GridRequest, Meter, Tempo, WholeNumber};

use crate::grid::ROW_DIVISIONS;

/// One choice of the Counts control.
#[derive(Debug, PartialEq, Eq)]
pub struct CountsOption {
    /// The stable id used by the page (`quarter`).
    pub id: &'static str,
    /// The text shown to the person.
    pub label: &'static str,
    /// The contract's counted-note name.
    pub note: &'static str,
    /// Whether the counted note is dotted.
    pub dotted: bool,
}

/// One choice of the Meter control.
#[derive(Debug, PartialEq, Eq)]
pub struct MeterOption {
    /// The stable id, written as the meter (`4/4`).
    pub id: &'static str,
    /// The numerator.
    pub numerator: u64,
    /// The denominator.
    pub denominator: u64,
}

/// One choice of the Grouping control.
#[derive(Debug, PartialEq, Eq)]
pub struct GroupingOption {
    /// The stable id, written as the grouping (`1+1+1+1`).
    pub id: &'static str,
    /// The group lengths, in notes of the meter's denominator.
    pub parts: &'static [u64],
}

/// The Counts choices. In U1 only the first leads to a grid; the others show
/// the engine's `not-yet-supported` answer (BR7.2).
pub const COUNTS_OPTIONS: [CountsOption; 3] = [
    CountsOption {
        id: "quarter",
        label: "quarter note",
        note: "quarter",
        dotted: false,
    },
    CountsOption {
        id: "dotted-quarter",
        label: "dotted quarter",
        note: "quarter",
        dotted: true,
    },
    CountsOption {
        id: "eighth",
        label: "eighth",
        note: "eighth",
        dotted: false,
    },
];

/// The Meter choices.
pub const METER_OPTIONS: [MeterOption; 4] = [
    MeterOption {
        id: "4/4",
        numerator: 4,
        denominator: 4,
    },
    MeterOption {
        id: "3/4",
        numerator: 3,
        denominator: 4,
    },
    MeterOption {
        id: "6/8",
        numerator: 6,
        denominator: 8,
    },
    MeterOption {
        id: "7/8",
        numerator: 7,
        denominator: 8,
    },
];

/// The Grouping choices.
pub const GROUPING_OPTIONS: [GroupingOption; 4] = [
    GroupingOption {
        id: "1+1+1+1",
        parts: &[1, 1, 1, 1],
    },
    GroupingOption {
        id: "2+2",
        parts: &[2, 2],
    },
    GroupingOption {
        id: "3+3",
        parts: &[3, 3],
    },
    GroupingOption {
        id: "2+2+3",
        parts: &[2, 2, 3],
    },
];

/// A whole-number field of the settings bar.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SettingsField {
    /// Frames a second.
    SampleRate,
    /// The first bar of the range.
    StartBar,
    /// The number of bars.
    BarsToShow,
}

impl SettingsField {
    /// The field's label in the settings bar.
    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            Self::SampleRate => "Sample rate",
            Self::StartBar => "Start bar",
            Self::BarsToShow => "Bars to show",
        }
    }
}

/// The largest Start bar (the contract's limit).
const MAX_START_BAR: u64 = 1_000_000;

/// The largest Bars to show (N = 1,001; FD S3).
const MAX_BARS_TO_SHOW: u64 = 1_000;

/// Which rule a field broke (FD S2, S3, S3b), which picks the message.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum SettingsRule {
    /// Not digits (every field), or 0 (Start bar and Bars to show).
    NotAWholeNumber,
    /// More than the field's largest value.
    TooLarge,
    /// S3b: the range would end above bar 1,000,000.
    PastLastBar,
}

/// A whole-number field that cannot be read: no request is made.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SettingsProblem {
    field: SettingsField,
    rule: SettingsRule,
}

impl SettingsProblem {
    /// The field that failed: where focus goes (S1).
    #[must_use]
    pub const fn field(&self) -> SettingsField {
        self.field
    }

    /// The plain-language line, naming the field and the rule (BR7.2, S2, S3,
    /// S3b). It never repeats what was typed.
    #[must_use]
    pub fn text(&self) -> String {
        match (self.field, self.rule) {
            (SettingsField::StartBar, SettingsRule::TooLarge) => {
                "Start bar can be at most 1,000,000.".to_owned()
            }
            (SettingsField::BarsToShow, SettingsRule::TooLarge) => {
                "Bars to show can be at most 1,000.".to_owned()
            }
            (
                SettingsField::StartBar | SettingsField::BarsToShow,
                SettingsRule::NotAWholeNumber,
            ) => {
                format!("{} needs a whole number of 1 or more.", self.field.label())
            }
            (_, SettingsRule::PastLastBar) => {
                "This viewer shows bars up to 1,000,000. Lower Bars to show or Start bar."
                    .to_owned()
            }
            (SettingsField::SampleRate, _) => format!(
                "Settings problem. {} must be a whole number, written with digits only.",
                self.field.label()
            ),
        }
    }
}

/// What is typed into the settings bar.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SettingsDraft {
    /// The tempo text, as typed.
    pub tempo: String,
    counts: &'static CountsOption,
    meter: &'static MeterOption,
    grouping: &'static GroupingOption,
    /// Frames a second, as typed.
    pub sample_rate: String,
    /// The first bar, as typed.
    pub start_bar: String,
    /// The number of bars, as typed.
    pub bars_to_show: String,
}

impl Default for SettingsDraft {
    /// The pre-filled values the viewer opens with (BR7.1).
    fn default() -> Self {
        Self {
            tempo: "120".to_owned(),
            counts: &COUNTS_OPTIONS[0],
            meter: &METER_OPTIONS[0],
            grouping: &GROUPING_OPTIONS[0],
            sample_rate: "48000".to_owned(),
            start_bar: "1".to_owned(),
            bars_to_show: "2".to_owned(),
        }
    }
}

/// Reads a whole-number field: leading and trailing spaces are removed, then
/// one or more ASCII digits and nothing else. Leading zeros are dropped by
/// [`WholeNumber`] (`01` is sent as 1); any length is kept exactly.
fn read_whole_number(text: &str) -> Option<WholeNumber> {
    let digits = text.trim_matches(' ');
    if digits.is_empty() || !digits.bytes().all(|byte| byte.is_ascii_digit()) {
        return None;
    }
    WholeNumber::parse(digits)
}

impl SettingsDraft {
    /// The chosen Counts option.
    #[must_use]
    pub const fn counts(&self) -> &'static CountsOption {
        self.counts
    }

    /// The chosen Meter option.
    #[must_use]
    pub const fn meter(&self) -> &'static MeterOption {
        self.meter
    }

    /// The chosen Grouping option.
    #[must_use]
    pub const fn grouping(&self) -> &'static GroupingOption {
        self.grouping
    }

    /// Chooses a Counts option by id; `false` (and no change) for an unknown id.
    pub fn set_counts(&mut self, id: &str) -> bool {
        COUNTS_OPTIONS
            .iter()
            .find(|option| option.id == id)
            .map(|option| self.counts = option)
            .is_some()
    }

    /// Chooses a Meter option by id; `false` (and no change) for an unknown id.
    pub fn set_meter(&mut self, id: &str) -> bool {
        METER_OPTIONS
            .iter()
            .find(|option| option.id == id)
            .map(|option| self.meter = option)
            .is_some()
    }

    /// Chooses a Grouping option by id; `false` (and no change) for an unknown id.
    pub fn set_grouping(&mut self, id: &str) -> bool {
        GROUPING_OPTIONS
            .iter()
            .find(|option| option.id == id)
            .map(|option| self.grouping = option)
            .is_some()
    }

    /// Builds the request for Update grid with the given rows (U1, R1): the
    /// checks S1 to S3b in the order of the settings bar, and the divisions are
    /// `rows` in the order given.
    ///
    /// # Errors
    /// The first [`SettingsProblem`] in the order of the settings bar.
    pub fn build_request_for(&self, rows: &[u64]) -> Result<GridRequest, SettingsProblem> {
        let read = |text: &str, field| {
            read_whole_number(text).ok_or(SettingsProblem {
                field,
                rule: SettingsRule::NotAWholeNumber,
            })
        };
        let sample_rate = read(&self.sample_rate, SettingsField::SampleRate)?;
        let start_bar = read(&self.start_bar, SettingsField::StartBar)?;
        let start = checked_range(&start_bar, SettingsField::StartBar, MAX_START_BAR)?;
        let bar_count = read(&self.bars_to_show, SettingsField::BarsToShow)?;
        let count = checked_range(&bar_count, SettingsField::BarsToShow, MAX_BARS_TO_SHOW)?;
        // S3b: the whole range stays at or below bar 1,000,000. Both values are
        // within their limits here, so the sum cannot overflow.
        if start + count - 1 > MAX_START_BAR {
            return Err(SettingsProblem {
                field: SettingsField::BarsToShow,
                rule: SettingsRule::PastLastBar,
            });
        }
        Ok(GridRequest {
            version: ContractVersion::current(),
            tempo: Tempo {
                value: self.tempo.clone(),
                note: self.counts.note.to_owned(),
                dotted: self.counts.dotted,
            },
            meter: Meter {
                numerator: WholeNumber::from(self.meter.numerator),
                denominator: WholeNumber::from(self.meter.denominator),
            },
            beat_grouping: self
                .grouping
                .parts
                .iter()
                .copied()
                .map(WholeNumber::from)
                .collect(),
            sample_rate,
            changes: Vec::new(),
            start_bar,
            bar_count,
            divisions: rows.iter().copied().map(WholeNumber::from).collect(),
            frame_rounding: None,
        })
    }

    /// Builds the one request for Update grid with the five rows the viewer
    /// opens with, or names the first invalid field in the order of the
    /// settings bar (BR7.2).
    ///
    /// # Errors
    /// A [`SettingsProblem`] for the first field that breaks its rule.
    pub fn build_request(&self) -> Result<GridRequest, SettingsProblem> {
        self.build_request_for(&ROW_DIVISIONS)
    }
}

/// S2 and S3: the value is 1 or more and at most `largest`. Digits of any
/// length are read exactly: a number too long for `u64` is over the limit.
fn checked_range(
    number: &WholeNumber,
    field: SettingsField,
    largest: u64,
) -> Result<u64, SettingsProblem> {
    match number.to_u64() {
        Some(0) => Err(SettingsProblem {
            field,
            rule: SettingsRule::NotAWholeNumber,
        }),
        Some(value) if value <= largest => Ok(value),
        _ => Err(SettingsProblem {
            field,
            rule: SettingsRule::TooLarge,
        }),
    }
}
