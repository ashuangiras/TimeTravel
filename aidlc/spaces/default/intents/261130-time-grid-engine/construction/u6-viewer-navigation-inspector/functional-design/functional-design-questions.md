# Functional Design Questions — u6-viewer-navigation-inspector

Reference: the unit definition (`../../../inception/units-generation/unit-of-work.md`, U6), stories US7.2 to US7.5 and criteria AC7.2.3, AC7.3.3 to AC7.3.5, AC7.3.7, AC7.4.1 to AC7.4.5, AC7.5.1, AC7.5.3 and AC7.5.7, requirements FR7.5 to FR7.9, the refined mockups and interaction specification (`../../../inception/refined-mockups/`), the component `Navigation` (`../../../inception/domain-design/components.md`), the finished U5 design (`../u5-viewer-session-and-timeline/functional-design/`, especially R4, R4a, T6, T9, T12 and "Read model for U6"), and the code on `main` at `f2c94bf` (`crates/timetravel-viewer-core/src/navigation.rs`, `viewer.rs`, `inspector.rs`, `session.rs`; `crates/timetravel-viewer/src/app.rs`). The carry-forward notes of `cbb8a61` are applied.

Settled already, so not asked again:
- **Direction of the interface.** U6's `Navigation` supplies focus, selection and the selection-cleared notice, and calls U5's operations (`zoom_at`, `pan_quarter`, `home`, `end`, `fit_range`). It reads only through the read model. U5 draws what it is given. No U5 code calls U6 code.
- **The keys** (interaction spec, Keyboard Map): Left and Right, Up and Down, Enter, `+`, `-`, `0`, Shift+Left, Shift+Right, Home and End. They work only while the timeline has the browser's focus, so typing `+`, `-` or `0` in a settings field is just a character (AC7.3.7). Shift+Left and Shift+Right pan by a quarter of the visible span; Home and End go to the range edges; panning past an edge leaves the view unchanged.
- **Focus never changes the selection.** Moving the focused tick only moves the bracket and the focus line. Enter on a focused tick, or a click on a tick, selects it. A pan, a zoom, a pending or failed update and a window load keep the selection.
- **U1's behaviour is preserved.** The Up and Down landing rule (the same exact position if the new row has it, else the new row's first visible tick), the click tolerance, the Q9 path (frames 4,000 then 4,800, 800 apart) and every U1 key and click test stay as they are. The interim port from U5 is replaced by the real design, and its tests move with it.
- **Selection after a successful update with changed settings or range:** cleared, and the inspector says "Nothing selected yet." After a row removal there are three outcomes: kept while a remaining row reaches the position; cleared only when the engine's own membership says no remaining row reaches it; retained as unverified, naming the rows that could not be checked, when none is known to reach it. `MembershipChanged` carries the row-set number, and U6 ignores one with an older number. A window fetch, an eviction or a failed query alone never clears it.
- **Rows with no visible ticks** (a density band, a waiting, over-budget or load-failed row) are stops that carry the row's text, as the specification says (RM3, RM11). A density band has no stops of its own; Left and Right do nothing there and the text reads "zoom in to see ticks".
- **Skip link:** Enter on it moves focus to the first visible tick of the first row that has one (frame 0 on the 1/2 row in the default grid).
- **The focus line** is a polite live region that changes only when focus moves, so a screen reader reads it once. A key that moves nothing (the last tick of a row, a band) adds no announcement.
- **Unverified checks stay unverified until run:** Safari, VoiceOver, the three Firefox checks (AX-15, AX-27/28, AX-29), module-worker support in Firefox and Safari, a real trap outside headless Chrome and Node, and normal non-headless windows. U6's keyboard checks run in headless Chrome and are reported as such.

Six choices are left.

## Q1. [Architect] What does Right or Left do when the next tick of the row is not loaded?

Context: the viewer holds only some windows of the grid (up to eight tiles plus the pinned one). A person pressing Right on the last loaded tick of a row has no next tick to move to yet. The interim port from U5 does nothing in that case, which would leave a keyboard user stuck at a window edge on a 1,000-bar range. The engine returns only whole bars, so the next stop is in the next bar. A request is one live call at a time (U5), so the answer can take a few frames.

