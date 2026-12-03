//! `Navigation`: the stops, the focus and its snapshot, the pending move, the
//! reveal and zoom calls, the selection with its unverified state, the
//! announcements and the hover (FD K, F, N, P, Z, S, I, H, A; LC49).
//!
//! The page holds no rule: it passes events in and shows what comes out. The
//! component reads U5's read model ([`ReadModel`]) and calls U5's view
//! operations on the [`Viewport`] it is given; U5 never calls it. Everything
//! here is a pure function of its state and of what the read model says, with
//! logical counters only and no clock (NFR10.6).
//!
//! The frame order the page keeps is: width, the planner (`view_changed`) and
//! `pump`, **then** [`Navigation::retry_pending`], then
//! [`Navigation::refresh_selection`], then one draw (FD N3). `retry_pending`
//! re-asks the read model on every call, so it is correct whenever it is asked
//! after the planner; it never trusts an earlier answer.

use crate::drawing_plan::FocusMark;
use crate::grid::{PositionKey, Tick};
use crate::hit::Hit;
use crate::inspector::frame_phrase;
use crate::membership::{MembershipState, UncheckedRow};
use crate::message::{Message, SelectionNotice, texts};
use crate::planner::{RowPlan, RowState};
use crate::ratio::Ratio;
use crate::session::{Event, ReadModel};
use crate::tiles::{StopRef, StopSearch, TickRef, UnavailableSpan};
use crate::viewport::{Viewport, Zoom};

/// How near a click must be to a tick to select it, in CSS pixels (BR7.8).
pub const CLICK_TOLERANCE_PX: f64 = 8.0;

/// The margin a reveal keeps from the view's edges, in CSS pixels (FD "Margin").
pub const REVEAL_MARGIN_PX: u32 = 24;

/// The keys the timeline handles (FD K1): the five of U1 and the seven shortcut
/// keys of Bolt 6.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Key {
    /// Next stop of the focused row, earlier in time.
    Left,
    /// Next stop of the focused row, later in time.
    Right,
    /// The row above.
    Up,
    /// The row below.
    Down,
    /// Selects the focused tick.
    Enter,
    /// `+`, `=` or the keypad `+`: zoom in anchored on the focus.
    ZoomIn,
    /// `-` or the keypad `-`: zoom out anchored on the focus.
    ZoomOut,
    /// `0` or the keypad `0`: Fit range.
    Fit,
    /// Shift+Left: pan a quarter of the view earlier.
    PanEarlier,
    /// Shift+Right: pan a quarter of the view later.
    PanLater,
    /// Home: the view to the range start.
    Home,
    /// End: the view to the range end.
    End,
}

impl Key {
    /// Whether the key changes the view and nothing else (FD Z1 to Z4).
    const fn is_view_key(self) -> bool {
        matches!(
            self,
            Self::ZoomIn
                | Self::ZoomOut
                | Self::Fit
                | Self::PanEarlier
                | Self::PanLater
                | Self::Home
                | Self::End
        )
    }
}

/// A key press as the page reads it from the browser event: the `key` value,
/// the modifiers, whether an input method is composing and whether it is a
/// repeat (a held key; each repeat is a new press).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct KeyPress {
    /// The event's `key` value, such as `ArrowLeft`, `Enter`, `+`, `=`, `Home`.
    pub key: String,
    /// Shift was held.
    pub shift: bool,
    /// Ctrl was held (not handled: the browser's own shortcuts keep working).
    pub ctrl: bool,
    /// Meta (Command) was held (not handled).
    pub meta: bool,
    /// Alt was held (not handled).
    pub alt: bool,
    /// An input method is composing text (not handled).
    pub composing: bool,
    /// The press is an auto-repeat.
    pub repeat: bool,
}

impl KeyPress {
    /// A press of the key with this `key` value and no modifier.
    #[must_use]
    pub fn new(key: &str) -> Self {
        Self {
            key: key.to_owned(),
            ..Self::default()
        }
    }

    /// The canonical press of a handled key: Left is `ArrowLeft`, ZoomIn is `+`,
    /// Fit is `0`, PanEarlier is `ArrowLeft` with Shift, and so on.
    #[must_use]
    pub fn of(key: Key) -> Self {
        let (name, shift) = match key {
            Key::Left => ("ArrowLeft", false),
            Key::Right => ("ArrowRight", false),
            Key::Up => ("ArrowUp", false),
            Key::Down => ("ArrowDown", false),
            Key::Enter => ("Enter", false),
            Key::ZoomIn => ("+", false),
            Key::ZoomOut => ("-", false),
            Key::Fit => ("0", false),
            Key::PanEarlier => ("ArrowLeft", true),
            Key::PanLater => ("ArrowRight", true),
            Key::Home => ("Home", false),
            Key::End => ("End", false),
        };
        Self {
            shift,
            ..Self::new(name)
        }
    }

    /// The same press with Shift held.
    #[must_use]
    pub fn with_shift(mut self) -> Self {
        self.shift = true;
        self
    }

    /// The same press with Ctrl held.
    #[must_use]
    pub fn with_ctrl(mut self) -> Self {
        self.ctrl = true;
        self
    }

    /// The same press with Meta held.
    #[must_use]
    pub fn with_meta(mut self) -> Self {
        self.meta = true;
        self
    }

    /// The same press with Alt held.
    #[must_use]
    pub fn with_alt(mut self) -> Self {
        self.alt = true;
        self
    }

    /// The same press while an input method is composing.
    #[must_use]
    pub fn while_composing(mut self) -> Self {
        self.composing = true;
        self
    }

    /// The same press as an auto-repeat.
    #[must_use]
    pub fn repeated(mut self) -> Self {
        self.repeat = true;
        self
    }
}

/// The key table (FD K1): which [`Key`], if any, a press is. **Exactly** Left,
/// Right, Up, Down and Enter with no Shift; Shift+Left and Shift+Right; Home
/// and End with no Shift; `+` (also `=`), `-` and `0` whatever Shift does to
/// them; with Ctrl, Meta or Alt held, or while composing, none. The keypad
/// keys have the same `key` values as `+`, `-` and `0`.
#[must_use]
pub fn handled_key(press: &KeyPress) -> Option<Key> {
    if press.ctrl || press.meta || press.alt || press.composing {
        return None;
    }
    match (press.key.as_str(), press.shift) {
        ("+" | "=", _) => Some(Key::ZoomIn),
        ("-", _) => Some(Key::ZoomOut),
        ("0", _) => Some(Key::Fit),
        ("ArrowLeft", false) => Some(Key::Left),
        ("ArrowLeft", true) => Some(Key::PanEarlier),
        ("ArrowRight", false) => Some(Key::Right),
        ("ArrowRight", true) => Some(Key::PanLater),
        ("ArrowUp", false) => Some(Key::Up),
        ("ArrowDown", false) => Some(Key::Down),
        ("Enter", false) => Some(Key::Enter),
        ("Home", false) => Some(Key::Home),
        ("End", false) => Some(Key::End),
        _ => None,
    }
}

