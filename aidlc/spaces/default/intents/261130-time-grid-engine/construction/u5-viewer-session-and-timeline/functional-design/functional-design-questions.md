# Functional Design Questions — u5-viewer-session-and-timeline

Reference: the unit definition (`../../../inception/units-generation/unit-of-work.md`, U5), the stories US7.1 to US7.5, the requirements FR7.1 to FR7.11 and NFR3 to NFR6, the refined mockups and interaction specification (`../../../inception/refined-mockups/`), the components `SettingsForm`, `GridSession`, `Messages` and `TimelineView` (`../../../inception/domain-design/components.md`), the contract limits (`../../../inception/contract-design/contract-summary.md`), and the viewer code U1 left behind (`crates/timetravel-viewer-core`, `crates/timetravel-viewer`).

Settled already, so not asked again:
- **Interface direction.** U6's `Navigation` supplies focus, selection and the selection-cleared notice. U5 draws what it is given and owns the notice input (and the wording "Nothing selected yet"). No U5 code calls U6 code, and U5's tests use supplied state.
- **Selection after a row change (RM11, to be written into FR7.9 and AC7.2.2 together).** A row change is not a change of settings or range. The selection is kept while some remaining row reaches the selected position, and cleared (with the inspector text "Nothing selected yet. The row for the selected tick was removed.") when none does.
- **Update grid stays enabled and keeps focus while its request is pending** (your earlier decision); its text reads "Updating ...". Only the latest numbered submission may change the result or status. This replaces the "disabled while pending" wording in the settings table of the interaction specification, and the spec text will be corrected to match.
- **Add row refusals happen in the viewer, before any engine call:** a value that is not a whole number of 1 or more (0, negative, fractional, text) gets "That row was not added. Enter a whole number of 1 or more."; a division already shown gets "Row 1/7 beat is already shown."; the rows do not change.
- **Row changes apply to the displayed grid with its last applied settings**, one at a time. A failed row change keeps the previous rows and selection and shows the engine's message and code.
- **"Previous result" is a text label on a solid border, with the grid drawn at 75% strength.** U1 has no such state yet (it is built here). On first open, and when the first update is pending or fails, there is no label.
- **Bars to show:** 0 is refused whatever N is, with a plain message naming the rule. The upper limit is the value decided in Q1.
- **Frame rounding, wire format and engine limits are the contract's** (version `0.1`): bar count at most 10,000, at most 200,000 positions, response at most the engine's own limits. The viewer does not change them.
- Browser checks that were never run (Safari, VoiceOver, three Firefox checks, a real trap outside Node, normal non-headless windows) stay **unverified**.

Six choices are left. The first one is the pair you asked me to bring here: the bar-count limit N and the viewer's request budget.

## Q1. [Architect] What is N, and how does the viewer keep each engine request small?

Context: your B2 decision was that a 54 to 60 MB response is too large for routine viewer interaction, so the viewer should ask for bounded windows and fetch finer detail on demand. What we measured: the default rows (divisions 2 to 6, 4/4) give about 60 positions per bar and about 12.6 KB per bar (the committed two-bar example is 26.7 KB). So 100 bars is about 1.3 MB and 1,000 bars is about 13 MB. A row such as 1/24,000 adds 96,000 positions per 4/4 bar on its own. The 50 ms p95 target (typical request) and 60 FPS (pan and zoom) are measurements, not gates.

The viewer can estimate the number of positions before calling the engine, without any engine code: bars × beats per bar × the sum of the row divisions. That estimate is an upper bound (shared positions are counted more than once), so a request it allows never exceeds the budget, and the engine's own 200,000-position limit stays as the backstop.