- A. **The move waits for the data and then completes.** The key moves the view just far enough that the next bar is wanted (the planner loads it), shows "Loading ticks ..." through U5's existing status line, and when the window arrives the focus moves to the next stop and the view follows it with a 24 CSS pixel margin. Pressing any other key meanwhile replaces the waiting move; a failed load leaves the focus where it was and shows U5's existing failure text. At the very last tick of the range nothing happens. Recommended
- B. **Two presses.** The first press only moves the view to the boundary and starts the load; the focus stays. The second press, once the data is there, moves the focus. Simpler to build, but a keyboard user has to repeat the key and cannot tell whether the first press worked.
- C. **No move** (what U5 does today). The user pans with Shift+Right until the window loads, then presses Right. Not acceptable for a 1,000-bar range, so listed only to be rejected.
- X. Other (please specify)

[Answer]: A. One press completes the move when the next stop loads. Keep focus at its original stop while waiting. A newer navigation action, timeline blur, changed settings, or removal of the focused row invalidates the pending move. A late or failed response must leave focus and selection alone. (2026-12-02, **Mode:** chat)

## Q2. [Architect] What does the focus hold when its tile is no longer loaded?

Context: the focused tick is remembered by its identity (bar, beat group, fraction). After a long pan with the pointer, or after a window load that evicts old tiles, the tile that held the focused tick can be gone. The interaction spec says a focused tick that scrolls out of view stays logically focused and the next arrow key moves from it, but moving from it needs its exact time, and the identity alone does not give that without the tile.

- A. **The focus keeps a small copy of what it needs:** the row, the exact time, the identity and the text of the focus line. The focus line keeps describing it, the next arrow key moves from that exact time (loading as in Q1), and nothing is announced when the tile is evicted. The copy is dropped when the focus moves, when a successful changed update replaces the grid, or when the row is removed (then the rule for a removed row applies). Recommended
- B. **The focus moves to the first visible tick of its row** when its tile is gone (the interim rule). Nothing extra is stored, but the focus text changes without the person pressing anything, and the next key starts from somewhere they did not choose.
- X. Other (please specify)

[Answer]: A. Keep the small snapshot with the row, exact position, identity, and focus text. Eviction alone produces no announcement. (2026-12-02, **Mode:** chat)

## Q3. [Design] How is an unavailable span reached and explained by keyboard (AC7.2.3)?

Context: in 7/8 grouped 2+2+3 at 120 quarter-note BPM and 1,500 Hz, a 1/1,000 row has steps of 0.75, 0.75 and 1.125 frames, so groups 1 and 2 are unavailable and group 3 has ticks. The specification makes each unavailable span a stop on the row: Right from the previous stop goes to group 1's span, then group 2's span, then the first tick of group 3. U5 already draws the hatched spans and puts the same words in the row's accessible description. U6 adds the stop and the words on focus. A span is not a tick, so it has no frame to select.

Proposed focus line for a span: "Keyboard focus: 1/1000 beat row, beat group 1, frames 0 to 749: unavailable. One step is 0.75 frames, less than one frame, so no tick is shown." The same text appears for a pointer user on hover (Q6) and in the row's description.

- A. **The focus line carries the explanation; Enter on a span does nothing and says nothing.** The explanation is in the live region once, when the focus lands. Nothing is selected, so the inspector's selected tick is untouched. Recommended
- B. As A, and Enter adds a polite status line: "This is an unavailable span, not a tick. Nothing was selected." More explicit, but the person hears the explanation twice.
- C. **Enter on a span selects it** and the inspector describes the span. Rejected as a recommendation: it would replace the selected tick, which breaks "focus and selection are separate" and the retained-selection rules.
- X. Other (please specify)

[Answer]: A. Make each span a keyboard stop in timeline order. Announce its explanation when focus lands. Enter leaves the selection untouched. Verify the path through both unavailable spans to the first tick in group 3. (2026-12-02, **Mode:** chat)