/// The direction of a move along a row.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Direction {
    /// Earlier in time.
    Left,
    /// Later in time.
    Right,
}

/// How the timeline gained the browser's focus (FD F6): only the keyboard
/// reveals a stored focus that is off screen.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FocusSource {
    /// Tab, Shift+Tab or the skip link.
    Keyboard,
    /// A press on the canvas.
    Pointer,
}

/// What the focus remembers about its stop so that nothing depends on a tile
/// staying loaded (FD F3).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FocusSnapshot {
    /// The row's division.
    pub division: u64,
    /// The exact position: a tick's time, a span's start; for a status stop the
    /// anchor.
    pub position: Ratio,
    /// A span's exact end; `None` for a tick or a status.
    pub end: Option<Ratio>,
    /// The exact time of the last focused tick, or the view centre when there
    /// was none: where Up and Down land and where a status stop's moves start.
    pub anchor: Ratio,
    /// The focus-line text produced when focus landed, without the words
    /// "Keyboard focus: ": for a span P2's two sentences, for a status P4's
    /// `1/{d} beat row. {row text}`, for a tick `1/{d} beat tick, frame {n}`
    /// (the hint is added by the readout, from whether the tick is selected).
    pub text: String,
}

/// The stop keyboard focus rests on, with its snapshot (FD F1 to F4).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Focus {
    /// A tick, an unavailable span or a row's status.
    pub stop: FocusMark,
    /// What was known when focus landed.
    pub snapshot: FocusSnapshot,
}

/// A Left or Right press whose next stop is in a bar that is not loaded yet
/// (FD N2, N3). The focus stays on its stop while it waits.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PendingMove {
    /// The direction of travel.
    pub direction: Direction,
    /// The stop the move started from (the focus, which does not move while
    /// the move waits); a status stop searches inclusively from its anchor.
    pub from: FocusMark,
    /// The bar awaited; re-targeted to a bar further along when the awaited
    /// one loads but holds no stop.
    pub target_bar: u64,
    /// The navigation-action counter at the start: a newer action invalidates
    /// the move.
    pub action: u64,
    /// The window-failure counter at the start, for the N7 suppression rule.
    pub failure_serial: u64,
}

/// How one `retry_pending` call ended (FD N3, scenario 52): exactly one.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RetryOutcome {
    /// A stop was found and the move is current: focus moved, view revealed,
    /// focus line announced once.
    Completed,
    /// A load for the target bar is outstanding: still waiting.
    Waiting,
    /// Re-targeted to a bar further along; the planner must look again.
    Advanced,
    /// Ended silently: stalled wait, range edge, behind-target, or the move was
    /// no longer current.
    Exited,
    /// Dropped because the target is `LoadFailed`, over budget or `Dense`; the
    /// N7 line may be queued.
    Dropped,
}

/// The one selected position (FD S1 to S4).
#[derive(Debug, Clone, Eq)]
pub struct Selection {
    /// The selected tick's identity.
    pub position: PositionKey,
    /// The tick as the session pins it (W4).
    pub pin: TickRef,
    /// The rows that reach the position, from the engine's lists, ascending.
    pub shared_by: Vec<u64>,
    /// Whether no shown row is known to reach it (the rows and reasons are
    /// derived each time, never stored).
    pub unverified: bool,
    /// The fixture of the drawn tile the tick was read from, copied when the tick
    /// was chosen and kept while the selection is kept (U7, FS S3); `None` for a
    /// live tick. It is outside the selection's equality.
    pub source: Option<String>,
}

impl PartialEq for Selection {
    /// Equality leaves out `source`: a label is a note about where the tick was
    /// chosen, not part of which tick is selected (FS S3).
    fn eq(&self, other: &Self) -> bool {
        self.position == other.position
            && self.pin == other.pin
            && self.shared_by == other.shared_by
            && self.unverified == other.unverified
    }
}

/// What the engine's lists say about the selected position for the rows now
/// shown (FD S3).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Evidence {
    /// At least one shown row reaches the position.
    Reaches,
    /// Every shown row is known not to reach it.
    NoneReach,
    /// None is known to reach it and these rows could not be checked.
    Unchecked(Vec<UncheckedRow>),
}

/// What an event or a membership answer did to the selection (FD S2, S3).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct SelectionChange {
    /// The notice for the inspector and the messages (the empty text; the
    /// unverified rows).
    pub notice: SelectionNotice,
    /// The one announcement to add to the message list, if any.
    pub announcement: Option<Message>,
    /// Whether the selection was cleared.
    pub cleared: bool,
}

/// The nearest visible tick of a row within [`CLICK_TOLERANCE_PX`] of `x` (a
/// pixel inside a track of `track_width`), the earlier one on a tie.
#[must_use]
pub fn hit_test<'a>(
    model: &'a dyn ReadModel,
    viewport: &Viewport,
    row: usize,
    x: f64,
    track_width: f64,
) -> Option<&'a Tick> {
    let division = *model.rows().get(row)?;
    let mut best: Option<(&Tick, f64)> = None;
    for tick in model.visible_ticks(division, viewport) {
        let distance = (viewport.x(tick.time(), track_width) - x).abs();
        // Strictly nearer wins, so on a tie the earlier tick is kept.
        if distance <= CLICK_TOLERANCE_PX && best.is_none_or(|(_, nearest)| distance < nearest) {
            best = Some((tick, distance));
        }
    }
    best.map(|(tick, _)| tick)
}

// ---- helpers over the read model and the view --------------------------------------

/// The exact far edge of the view, `origin + span`.
fn view_far(view: &Viewport) -> Option<Ratio> {
    view.origin().checked_add(view.visible_span())
}

/// The exact centre of the view, `origin + span ÷ 2`.
fn view_centre(view: &Viewport) -> Option<Ratio> {
    view.origin()
        .checked_add(&view.visible_span().checked_div(&Ratio::from_int(2))?)
}