- A. **One bounded request, small N.** N = 101, so Bars to show is 1 to 100. The request budget is **10,000 estimated positions** (about 2.3 MB at most), checked before Update grid and before Add row. A request over the budget is refused in the viewer with a plain message that says what to change ("This would draw about 30,000 ticks, more than the 10,000 this viewer shows at once. Show fewer bars or remove a row."). Pan, zoom and Fit range never call the engine; everything in the range is already loaded. Simple, and every case has a measured size. The largest range you can look at is 100 bars. Recommended
- B. **Windows fetched on demand, larger N.** N = 1,001, so Bars to show is 1 to 1,000. Each engine request still stays within the 10,000-position budget, but only a window of bars (the visible part plus a margin) is requested. Pan and zoom call the engine again when the visible part leaves the loaded window, each as a numbered request with latest-wins. At a wide view a row whose ticks would be closer than the density threshold is drawn as a density band worked out from the division alone, with no ticks loaded; ticks are fetched when the view is close enough to see them. This is the design you described in B2. It adds engine calls on pan and zoom, a loaded-window state, and rules for the selection and focus across windows, so it is a larger unit.
- C. **As B, with N = 10,001** (the engine's own maximum), so the viewer never refuses a range the engine would accept.
- X. Other (please specify)

[Answer]: B. N = 1,001, so Bars to show is 1 to 1,000. Conservative cap of 10,000 estimated subdivision positions per viewer request, with bounded windows and exact detail fetched on demand. Reuse loaded data while it covers the view, coalesce rapid pan and zoom events, ignore stale responses. The public engine limit stays 200,000. 2.3 MB is an estimate: measure response sizes during U5. (2026-12-01T19:58:18Z, **Mode:** chat)

## Q2. [Design] When does a row turn into a density band?

Context: the interaction specification proposes a row switches to a band when neighbouring ticks in its visible part would be closer than 4 CSS pixels, so the ticks do not merge into a solid line. The band carries the prompt "zoom in to see ticks". Other rows keep their ticks. A CSS pixel is the browser's layout unit, so the same rule applies on ordinary and high-density displays. When the beats are that close, the ruler shows bar labels only. This closes AC7.3.6 and AC7.5.8.

- A. **4 CSS pixels**, as proposed. Recommended
- B. 6 CSS pixels. Fewer crowded ticks; bands appear earlier.
- C. 3 CSS pixels. More ticks stay visible; adjacent ticks may be hard to tell apart.
- X. Other (please specify)

[Answer]: A. 4 CSS pixels per row. Dense, unavailable and not-yet-loaded detail stay visually and textually distinct. Include the case where a single bar of a fine row exceeds the viewer budget: show that limit explicitly and specify what zooming can recover with the current bar-based contract. A window fetch or eviction never clears a valid selection. (2026-12-01T19:58:18Z, **Mode:** chat)

## Q3. [Design] How do drag and the wheel move the view?

Context: today U1 has no panning: the origin is always the range start, and zoom halves or doubles the visible span (kept between one beat and the whole range). The viewer must keep exact positions: the origin is an exact fraction, and the viewer subtracts it from each tick before converting to pixels. The keyboard and the buttons already change the view by exact steps (zoom in or out by a factor of two; Shift+Left and Shift+Right by a quarter of the visible width; Home and End to the edges).

- A. **Wheel notches use the same factor-of-two steps as the buttons, anchored on the pointer; a drag moves the origin by the exact distance the pointer moved (pixels × visible span ÷ width, kept as an exact fraction).** Panning stops at the range edges (no overscroll), and the view never leaves the selected range. Every view the pointer reaches is also reachable from the keyboard, so tests can check both against the same values. Recommended
- B. Smooth zoom: the wheel scales by the amount scrolled (any factor), anchored on the pointer; drag as in A. Feels smoother, but views are no longer on the same steps as the keys, and tests must work with arbitrary fractions.
- C. As A, and a drag past an edge bounces back with a short animation. Nicer, but it adds animation that tests and the 60 FPS target must account for.
- X. Other (please specify)

[Answer]: A. Pointer-anchored factor-of-two wheel zoom, drag panning, clamping at the range edges. The approved keyboard path is preserved. Viewport math stays stable far from the origin by subtracting the exact origin before converting to pixels. (2026-12-01T19:58:18Z, **Mode:** chat)

## Q4. [Product] How many rows can be shown, and what happens when the limit is reached?

Context: the engine accepts up to 64 divisions as supplied. The page lays out one row per division and the timeline has a fixed height (the inspector is a fixed 132 CSS pixels so selecting never resizes the timeline). U1 shows five fixed rows. The request budget in Q1 already limits how fine the rows can be, but not how many there are.

- A. **12 rows at most.** Add is refused with "That row was not added. At most 12 rows can be shown. Remove one first." and the rows do not change. The timeline layout is designed for up to 12 rows. Recommended
- B. **64 rows**, matching the engine. The timeline grows taller, and the page scrolls vertically past a limit.
- C. No limit in the viewer except the request budget in Q1; the engine's 64-division limit remains the backstop and its message is shown.
- X. Other (please specify)

[Answer]: A. Cap the viewer at 12 rows. (2026-12-01T19:58:18Z, **Mode:** chat)

## Q5. [Quality] What happens when someone chooses Add or Remove while an update is pending?

Context: your earlier note says row changes are one at a time and paused while a grid update is pending. The interaction specification says the row controls "stay enabled" while a row change is in progress. A disabled button also drops out of the Tab order and may not be announced, which matters for keyboard-only and screen-reader use (AC7.1.3).

- A. **The controls stay enabled and focusable. Activating Add or Remove while an update or another row change is pending does nothing to the rows and announces "Please wait. The grid is still updating."** No row change is queued. Recommended
- B. The controls are marked disabled while pending (they drop out of the Tab order). Simple to see, harder to find with the keyboard and screen reader.
- C. The change is queued and applied when the current request finishes. Nothing is lost, but it can apply a row change the person has forgotten, to a grid that has since changed.
- X. Other (please specify)

[Answer]: A. While an update is pending, Add and Remove stay focusable, announce "Please wait. The grid is still updating." on activation and leave the row set as it is. Update grid stays enabled and only the latest submission is applied. (2026-12-01T19:58:18Z, **Mode:** chat)

## Q6. [Architect] How does a screen reader meet the timeline canvas?

Context: the canvas cannot be read by a screen reader, so everything it shows must also exist as text. The checklist leaves the pattern to this stage. The requirement is fixed: a full keyboard path, and the focused and selected tick always described as text in the inspector (NFR6). U6 owns the focus and selection logic; U5 provides the element and the markup it sits in.

- A. **One focusable canvas element**, with a name ("Timeline"), a description that points to the inspector's focus line, one Tab stop, and the keys handled by the page. The inspector's focus line is a polite live region that changes only when focus moves, and the status area announces updates. No per-tick page elements. Fast to draw at 60 FPS and the pattern the mockups already assume. Recommended
- B. A hidden list of the visible ticks in the page that mirrors every row, with the active tick shown as the list's active item. Screen readers can browse every tick, but the page then holds hundreds of elements that must be rebuilt on every pan and zoom, which puts the 60 FPS target at risk.
- C. A hidden grid with only the focused row's ticks as elements. A middle course, with its own rules for loading and unloading rows.
- X. Other (please specify)

[Answer]: A. One named timeline Tab stop with accessible instructions and a polite focus announcement, avoiding duplicate announcements when the timeline receives focus. U5 provides the rendering and accessibility hooks for U6's full tick navigation and selection. The outstanding browser and VoiceOver checks stay unverified until run. (2026-12-01T19:58:18Z, **Mode:** chat)