## Q4. [Design] How does the retained-as-unverified selection look and sound?

Context: you accepted a text-only indication in U5 (the board line "Selection kept. Not yet checked whether 1/24000 beat reaches the selected tick.") and asked for the inspector status in U6. When a removal leaves no row known to reach the selected position, U5 draws no marker and no guide line, because no remaining row has a tick there. The selected position itself (frame 12,000 in the worked example) is still known from the pinned tile.

Proposed inspector wording, below the selected tick's lines: "Unverified. The engine has not confirmed that a remaining row reaches this position. Not checked: 1/24000 beat. This is decided again when the engine answers." When the rows that could not be checked are resolved, the line disappears: silently if a row reaches the position, with "Row 1/5 beat removed. Selection cleared." through the existing notice if none does.

- A. **Text only,** as proposed: the inspector line, plus one polite announcement when the state begins (U5's existing line) and none when it is decided again with the same rows. Smallest change; a sighted user sees no mark on the timeline for it. Recommended
- B. **Text plus a dashed vertical guide line** at the retained position, labelled in the inspector ("shown as a dashed line"). Gives sighted users a cue that is not colour alone. It adds one drawing shape to U5's drawing plan.
- X. Other (please specify)

[Answer]: A. Inspector text and one polite announcement, with no timeline marker. Name the unchecked rows. If a row cannot be queried within the viewer budget, explain that limit without promising an answer is on the way. (2026-12-02, **Mode:** chat)

## Q5. [Design] What do `+`, `-` and `0` anchor on when the focused tick is not in view?

Context: the specification says keyboard zoom keeps the focused tick in view and acts around the focused tick, or around the view centre when nothing is focused. It does not say what happens when the focused tick has scrolled out of view (it stays logically focused, Q2), or when the focus is on a span or a row's status instead of a tick. The pointer wheel anchors on the pointer; the buttons anchor on the focus (U5 T6).

- A. **Anchor on the focus, bringing it into view.** On a tick: that tick. On a span: its midpoint. On a row status or when nothing is focused: the view centre. If the focused tick is out of view, the first `+` or `-` brings it into view at its exact time before zooming, so zoom never leaves the focus off screen. `0` fits the selected range and keeps the focus logically. Recommended
- B. **Anchor on the view centre whenever the focus is out of view.** The focus stays off screen after zooming, and the next arrow key brings it back. The view stays where the person left it, but zooming can no longer be followed by the focus.
- X. Other (please specify)

[Answer]: A. Anchor `+` and `-` on the exact focused tick or span midpoint, bringing it into view as part of the same action. Use the viewport centre for a row-status stop or when there is no focus. `0` fits the full selected range and preserves logical focus. (2026-12-02, **Mode:** chat)

## Q6. [Design] What is the hover preview, and how does a pointer user reach the span explanation?

Context: AC7.4.5 says a brief preview may appear on hover and everything it shows must also be available without hover, so it is optional. The specification also says an unavailable span is explained on hover as well as on focus. U5 publishes no hover events today (T12), and the pointer's click on a span already publishes `Hit::Span`. Hover costs one hit test per animation frame while the pointer moves; the 60 FPS workloads stay as separate measured targets.

- A. **A small text preview next to the pointer** for a tick (bar, beat and fraction, frame or the two frames) and for an unavailable span (the explanation of Q3). It is not announced (it is hidden from assistive technology, and the same words are in the inspector and the focus line), it disappears on leave, press, key or wheel, and a click on a span moves the focus to it so the explanation is read the same way as by keyboard. Recommended
- B. **No hover preview in this release.** The inspector and the focus line carry everything; a click on a span still moves the focus to it. Fewer moving parts, and AC7.4.5 stays met because the preview is optional.
- X. Other (please specify)

[Answer]: A. Use the brief, unannounced preview. Keep the same information available through focus or selection. Clicking an unavailable span moves focus to it and leaves the selection intact. (2026-12-02, **Mode:** chat)

## Consolidated Summary Confirmation

Does this all look correct before I generate the artifact?

- Looks correct
- Request changes

[Answer]: Looks correct