/// The exact midpoint of two times.
fn midpoint(start: &Ratio, end: &Ratio) -> Option<Ratio> {
    start.checked_add(end)?.checked_div(&Ratio::from_int(2))
}

/// The number of the bar holding an exact time (bar 1 starts at frame 0), from
/// the exact bar length.
fn bar_at(model: &dyn ReadModel, time: &Ratio) -> Option<u64> {
    let length = model.frames_per_bar()?;
    let whole = time.checked_div(&length)?.floor();
    u64::try_from(whole.checked_add(1)?).ok()
}

/// The exact first frame of a bar.
fn bar_start(model: &dyn ReadModel, bar: u64) -> Option<Ratio> {
    let length = model.frames_per_bar()?;
    Ratio::from_int(i128::from(bar) - 1).checked_mul(&length)
}

/// The state of a row over one bar, from the live plan; `None` when the bar is
/// not in the plan (or the model has no plan).
fn segment_state(model: &dyn ReadModel, division: u64, bar: u64) -> Option<RowState> {
    model
        .row_state(division)?
        .segments
        .into_iter()
        .find(|segment| segment.first_bar <= bar && bar <= segment.last_bar)
        .map(|segment| segment.state)
}

/// Whether a state never loads by itself (FD N3): the move is dropped.
const fn blocks(state: &RowState) -> bool {
    matches!(
        state,
        RowState::Dense | RowState::LoadFailed | RowState::OverBudget { .. }
    )
}

/// Whether a row offers ticks and spans as stops in a bar: its segment there is
/// `Ticks` (FD F1, P5). A model with no plan offers them everywhere; a bar the
/// plan does not cover offers them when a tile holds it.
fn bar_shows_ticks(model: &dyn ReadModel, plan: Option<&RowPlan>, division: u64, bar: u64) -> bool {
    let Some(plan) = plan else {
        return true;
    };
    plan.segments
        .iter()
        .find(|segment| segment.first_bar <= bar && bar <= segment.last_bar)
        .map_or_else(
            || model.loaded(division, bar),
            |segment| segment.state == RowState::Ticks,
        )
}

/// The tick and span stops of a row inside the view, in time order.
struct RowStops<'a> {
    ticks: Vec<&'a Tick>,
    spans: Vec<UnavailableSpan>,
}

fn row_stops<'a>(model: &'a dyn ReadModel, view: &Viewport, division: u64) -> RowStops<'a> {
    let plan = model.row_state(division);
    let shows = |bar: u64| bar_shows_ticks(model, plan.as_ref(), division, bar);
    let ticks = model
        .visible_ticks(division, view)
        .into_iter()
        .filter(|tick| shows(tick.key().bar()))
        .collect();
    let spans = view_far(view)
        .map(|far| {
            model
                .spans_between(division, view.origin(), &far)
                .into_iter()
                .filter(|span| shows(span.bar))
                .collect()
        })
        .unwrap_or_default();
    RowStops { ticks, spans }
}

/// The row-level words of a row's status stop.
fn row_text(model: &dyn ReadModel, division: u64) -> String {
    model
        .status_text(division, None)
        .unwrap_or_else(texts::no_tick_in_view)
}

/// A stop about to receive the focus, with what its snapshot records.
struct Landing {
    stop: FocusMark,
    division: u64,
    position: Ratio,
    end: Option<Ratio>,
    text: String,
    /// A tick sets the anchor to its time; a span or a status keeps the old one.
    anchor: Option<Ratio>,
}

fn tick_landing(division: u64, tick: &Tick) -> Option<Landing> {
    Some(Landing {
        stop: FocusMark::Tick(TickRef {
            coordinate: tick.key().clone(),
            division: u32::try_from(division).ok()?,
        }),
        division,
        position: tick.time().clone(),
        end: None,
        text: format!("1/{division} beat tick, {}", frame_phrase(tick)),
        anchor: Some(tick.time().clone()),
    })
}

fn span_landing(division: u64, span: &UnavailableSpan) -> Landing {
    Landing {
        stop: FocusMark::Span {
            division,
            bar: span.bar,
            group: span.group,
        },
        division,
        position: span.start.clone(),
        end: Some(span.end.clone()),
        text: format!(
            "bar {}, beat group {}. {}",
            span.bar,
            span.group,
            texts::unavailable(division, &span.frames_per_step)
        ),
        anchor: None,
    }
}

fn status_landing(model: &dyn ReadModel, division: u64) -> Landing {
    Landing {
        stop: FocusMark::Status { division },
        division,
        position: Ratio::from_int(0),
        end: None,
        text: format!("1/{division} beat row. {}", row_text(model, division)),
        anchor: None,
    }
}

fn landing_of(division: u64, stop: &StopRef<'_>) -> Option<Landing> {
    match stop {
        StopRef::Tick(tick) => tick_landing(division, tick),
        StopRef::Span(span) => Some(span_landing(division, span)),
    }
}

/// The first stop of the first row that has a tick in view, else a span, else
/// the first row's status (FD F6 step 2).
fn first_landing(model: &dyn ReadModel, view: &Viewport) -> Option<Landing> {
    let rows = model.rows();
    for &division in &rows {
        if let Some(&tick) = row_stops(model, view, division).ticks.first() {
            return tick_landing(division, tick);
        }
    }
    for &division in &rows {
        if let Some(span) = row_stops(model, view, division).spans.first() {
            return Some(span_landing(division, span));
        }
    }
    rows.first()
        .map(|&division| status_landing(model, division))
}

/// The stop a row offers when the focus arrives from another row (FD N5): the
/// tick at the anchor, else the first visible tick, else the first visible
/// span, else the row's status.
fn row_landing(
    model: &dyn ReadModel,
    view: &Viewport,
    division: u64,
    anchor: Option<&Ratio>,
) -> Landing {
    let stops = row_stops(model, view, division);
    let at_anchor = anchor.and_then(|anchor| stops.ticks.iter().find(|tick| tick.time() == anchor));
    if let Some(landing) = at_anchor
        .or_else(|| stops.ticks.first())
        .and_then(|tick| tick_landing(division, tick))
    {
        return landing;
    }
    stops.spans.first().map_or_else(
        || status_landing(model, division),
        |span| span_landing(division, span),
    )
}

/// The rows that reach a position by the engine's lists: every shown row that
/// a loaded tile lists for it and every shown row whose own answer says so.
fn reaching(model: &dyn ReadModel, position: &PositionKey) -> Vec<u64> {
    let rows = model.rows();
    let mut found: Vec<u64> = model
        .membership(position)
        .into_iter()
        .filter(|division| rows.contains(division))
        .collect();
    for division in rows {
        if model.membership_state(position, division) == MembershipState::Reaches {
            found.push(division);
        }
    }
    found.sort_unstable();
    found.dedup();
    found
}

