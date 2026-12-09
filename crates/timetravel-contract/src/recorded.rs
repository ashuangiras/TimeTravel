//! The recorded-response lookup (contract section C4, handoff H7).
//!
//! A [`RecordedSet`] is built from the texts of grid fixtures that the caller
//! supplies (the tests read `fixtures/grid/`; the viewer embeds the same files),
//! and answers [`RecordedSet::lookup`] with the record whose request is "the
//! same" as the one asked, or with a plain miss. It reads no file, no
//! environment variable and no clock, and it never changes once built.
//!
//! Two requests are the same when their keys are equal (rule BR2.3): the tempo
//! text exactly as supplied (so `120` and `120.0` are different requests and the
//! lookup needs none of the engine's decimal reading), the documented default of
//! `dotted` applied, the beat grouping in the order supplied, the divisions
//! sorted numerically and deduplicated, and `frameRounding` as supplied (omitted
//! and `"nearest"` are different keys, because `nearest` adds `nearestFrame`). A
//! request that lists more than 64 division entries as supplied (the contract's
//! `divisions-per-request` limit, counted before duplicates are removed) has no
//! key and never matches, so the 65-entry regression that reduces to {5, 6}
//! cannot find the {5, 6} example.

use std::cmp::Ordering;
use std::collections::{HashMap, HashSet};

use crate::decode::decode_request;
use crate::fixtures::parse_grid_fixture;
use crate::limits;
use crate::number::WholeNumber;
use crate::request::GridRequest;
use crate::result::Outcome;

/// **Internal**: not part of the consumer API; it may change without notice.
///
/// One recorded example: a request and the one outcome expected for it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RecordedExample {
    /// The stable, unique example name.
    pub name: String,
    /// What the example shows.
    pub description: String,
    /// The request, decoded.
    pub request: GridRequest,
    /// The expected outcome, used by a caller exactly as if the bridge had
    /// returned it.
    pub expected: Outcome,
}

/// **Internal**: not part of the consumer API; it may change without notice.
///
/// Why a set could not be built (rule BR2.2). Checked in this order: each text
/// is read and keyed in the order supplied (unreadable, then unkeyable), then
/// the names are compared across the set, then the keys.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RecordedSetErrorKind {
    /// A text is not a C4 grid fixture.
    UnreadableExample,
    /// A request does not decode, or lists more than 64 division entries as
    /// supplied, so it could never be found.
    UnkeyableRequest,
    /// Two examples share a name.
    DuplicateName,
    /// Two examples have the same lookup key.
    DuplicateKey,
}

/// **Internal**: not part of the consumer API; it may change without notice.
///
/// A failed build: the kind of failure and the example or examples involved.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RecordedSetError {
    /// What went wrong.
    pub kind: RecordedSetErrorKind,
    /// The names involved, in the order the texts were supplied: both examples
    /// of a duplicate key, the one repeated name of a duplicate name, the one
    /// example that cannot be keyed. For a text that is not a fixture there is
    /// no name to give, so the one entry is its place in the supplied list,
    /// `#1` for the first text.
    pub names: Vec<String>,
}

impl RecordedSetError {
    fn new(kind: RecordedSetErrorKind, names: Vec<String>) -> Self {
        Self { kind, names }
    }
}

/// The form of a request in which two requests are the same for the lookup.
/// Derived from a [`GridRequest`]; never written anywhere. It deliberately leaves
/// out `changes` (contract 0.7): only requests that name 0.1 are recorded, and a
/// 0.1 request cannot carry any.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
struct LookupKey {
    version: String,
    tempo_text: String,
    note: String,
    dotted: bool,
    numerator: WholeNumber,
    denominator: WholeNumber,
    beat_grouping: Vec<WholeNumber>,
    sample_rate: WholeNumber,
    start_bar: WholeNumber,
    bar_count: WholeNumber,
    /// Ascending by value, each value once.
    divisions: Vec<WholeNumber>,
    frame_rounding: Option<String>,
}

/// The order of two whole numbers by value, at any size and sign: below zero
/// first, then by the number of digits, then digit by digit. Nothing is
/// converted, so a value above `u64` or below zero sorts like any other.
fn compare_values(left: &WholeNumber, right: &WholeNumber) -> Ordering {
    let by_magnitude = |a: &WholeNumber, b: &WholeNumber| {
        a.digits()
            .len()
            .cmp(&b.digits().len())
            .then_with(|| a.digits().cmp(b.digits()))
    };
    match (left.is_negative(), right.is_negative()) {
        (true, false) => Ordering::Less,
        (false, true) => Ordering::Greater,
        (false, false) => by_magnitude(left, right),
        // Two negatives: the larger magnitude is the smaller number.
        (true, true) => by_magnitude(right, left),
    }
}