/// Focus, selection, the pending move, the announcements' state and whether the
/// timeline holds the browser's focus.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Navigation {
    browser_focus: bool,
    focus: Option<Focus>,
    selection: Option<Selection>,
    pending: Option<PendingMove>,
    action: u64,
    last_blocked: Option<(u64, String)>,
    queued_blocked: Option<(u64, String)>,
    hover: Option<Hit>,
    notice: SelectionNotice,
    landings: u64,
    /// The rows as the model listed them the last time this component looked:
    /// the order a removed row held (FD S2), bounded by the row limit of 12.
    rows: Vec<u64>,
}

impl Navigation {
    // ---- reads ----------------------------------------------------------------------

    /// The stored focus.
    #[must_use]
    pub const fn focus(&self) -> Option<&Focus> {
        self.focus.as_ref()
    }

    /// The selection.
    #[must_use]
    pub const fn selection(&self) -> Option<&Selection> {
        self.selection.as_ref()
    }

    /// Whether the timeline holds the browser's keyboard focus.
    #[must_use]
    pub const fn timeline_has_focus(&self) -> bool {
        self.browser_focus
    }

    /// The pending move, if one waits.
    #[must_use]
    pub const fn pending(&self) -> Option<&PendingMove> {
        self.pending.as_ref()
    }

    /// The navigation-action counter: raised by every handled key, every click
    /// and every view change that is not the pending move's own.
    #[must_use]
    pub const fn action(&self) -> u64 {
        self.action
    }

    /// The last `(division, status text)` an N7 line announced, for repeat
    /// suppression.
    #[must_use]
    pub const fn last_blocked(&self) -> Option<&(u64, String)> {
        self.last_blocked.as_ref()
    }

    /// Whether a blocked-move line is queued for the end of the frame's batch.
    #[must_use]
    pub const fn has_queued_blocked(&self) -> bool {
        self.queued_blocked.is_some()
    }

    /// The hit under the pointer, for the preview only.
    #[must_use]
    pub const fn hover(&self) -> Option<&Hit> {
        self.hover.as_ref()
    }

    /// The notice for the inspector's empty text and the unverified rows.
    #[must_use]
    pub const fn notice(&self) -> &SelectionNotice {
        &self.notice
    }

    /// How many times the focus line has been announced: it rises exactly once
    /// when focus lands on a different stop or the selected state of the focused
    /// tick changes (FD I2, A1), and at no other time.
    #[must_use]
    pub const fn landings(&self) -> u64 {
        self.landings
    }

    // ---- the focus line's counter ---------------------------------------------------

    /// What the focus line is a function of: the stop and whether the focused
    /// tick is the selected one.
    fn line_key(&self) -> Option<(FocusMark, bool)> {
        let focus = self.focus.as_ref()?;
        let selected = match &focus.stop {
            FocusMark::Tick(tick) => self
                .selection
                .as_ref()
                .is_some_and(|selection| selection.position == tick.coordinate),
            FocusMark::Span { .. } | FocusMark::Status { .. } => false,
        };
        Some((focus.stop.clone(), selected))
    }

    /// Counts one announcement when the focus line's inputs changed to a new
    /// value (never when focus went away).
    fn note_line(&mut self, before: Option<(FocusMark, bool)>) {
        let after = self.line_key();
        if after.is_some() && after != before {
            self.landings += 1;
        }
    }

    /// Remembers the row order for the removed-row rule.
    fn refresh_rows(&mut self, model: &dyn ReadModel) {
        let rows = model.rows();
        if rows != self.rows {
            self.rows = rows;
        }
    }

    // ---- focus ----------------------------------------------------------------------

    /// The anchor Up, Down and a status stop's moves use: the last focused
    /// tick's time, else the view centre.
    fn anchor(&self, view: &Viewport) -> Option<Ratio> {
        self.focus
            .as_ref()
            .map(|focus| focus.snapshot.anchor.clone())
            .or_else(|| view_centre(view))
    }

    /// Puts the focus on a stop and writes its snapshot (FD F3). A different
    /// stop re-arms the blocked-move line and drops a queued one.
    fn set_focus(&mut self, landing: Landing, view: &Viewport) {
        let is_status = matches!(landing.stop, FocusMark::Status { .. });
        let anchor = landing
            .anchor
            .clone()
            .or_else(|| self.anchor(view))
            .unwrap_or_else(|| landing.position.clone());
        let position = if is_status {
            anchor.clone()
        } else {
            landing.position
        };
        let changed = self.focus.as_ref().map(|focus| &focus.stop) != Some(&landing.stop);
        self.focus = Some(Focus {
            stop: landing.stop,
            snapshot: FocusSnapshot {
                division: landing.division,
                position,
                end: landing.end,
                anchor,
                text: landing.text,
            },
        });
        if changed {
            self.last_blocked = None;
            self.queued_blocked = None;
        }
    }

    /// F6 step 2: the first tick of the first row, else the first span, else the
    /// first row's status; nothing with no rows.
    fn land_first(&mut self, model: &dyn ReadModel, view: &Viewport) {
        if let Some(landing) = first_landing(model, view) {
            self.set_focus(landing, view);
        }
    }

    /// The timeline holds the browser's focus while there is no grid to focus a
    /// stop in; the first grid then lands the focus (FD F6 step 3, BR7.4).
    pub fn hold_focus_without_grid(&mut self) {
        self.browser_focus = true;
    }

    /// The timeline gained the browser's focus (FD F6): keep a stored focus
    /// (revealing it when it is off screen and the source is the keyboard),
    /// else, for the keyboard, land on the first tick of the first row, else the
    /// first span, else the first row's status. A pointer entry lands nothing at
    /// the press: the click that follows decides (FD H1).
    pub fn focus_gained(
        &mut self,
        source: FocusSource,
        model: &dyn ReadModel,
        view: &mut Viewport,
    ) {
        if self.browser_focus {
            return;
        }
        let before = self.line_key();
        self.browser_focus = true;
        if source == FocusSource::Keyboard {
            if self.focus.is_some() {
                self.reveal_stored_focus(view);
            } else {
                self.land_first(model, view);
            }
        }
        self.refresh_rows(model);
        self.note_line(before);
    }

    /// Reveals a stored focus that is outside the view (FD F6 step 1, N4): a
    /// tick by the tick rule, a span moving toward it; a status stop has no
    /// place in the track and needs nothing.
    fn reveal_stored_focus(&self, view: &mut Viewport) {
        let Some(focus) = &self.focus else {
            return;
        };
        match &focus.stop {
            FocusMark::Tick(_) => {
                if !view.contains(&focus.snapshot.position) {
                    view.reveal(&focus.snapshot.position, REVEAL_MARGIN_PX);
                }
            }
            FocusMark::Span { .. } => {
                let (Some(end), Some(far)) = (&focus.snapshot.end, view_far(view)) else {
                    return;
                };
                let start = &focus.snapshot.position;
                let outside = *end <= *view.origin() || *start >= far;
                if outside {
                    let forward = *start >= far;
                    view.reveal_span(start, end, REVEAL_MARGIN_PX, forward);
                }
            }
            FocusMark::Status { .. } => {}
        }
    }

    /// The timeline lost the browser's focus: focus, snapshot and selection are
    /// kept and a pending move is invalidated (FD F5).
    pub fn focus_lost(&mut self) {
        self.browser_focus = false;
        self.pending = None;
    }

    /// Enter on the skip link (FD K3): the canvas takes the browser focus and
    /// the stop focus lands by F6, as a keyboard entry.
    pub fn skip_to_timeline(&mut self, model: &dyn ReadModel, view: &mut Viewport) {
        self.focus_gained(FocusSource::Keyboard, model, view);
    }

    // ---- keys -----------------------------------------------------------------------

    /// A new navigation action (FD N3): invalidates a pending move and drops the
    /// preview and a queued blocked-move line. A view key also re-arms the
    /// blocked-move line (FD N7).
    fn begin_action(&mut self, view_key: bool) {
        self.action += 1;
        self.pending = None;
        self.hover = None;
        self.queued_blocked = None;
        if view_key {
            self.last_blocked = None;
        }
    }

    /// A key press while the timeline holds the browser focus (FD K1, K2).
    /// Returns whether it was handled, so the page stops the browser's default
    /// action only for a handled key. An unhandled press changes nothing.
    pub fn key(&mut self, press: &KeyPress, model: &dyn ReadModel, view: &mut Viewport) -> bool {
        if !self.browser_focus {
            return false;
        }
        let Some(key) = handled_key(press) else {
            return false;
        };
        let before = self.line_key();
        self.begin_action(key.is_view_key());
        match key {
            Key::Left => self.move_along(Direction::Left, model, view),
            Key::Right => self.move_along(Direction::Right, model, view),
            Key::Up => self.move_between(false, model, view),
            Key::Down => self.move_between(true, model, view),
            Key::Enter => self.select_focused(model),
            Key::ZoomIn => self.zoom(Zoom::In, view),
            Key::ZoomOut => self.zoom(Zoom::Out, view),
            Key::Fit => {
                view.fit_range();
            }
            Key::PanEarlier => {
                view.pan_quarter(-1);
            }
            Key::PanLater => {
                view.pan_quarter(1);
            }
            Key::Home => {
                view.home();
            }
            Key::End => {
                view.end();
            }
        }
        self.refresh_rows(model);
        self.note_line(before);
        true
    }

    /// `+` and `-` (FD Z1): anchored on the focus's exact point, a tick's time,
    /// a span's midpoint, else the view centre; an anchor outside the view is
    /// revealed first, as one change; a zoom that cannot change changes nothing.
    fn zoom(&self, zoom: Zoom, view: &mut Viewport) {
        if let Some(anchor) = self.focus_anchor().or_else(|| view_centre(view)) {
            view.zoom_keyboard(&anchor, zoom, REVEAL_MARGIN_PX);
        }
    }

    /// The exact point a zoom keeps in place when the focus names one: a tick's
    /// time or a span's midpoint. A status stop and nothing focused name none.
    fn focus_anchor(&self) -> Option<Ratio> {
        match &self.focus {
            Some(Focus {
                stop: FocusMark::Tick(_),
                snapshot,
            }) => Some(snapshot.position.clone()),
            Some(Focus {
                stop: FocusMark::Span { .. },
                snapshot,
            }) => snapshot
                .end
                .as_ref()
                .and_then(|end| midpoint(&snapshot.position, end)),
            Some(Focus {
                stop: FocusMark::Status { .. },
                ..
            })
            | None => None,
        }
    }

    /// Left and Right (FD N1): the neighbouring stop of the row after or before
    /// the snapshot's position; from a status stop, the anchor is an inclusive
    /// origin.
    fn move_along(&mut self, direction: Direction, model: &dyn ReadModel, view: &mut Viewport) {
        let Some(focus) = self.focus.clone() else {
            self.land_first(model, view);
            return;
        };
        let division = focus.snapshot.division;
        let (origin, inclusive) = Self::origin_of(&focus);
        let search = match direction {
            Direction::Right => model.stop_after(division, &origin, inclusive),
            Direction::Left => model.stop_before(division, &origin, inclusive),
        };
        match search {
            StopSearch::Stop(stop) => {
                if let Some(landing) = landing_of(division, &stop) {
                    self.arrive(landing, direction, view);
                }
            }
            StopSearch::RangeEnd => {}
            StopSearch::Blocked { bar } => self.queue_blocked(division, bar, model),
            StopSearch::Beyond { wanted_bar } => {
                self.start_pending(&focus, direction, wanted_bar, model, view);
            }
        }
    }

    /// Where a move from the focus starts and whether a stop at that exact time
    /// counts: strict for a tick or span, inclusive for a status anchor.
    fn origin_of(focus: &Focus) -> (Ratio, bool) {
        match focus.stop {
            FocusMark::Status { .. } => (focus.snapshot.anchor.clone(), true),
            FocusMark::Tick(_) | FocusMark::Span { .. } => (focus.snapshot.position.clone(), false),
        }
    }

    /// The focus moves to a stop that is in a loaded tile and the view reveals
    /// it (FD N1, N4).
    fn arrive(&mut self, landing: Landing, direction: Direction, view: &mut Viewport) {
        match (&landing.stop, &landing.end) {
            (FocusMark::Span { .. }, Some(end)) => {
                view.reveal_span(
                    &landing.position,
                    end,
                    REVEAL_MARGIN_PX,
                    direction == Direction::Right,
                );
            }
            (FocusMark::Tick(_), _) => {
                view.reveal(&landing.position, REVEAL_MARGIN_PX);
            }
            _ => {}
        }
        self.set_focus(landing, view);
    }