impl LookupKey {
    /// The key of a request, or `None` when it has no key: more than 64 division
    /// entries as supplied. The count is taken before the sort and the removal
    /// of duplicates.
    fn of(request: &GridRequest) -> Option<Self> {
        if request.divisions.len() > limits::DIVISIONS_PER_REQUEST {
            return None;
        }
        let mut divisions = request.divisions.clone();
        divisions.sort_by(compare_values);
        divisions.dedup();
        Some(Self {
            version: request.version.as_str().to_owned(),
            tempo_text: request.tempo.value.clone(),
            note: request.tempo.note.clone(),
            dotted: request.tempo.dotted,
            numerator: request.meter.numerator.clone(),
            denominator: request.meter.denominator.clone(),
            beat_grouping: request.beat_grouping.clone(),
            sample_rate: request.sample_rate.clone(),
            start_bar: request.start_bar.clone(),
            bar_count: request.bar_count.clone(),
            divisions,
            frame_rounding: request.frame_rounding.clone(),
        })
    }
}

/// **Internal**: not part of the consumer API; it may change without notice.
///
/// The recorded examples a caller supplied, with the lookup over them.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RecordedSet {
    /// The examples in the order supplied.
    examples: Vec<RecordedExample>,
    /// Each example's key, and its place in `examples`.
    index: HashMap<LookupKey, usize>,
}

/// Reads and keys one text. `place` is its 1-based position in the supplied
/// list, the only name a text that is not a fixture has.
fn read_example(
    place: usize,
    text: &str,
) -> Result<(RecordedExample, LookupKey), RecordedSetError> {
    let fixture = parse_grid_fixture(text).map_err(|_| {
        RecordedSetError::new(
            RecordedSetErrorKind::UnreadableExample,
            vec![format!("#{place}")],
        )
    })?;
    let unkeyable = || {
        RecordedSetError::new(
            RecordedSetErrorKind::UnkeyableRequest,
            vec![fixture.name.clone()],
        )
    };
    let request = decode_request(fixture.request.as_bytes()).map_err(|_| unkeyable())?;
    let key = LookupKey::of(&request).ok_or_else(unkeyable)?;
    let example = RecordedExample {
        name: fixture.name.clone(),
        description: fixture.description.clone(),
        request,
        expected: fixture.expected.clone(),
    };
    Ok((example, key))
}

impl RecordedSet {
    /// Builds a set from grid-fixture texts. Nothing is built when any text
    /// cannot be read or keyed, or when two examples share a name or a key; a
    /// set is never partly built.
    ///
    /// # Errors
    /// A [`RecordedSetError`] naming the example or examples involved.
    pub fn new(examples: &[&str]) -> Result<Self, RecordedSetError> {
        let mut read = Vec::with_capacity(examples.len());
        for (index, text) in examples.iter().enumerate() {
            read.push(read_example(index.saturating_add(1), text)?);
        }

        let mut names: HashSet<&str> = HashSet::with_capacity(read.len());
        for (example, _) in &read {
            if !names.insert(example.name.as_str()) {
                return Err(RecordedSetError::new(
                    RecordedSetErrorKind::DuplicateName,
                    vec![example.name.clone()],
                ));
            }
        }

        let mut index: HashMap<LookupKey, usize> = HashMap::with_capacity(read.len());
        let mut kept: Vec<RecordedExample> = Vec::with_capacity(read.len());
        for (example, key) in read {
            if let Some(&first) = index.get(&key) {
                let earlier = kept
                    .get(first)
                    .map(|earlier| earlier.name.clone())
                    .unwrap_or_default();
                return Err(RecordedSetError::new(
                    RecordedSetErrorKind::DuplicateKey,
                    vec![earlier, example.name],
                ));
            }
            index.insert(key, kept.len());
            kept.push(example);
        }
        Ok(Self {
            examples: kept,
            index,
        })
    }

    /// The record whose request is the same as `request` for the lookup, or
    /// `None` (a miss is a normal answer, not a contract error). A request with
    /// more than 64 division entries as supplied is always a miss.
    #[must_use]
    pub fn lookup(&self, request: &GridRequest) -> Option<&RecordedExample> {
        let key = LookupKey::of(request)?;
        let place = *self.index.get(&key)?;
        self.examples.get(place)
    }

    /// How many examples the set holds.
    #[must_use]
    pub fn len(&self) -> usize {
        self.examples.len()
    }

    /// Whether the set holds no example.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.examples.is_empty()
    }
}