    /// The point a pending move reveals for a bar (FD N2): its edge nearest the
    /// origin, the first frame going right and the last frame going left.
    fn edge_of(model: &dyn ReadModel, bar: u64, direction: Direction) -> Option<Ratio> {
        match direction {
            Direction::Right => bar_start(model, bar),
            Direction::Left => {
                bar_start(model, bar.checked_add(1)?)?.checked_sub(&Ratio::from_int(1))
            }
        }
    }

    /// Records a pending move and reveals what the planner needs (FD N2): the
    /// origin point itself when the wanted bar is the origin's own, else the
    /// wanted bar's nearest edge. The focus stays.
    fn start_pending(
        &mut self,
        focus: &Focus,
        direction: Direction,
        wanted_bar: u64,
        model: &dyn ReadModel,
        view: &mut Viewport,
    ) {
        let (origin, _) = Self::origin_of(focus);
        let point = if bar_at(model, &origin) == Some(wanted_bar) {
            Some(origin)
        } else {
            Self::edge_of(model, wanted_bar, direction)
        };
        if let Some(point) = point {
            view.reveal(&point, REVEAL_MARGIN_PX);
        }
        self.pending = Some(PendingMove {
            direction,
            from: focus.stop.clone(),
            target_bar: wanted_bar,
            action: self.action,
            failure_serial: model.failure_serial(),
        });
    }

    /// Up and Down (FD N5): the neighbouring row in the list, landing on the
    /// tick at the anchor, else the first visible tick, else the first visible
    /// span, else its status. Never moves the view.
    fn move_between(&mut self, down: bool, model: &dyn ReadModel, view: &Viewport) {
        let Some(division) = self.focus.as_ref().map(|focus| focus.snapshot.division) else {
            self.land_first(model, view);
            return;
        };
        let rows = model.rows();
        let Some(at) = rows.iter().position(|&row| row == division) else {
            return;
        };
        let target = if down {
            at.checked_add(1)
        } else {
            at.checked_sub(1)
        };
        let Some(&target) = target.and_then(|index| rows.get(index)) else {
            return;
        };
        let anchor = self.anchor(view);
        self.set_focus(row_landing(model, view, target, anchor.as_ref()), view);
    }

    // ---- the blocked-move line (FD N7) ------------------------------------------------

    /// Queues the reason a move is blocked, once: with U5's own words for the
    /// bar's state, unless the focused text already carries it (a status stop
    /// whose snapshot says the same), the same line was just announced, or the
    /// model has no words for it.
    fn queue_blocked(&mut self, division: u64, bar: u64, model: &dyn ReadModel) {
        let Some(text) = model.status_text(division, Some(bar)) else {
            return;
        };
        let carried = self.focus.as_ref().is_some_and(|focus| {
            matches!(focus.stop, FocusMark::Status { division: row } if row == division)
                && focus.snapshot.text == format!("1/{division} beat row. {text}")
        });
        if carried || self.last_blocked.as_ref() == Some(&(division, text.clone())) {
            return;
        }
        self.queued_blocked = Some((division, text));
    }

    /// The queued blocked-move line (FD N7), taken by the page at the end of the
    /// frame's batch. When the batch already holds a selection announcement the
    /// line stays queued for the next frame (`batch_has_announcement`). Writes
    /// `last_blocked` when the line is handed out.
    pub fn take_blocked_line(&mut self, batch_has_announcement: bool) -> Option<Message> {
        if batch_has_announcement {
            return None;
        }
        let (division, text) = self.queued_blocked.take()?;
        let line = Message::blocked_move(division, &text);
        self.last_blocked = Some((division, text));
        Some(line)
    }

    // ---- the pending move (FD N3) -----------------------------------------------------

    /// Called by the page after every applied, failed, discarded, stale or
    /// trapped answer and every view change, **after the planner has run**
    /// (FD N3). `None` when no move is pending; otherwise exactly one outcome.
    pub fn retry_pending(
        &mut self,
        model: &dyn ReadModel,
        view: &mut Viewport,
    ) -> Option<RetryOutcome> {
        let pending = self.pending.clone()?;
        let before = self.line_key();
        let outcome = self.retry(&pending, model, view);
        self.note_line(before);
        Some(outcome)
    }

    fn retry(
        &mut self,
        pending: &PendingMove,
        model: &dyn ReadModel,
        view: &mut Viewport,
    ) -> RetryOutcome {
        let Some(focus) = self.focus.clone() else {
            self.pending = None;
            return RetryOutcome::Exited;
        };
        let division = focus.snapshot.division;
        if !model.rows().contains(&division) {
            self.pending = None;
            return RetryOutcome::Exited;
        }
        let direction = pending.direction;
        let (origin, inclusive) = Self::origin_of(&focus);
        let search = match direction {
            Direction::Right => model.stop_after(division, &origin, inclusive),
            Direction::Left => model.stop_before(division, &origin, inclusive),
        };
        match search {
            StopSearch::Stop(stop) => {
                let Some(landing) = landing_of(division, &stop) else {
                    self.pending = None;
                    return RetryOutcome::Exited;
                };
                self.pending = None;
                self.last_blocked = None;
                self.arrive(landing, direction, view);
                RetryOutcome::Completed
            }
            StopSearch::RangeEnd => {
                self.pending = None;
                RetryOutcome::Exited
            }
            StopSearch::Blocked { bar } => self.drop_move(pending, division, bar, model),
            StopSearch::Beyond { wanted_bar } => {
                self.wait_or_advance(pending, division, wanted_bar, model, view)
            }
        }
    }

    /// `Beyond` at a retry: drop when the target stopped being `Waiting` or
    /// `Ticks`; re-target to a bar further along (never backwards); else wait
    /// while a load for the target is outstanding, and exit silently when none
    /// is (a stalled wait) or when the target is already held (FD N3).
    fn wait_or_advance(
        &mut self,
        pending: &PendingMove,
        division: u64,
        wanted_bar: u64,
        model: &dyn ReadModel,
        view: &mut Viewport,
    ) -> RetryOutcome {
        let target = pending.target_bar;
        if segment_state(model, division, target).is_some_and(|state| blocks(&state)) {
            return self.drop_move(pending, division, target, model);
        }
        let ahead = match pending.direction {
            Direction::Right => wanted_bar > target,
            Direction::Left => wanted_bar < target,
        };
        if ahead {
            if let Some(point) = Self::edge_of(model, wanted_bar, pending.direction) {
                view.reveal(&point, REVEAL_MARGIN_PX);
            }
            if let Some(held) = self.pending.as_mut() {
                held.target_bar = wanted_bar;
            }
            return RetryOutcome::Advanced;
        }
        let held = model.loaded(division, target)
            || segment_state(model, division, target) == Some(RowState::Ticks);
        if !held && model.load_outstanding(division, target) {
            return RetryOutcome::Waiting;
        }
        self.pending = None;
        RetryOutcome::Exited
    }

    /// The move is dropped because its bar never loads by itself: no effect on
    /// focus, view or selection; the reason is queued (FD N7) unless the person
    /// already heard it as U5's alert: a newer **window** failure that covers
    /// the bar that blocks the move for this row suppresses the line. `bar` is
    /// the blocking bar (the search's `Blocked { bar }`, or the target that
    /// stopped being loadable), which is not always the move's original target:
    /// the original window may have loaded with no stop and a later bar block.
    fn drop_move(
        &mut self,
        pending: &PendingMove,
        division: u64,
        bar: u64,
        model: &dyn ReadModel,
    ) -> RetryOutcome {
        self.pending = None;
        let failed = segment_state(model, division, bar) == Some(RowState::LoadFailed);
        let heard = failed
            && model
                .failure_covering(division, bar)
                .is_some_and(|serial| serial > pending.failure_serial);
        if !heard {
            self.queue_blocked(division, bar, model);
        }
        RetryOutcome::Dropped
    }

    /// A wheel turn, a drag, the scrollbar, Zoom in, Zoom out or Fit range
    /// changed the view: a navigation action that invalidates a pending move
    /// (FD N3, A1).
    pub fn view_changed_by_other(&mut self) {
        self.begin_action(true);
    }

    /// The Zoom in or Zoom out **button** (FD Z1): the same step as `+` and `-`,
    /// anchored on the focus's exact point (a tick's time, a span's midpoint, the
    /// view centre for a status stop), the view revealed to an off-screen anchor
    /// first, as one change; a zoom that cannot change changes nothing. With
    /// **nothing focused** the button keeps the view's left edge in place, as it
    /// did before U6, so the Q9 walkthrough (Update grid, then Zoom in three
    /// times to the first beat) still reaches the first beat; the `+` and `-`
    /// keys fall back to the view centre. A navigation action: a pending move is
    /// invalidated and the blocked-move line re-armed (FD N3, N7, A1). The wheel
    /// stays anchored on the pointer.
    pub fn zoom_step(&mut self, zoom: Zoom, model: &dyn ReadModel, view: &mut Viewport) {
        let before = self.line_key();
        self.begin_action(true);
        if self.focus.is_some() {
            self.zoom(zoom, view);
        } else {
            let edge = view.origin().clone();
            view.zoom_keyboard(&edge, zoom, REVEAL_MARGIN_PX);
        }
        self.refresh_rows(model);
        self.note_line(before);
    }

    // ---- the pointer (FD H1, H2) --------------------------------------------------------

    /// A click at `x` (a pixel inside a track of `track_width`) on the row at
    /// index `row`, or on no row: U1's hit test with the 8 px tolerance, then
    /// [`Self::click_hit`]. Returns the selected tick's identity, or `None`
    /// when nothing was near enough.
    pub fn click(
        &mut self,
        row: Option<usize>,
        x: f64,
        track_width: f64,
        model: &dyn ReadModel,
        view: &Viewport,
    ) -> Option<PositionKey> {
        let found = row.and_then(|row| {
            let division = *model.rows().get(row)?;
            let tick = hit_test(model, view, row, x, track_width)?;
            Some((division, tick.key().clone()))
        });
        match found {
            Some((division, key)) => {
                let tick = TickRef {
                    coordinate: key.clone(),
                    division: u32::try_from(division).ok()?,
                };
                self.click_hit(&Hit::Tick { division, tick }, model, view);
                Some(key)
            }
            None => {
                self.click_hit(&Hit::None, model, view);
                None
            }
        }
    }

    /// A click the hit test of U5 published (FD H1). Every click is a
    /// navigation action and gives the timeline the browser focus.
    pub fn click_hit(&mut self, hit: &Hit, model: &dyn ReadModel, view: &Viewport) {
        let before = self.line_key();
        self.browser_focus = true;
        self.begin_action(false);
        match hit {
            Hit::Tick { division, tick } => {
                if let Some(found) = model.tick(&tick.coordinate)
                    && let Some(landing) = tick_landing(*division, found)
                {
                    self.select(&tick.coordinate, *division, model);
                    self.set_focus(landing, view);
                }
            }
            Hit::Span {
                division,
                bar,
                group,
            } => {
                if let Some(span) = Self::find_span(model, *division, *bar, *group, view) {
                    self.set_focus(span_landing(*division, &span), view);
                }
            }
            Hit::RowLabel { division } => {
                if model.rows().contains(division) {
                    let anchor = self.anchor(view);
                    self.set_focus(row_landing(model, view, *division, anchor.as_ref()), view);
                }
            }
            Hit::None => {
                if self.focus.is_none() {
                    self.land_first(model, view);
                }
            }
        }
        self.refresh_rows(model);
        self.note_line(before);
    }

    /// The loaded span of a row in one bar and beat group.
    fn find_span(
        model: &dyn ReadModel,
        division: u64,
        bar: u64,
        group: u64,
        view: &Viewport,
    ) -> Option<UnavailableSpan> {
        let (from, to) = match (bar_start(model, bar), bar_start(model, bar.checked_add(1)?)) {
            (Some(from), Some(to)) => (from, to),
            _ => (view.origin().clone(), view_far(view)?),
        };
        model
            .spans_between(division, &from, &to)
            .into_iter()
            .find(|span| span.bar == bar && span.group == group)
    }

    /// The pointer moved over the canvas with no button down (`Some`), or left,
    /// pressed, or a key or wheel turn removed the preview (`None`).
    pub fn set_hover(&mut self, hit: Option<Hit>) {
        self.hover = hit;
    }

    // ---- selection (FD S1 to S4) --------------------------------------------------------

    /// Enter (FD S1, P3): selects the focused tick; on a span or a status it
    /// does nothing and says nothing.
    fn select_focused(&mut self, model: &dyn ReadModel) {
        let Some(Focus {
            stop: FocusMark::Tick(tick),
            ..
        }) = self.focus.clone()
        else {
            return;
        };
        self.select(&tick.coordinate, u64::from(tick.division), model);
    }

    /// Selects a loaded tick of a shown row and tells U5 to pin it (the page
    /// reads [`Selection::pin`]). Selecting the selected tick changes nothing.
    fn select(&mut self, position: &PositionKey, division: u64, model: &dyn ReadModel) {
        if self
            .selection
            .as_ref()
            .is_some_and(|selection| selection.position == *position)
        {
            return;
        }
        if model.tick(position).is_none() {
            return;
        }
        let Ok(division) = u32::try_from(division) else {
            return;
        };
        self.selection = Some(Selection {
            position: position.clone(),
            pin: TickRef {
                coordinate: position.clone(),
                division,
            },
            shared_by: reaching(model, position),
            unverified: false,
            // Where the tick was chosen, copied now and kept while the selection
            // is kept (U7, FS S3): the source of the drawn tile, never a pinned one.
            source: model.tick_source(position),
        });
        self.notice = SelectionNotice::None;
    }

    /// What the engine's lists say about the selected position for the rows now
    /// shown (FD S3); `None` when nothing is selected or no loaded tile holds
    /// the position (no evidence, no decision).
    #[must_use]
    pub fn evidence(&self, model: &dyn ReadModel) -> Option<Evidence> {
        let selection = self.selection.as_ref()?;
        let tick = model.tick(&selection.position)?;
        let bar = selection.position.bar();
        let listed = model.membership(&selection.position);
        let mut unchecked = Vec::new();
        for division in model.rows() {
            let state = model.membership_state(&selection.position, division);
            if tick.reaches(division)
                || listed.contains(&division)
                || state == MembershipState::Reaches
            {
                return Some(Evidence::Reaches);
            }
            let known = model.loaded(division, bar) || state == MembershipState::DoesNotReach;
            if !known {
                unchecked.push(UncheckedRow {
                    division,
                    reason: model.unchecked_reason(&selection.position, division),
                });
            }
        }
        Some(if unchecked.is_empty() {
            Evidence::NoneReach
        } else {
            Evidence::Unchecked(unchecked)
        })
    }

    /// Decides the selection by S3. `removed` is the row whose removal made the
    /// decision, when one is in hand (it words the clearing announcement).
    fn decide(&mut self, model: &dyn ReadModel, removed: Option<u64>) -> SelectionChange {
        let Some(position) = self.selection.as_ref().map(|s| s.position.clone()) else {
            return SelectionChange::default();
        };
        let Some(evidence) = self.evidence(model) else {
            return SelectionChange::default();
        };
        match evidence {
            Evidence::Reaches => {
                let shared = reaching(model, &position);
                if let Some(selection) = self.selection.as_mut() {
                    selection.unverified = false;
                    selection.shared_by = shared;
                }
                if matches!(self.notice, SelectionNotice::Unverified { .. }) {
                    self.notice = SelectionNotice::None;
                }
                SelectionChange::default()
            }
            Evidence::NoneReach => {
                self.selection = None;
                self.notice = SelectionNotice::RowRemoved;
                let announcement = removed.map_or_else(Message::selection_cleared, |division| {
                    Message::row_removed_selection_cleared(division)
                });
                SelectionChange {
                    notice: SelectionNotice::RowRemoved,
                    announcement: Some(announcement),
                    cleared: true,
                }
            }
            Evidence::Unchecked(rows) => {
                let mut begins = false;
                if let Some(selection) = self.selection.as_mut() {
                    begins = !selection.unverified;
                    selection.unverified = true;
                    selection.shared_by = Vec::new();
                }
                self.notice = SelectionNotice::Unverified { rows: rows.clone() };
                SelectionChange {
                    notice: self.notice.clone(),
                    announcement: begins.then(|| Message::selection_unverified(&rows)),
                    cleared: false,
                }
            }
        }
    }

    /// Decides the selection again after an applied or failed answer (a failed
    /// membership query pushes no event, so this reads the model).
    pub fn refresh_selection(&mut self, model: &dyn ReadModel) -> SelectionChange {
        self.decide(model, None)
    }

    /// U5 reported an event (FD S2): `SettingsApplied`, `RowsAdded`,
    /// `RowsRemoved` or `MembershipChanged`. Decides the selection by S3 and
    /// moves a focus whose row was removed.
    pub fn on_event(
        &mut self,
        event: &Event,
        model: &dyn ReadModel,
        view: &Viewport,
    ) -> SelectionChange {
        let before = self.line_key();
        let change = match event {
            Event::SettingsApplied { changed: true } => self.settings_changed(model, view),
            Event::SettingsApplied { changed: false } => SelectionChange::default(),
            Event::RowsAdded { .. } => self.decide(model, None),
            Event::RowsRemoved {
                division,
                remaining,
            } => self.row_removed(*division, remaining, model, view),
            Event::MembershipChanged { rowset } => {
                if *rowset == model.rowset() {
                    self.decide(model, None)
                } else {
                    SelectionChange::default()
                }
            }
        };
        self.refresh_rows(model);
        self.note_line(before);
        change
    }

    /// A successful update with changed settings or range (FD S2, F7): the
    /// selection, the focus and the pending move are cleared; with the browser
    /// focus on the timeline the focus lands again on the new grid.
    fn settings_changed(&mut self, model: &dyn ReadModel, view: &Viewport) -> SelectionChange {
        let had = self.selection.is_some();
        self.selection = None;
        self.notice = SelectionNotice::SettingsChanged;
        self.focus = None;
        self.pending = None;
        self.queued_blocked = None;
        self.last_blocked = None;
        if self.browser_focus {
            self.land_first(model, view);
        }
        SelectionChange {
            notice: SelectionNotice::SettingsChanged,
            announcement: None,
            cleared: had,
        }
    }

    /// A row was removed (FD S2): a focus in it moves to the next row by N5 using
    /// the anchor, else to the preceding row, else it is cleared; its pending
    /// move is invalidated. Then the selection is decided by S3.
    fn row_removed(
        &mut self,
        division: u64,
        remaining: &[u64],
        model: &dyn ReadModel,
        view: &Viewport,
    ) -> SelectionChange {
        let in_row = self
            .focus
            .as_ref()
            .is_some_and(|focus| focus.snapshot.division == division);
        if in_row {
            self.pending = None;
            let index = self.rows.iter().position(|&row| row == division);
            let target = match index {
                Some(index) => remaining.get(index).or_else(|| remaining.last()),
                None => remaining.last(),
            };
            match target {
                Some(&next) => {
                    let anchor = self.anchor(view);
                    self.set_focus(row_landing(model, view, next, anchor.as_ref()), view);
                }
                None => self.focus = None,
            }
        }
        self.decide(model, Some(division))
    }
}
