# Rough Mockups & Concept Visualization — Questions

Reference: the approved intent statement (`../intent-capture/intent-statement.md`), the scope document (`../scope-definition/scope-document.md`) and the intent backlog (`../scope-definition/intent-backlog.md`). The browser viewer shows a shared ruler of bars and beats, aligned rows for beat subdivisions labeled as fractions of a beat, range selection (starting bar and number of bars), pan and zoom from bar overview to single frames, and tick inspection. Keyboard-operable controls, visible focus and a text readout of the selected position are agreed targets. The browser owns navigation, rendering, visible rows and detail per zoom level. The bar-count limit N is still an open browser-design decision.

## Q1. [Designer] How should the viewer's screen be laid out?

Context: the viewer needs the timeline settings (tempo, time signature, sample rate, starting bar, number of bars), the timeline itself and the inspection result. This sets the one-screen or multi-screen shape of the wireframes.

- A. One screen: a settings bar across the top, the timeline canvas filling the middle, and an inspector panel below it
- B. One screen: a settings panel on the left, the timeline canvas on the right, and the inspector below the canvas
- C. Settings in a separate dialog or page, with the timeline as the main screen
- D. Not yet defined
- X. Other (please specify)

[Answer]: A. One screen. Put tempo and its note value, meter and beat grouping, sample rate, **Start bar**, and **Bars to show** in the top settings bar. Give the timeline most of the screen, with a pinned bar-and-beat ruler and row labels. Keep the inspector compact below it so selecting a tick doesn't resize the timeline. (2026-11-30T16:39:30Z, **Mode:** chat)

## Q2. [Designer] How should inspecting a tick work?

Context: the intent says a user can point at or select a tick to see its exact musical position and elapsed time, which rows share it, and how it sits relative to the sample grid. The text readout of the selected position is already an agreed target.

- A. Hovering shows a small tooltip with the position; clicking (or pressing Enter on a keyboard-focused tick) selects it and fills the inspector panel; the selection stays until another is chosen
- B. Only selection, no hover tooltip; the inspector panel is the one place details appear
- C. Hover only, no persistent selection
- D. Not yet defined
- X. Other (please specify)

[Answer]: A. Hover previews. Selection persists. Hover shows a brief position preview. Clicking a tick or pressing Enter on a focused tick selects it and updates the inspector. Panning and zooming preserve the selection. (2026-11-30T16:39:30Z, **Mode:** chat)

## Q3. [Product owner] Which subdivision rows appear, and how does a user choose them?

Context: the scope says any requested whole-number division of a beat span is supported on demand, down to one-frame spacing. The viewer must show a manageable set of rows at once.

- A. A default set of rows (1, 1/2, 1/3, 1/4, 1/5, 1/6) is shown; the user can add or remove any whole-number division through a field, and each row is labeled as a fraction of a beat
- B. A fixed set of rows only, with no way to add others in the first version
- C. All divisions up to a chosen number are shown automatically
- D. Not yet defined
- X. Other (please specify)

[Answer]: X. Start with `1/2`, `1/3`, `1/4`, `1/5`, and `1/6` beat rows. The ruler already shows whole beats. Let users add or remove rows by entering a whole-number division. In an irregular meter, a fine subdivision may fit a long beat group and exceed the resolution of a shorter one. Show the row across the timeline and mark the spans where that division is unavailable. (2026-11-30T16:39:30Z, **Mode:** chat)

## Q4. [Designer] How do users pan and zoom?

Context: the viewer must go from a bar overview down to individual sample frames and stay legible, and all controls must be keyboard-operable.

- A. Mouse wheel and drag on the timeline, plus visible zoom in, zoom out and fit-to-range buttons and a pan scroll bar; keyboard shortcuts for the same actions
- B. Mouse and trackpad gestures only
- C. Buttons and keyboard only, no gestures
- D. Not yet defined
- X. Other (please specify)

[Answer]: A. Drag to pan and zoom around the pointer. Include visible **Zoom in**, **Zoom out**, and **Fit range** controls, a horizontal scrollbar, and keyboard equivalents. Fit range shows the selected `n` bars. Zooming changes the visible detail within that selection. (2026-11-30T16:39:30Z, **Mode:** chat)

## Q5. [Designer] How should positions shared by several rows be shown?

Context: when two divisions reach the same exact point, TimeTravel represents one musical position and names both divisions. The viewer should make this visible without relying on colour alone.

- A. A vertical guide line crosses every row that shares the position, the shared ticks use a distinct shape, and the inspector lists the sharing divisions by name
- B. Only the inspector lists the sharing divisions; the canvas shows nothing special
- C. Colour highlight only
- D. Not yet defined
- X. Other (please specify)

[Answer]: A. Use a vertical guide with distinct markers on matching rows. When a position is selected, align the guide to its exact time and mark the ticks that share it. List those divisions in the inspector so the relationship is clear without relying on color. (2026-11-30T16:39:30Z, **Mode:** chat)

## Q6. [Product owner] What should the inspector show for a selected tick?

Context: the intent names the exact musical position, the elapsed time, which rows share it, and its place relative to the sample grid. The rule for converting a between-frame position to an integer frame address is still open, so the inspector should not claim a rounded frame.

- A. Bar, beat and fraction of a beat; exact position as a fraction; elapsed time from the origin in seconds; the frame it falls on or, for a between-frame position, the two frames it lies between (for example "between frames 3,428 and 3,429"); and the sharing divisions
- B. The same as A, plus the position as a decimal for quick reading
- C. A shorter readout: bar, beat and frame only
- D. Not yet defined
- X. Other (please specify)

[Answer]: A. Show the exact position and its sample relationship. Include bar, beat, fraction of a beat, exact musical coordinate, elapsed time from the origin, and matching divisions. Show **Frame 4,800** for an on-frame position or **Between frames 3,428 and 3,429** for an off-frame position. Keep integer-frame rounding open for contract design. (2026-11-30T16:39:30Z, **Mode:** chat)

## Q7. [Designer] What look, design system and devices should the rough mockups assume?

Context: no brand or design system has been named. The reference machine is the owner's laptop and the browsers are current Chrome, Firefox and Safari.

- A. No existing design system; a plain neutral look with light and dark themes; desktop and laptop screens only for the first version
- B. Light theme only; desktop and laptop screens only
- C. Also keep a tablet layout in mind
- D. Not yet defined
- X. Other (please specify)

[Answer]: A. Neutral desktop and laptop layout. Use one wireframe structure for light and dark themes. Tablet-specific layouts can wait. (2026-11-30T16:39:30Z, **Mode:** chat)

## Q8. [Designer] What accessibility and error behaviours should the mockups show?

Context: the agreed targets are keyboard-operable controls, visible focus and a text readout of the selected position. This question adds what the wireframes should annotate for each screen state.

- A. Annotate heading levels, landmark regions and the keyboard entry point per screen; show tick selection by keyboard; use text contrast suitable for WCAG AA as a design aim (no formal conformance target); and show states for empty, loading, error (for example a tempo or bar count outside the allowed range, or an engine failure) and partial detail
- B. Keep to the agreed targets only; no extra annotations
- C. Not yet defined
- X. Other (please specify)

[Answer]: A. Show keyboard interaction and the relevant states. Annotate how focus enters the timeline, moves between ticks and rows, and selects a tick. Show visible focus and a text inspector that works independently of hover. Aim for WCAG AA text contrast. Include loading, empty, validation error, engine error, and overview states where fine detail is intentionally hidden until the user zooms in. Use the same selected bars in two mockups: an overview with aligned rows, and a close-up of the first beat at 120 quarter-note BPM, 4/4, and 48 kHz, where the `1/6` tick at frame 4,000 and the `1/5` tick at frame 4,800 can be selected separately. Leave the bar-count limit `N` open. (2026-11-30T16:39:30Z, **Mode:** chat)

## Consolidated Summary Confirmation

- Layout: one screen; top settings bar with tempo and note value, meter and beat grouping, sample rate, Start bar and Bars to show; timeline fills most of the screen with a pinned bar-and-beat ruler and row labels; compact inspector below so selecting a tick does not resize the timeline (Q1)
- Inspecting: hover previews briefly; click or Enter on a focused tick selects it and updates the inspector; panning and zooming preserve the selection (Q2)
- Rows: start with 1/2, 1/3, 1/4, 1/5 and 1/6 beat rows (whole beats are on the ruler); users add or remove rows by entering a whole-number division; in irregular meters, spans where a division is unavailable are marked (Q3)
- Navigation: drag to pan, zoom around the pointer; Zoom in, Zoom out and Fit range controls; horizontal scrollbar; keyboard equivalents; Fit range shows the selected n bars and zoom changes detail within it (Q4)
- Shared positions: a vertical guide aligned to the selected time, distinct markers on matching rows, and the sharing divisions listed in the inspector, so colour is not the only cue (Q5)
- Inspector: bar, beat, fraction of a beat, exact musical coordinate, elapsed time from the origin, matching divisions, and Frame 4,800 for an on-frame position or Between frames 3,428 and 3,429 for an off-frame one; integer-frame rounding stays open for contract design (Q6)
- Look and devices: neutral desktop and laptop layout, one wireframe structure for light and dark themes, tablet later (Q7)
- Accessibility and states: annotate how focus enters the timeline, moves between ticks and rows and selects a tick; visible focus and a text inspector independent of hover; WCAG AA text contrast as an aim; show loading, empty, validation error, engine error and overview states where fine detail is hidden until zoom; two mockups on the same selected bars, an overview with aligned rows and a close-up of the first beat at 120 quarter-note BPM, 4/4, 48 kHz where the 1/6 tick at frame 4,000 and the 1/5 tick at frame 4,800 can be selected separately; N stays open (Q8)
- Interaction decisions confirmed at review: keep Update grid and a skip link to the timeline; one layout for light and dark themes with the theme-switch control left for later design; density bands are visual indicators with a prompt to zoom in; the last valid grid stays visible while an update is pending or fails and is labelled as the previous result; the selection is preserved during pan, zoom and failed updates and cleared when changed settings or a changed range are applied successfully (Q9)
- Keyboard path and detail: annotate heading, landmark and keyboard entry point for every screen and state including the irregular-meter example; show a focused tick distinct from the selected tick in the close-up; hover is optional in the flow; arrow keys and Enter select the ticks at frames 4,000 and 4,800 independently; an inset shows adjacent frames 3,999, 4,000 and 4,001 for single-frame zoom; the dense view uses a generic example within the allowed range so no value of N is implied; the irregular-meter example is 7/8 grouped 2+2+3 at 120 quarter-note BPM and 48 kHz with beat spans of 24,000, 24,000 and 36,000 frames, where a 1/30,000 division is 0.8 frames per step in the short groups (unavailable) and 1.2 in the long group (available); all three deferred decisions stay open: N (browser design), integer-frame rounding and wire format (contract design) (Q10)
- Glossary and recovery decisions at the third review (Q11): add a short glossary (tick, subdivision, origin, sample frame, wire format, WebAssembly); one consistent keyboard path where the skip link goes to the timeline and focus starts on the first visible tick in the first visible row; the controls strip is named "Timeline controls"; the walkthrough names the keys for zooming, moving between rows and ticks and selecting, shows [X] when a tick is both focused and selected, and uses the frame labels 4,000 and 4,800 as checkpoints so it works without any nearest-tick rule; on an invalid submission focus goes to the first invalid field and the previous grid stays visible; loading and errors are announced in text; unavailable-span explanations are reachable by keyboard as well as by pointer; N, integer-frame rounding and wire format stay open. The specific key names are the designer's proposal, confirmed with this summary: + and - to zoom, 0 to fit the range, Left and Right between ticks, Up and Down between subdivision rows, Enter to select, all scoped to timeline focus so they do not interfere with editing settings; the skip link focuses the first visible tick in the first visible subdivision row.

Does this all look correct before I generate the artifact?

- Looks correct
- Request changes

[Answer]: Looks correct

## Q9. [Designer] Which interaction choices did you confirm for the viewer?

Context: the first mockups included several interaction choices that were not in the earlier answers (an Update grid action, a skip link, a theme control, density bands, what stays on screen while an update runs or fails, and what happens to the selection). This question records your decision on each.

- A. Confirmed as described in the answer
- B. Change them (say how)
- X. Other (please specify)

[Answer]: A. Keep Update grid and the skip link to the timeline. Use one layout for light and dark themes and leave the theme-switch control for later design. Density bands are visual indicators with a prompt to zoom in. Keep the last valid grid visible while an update is pending or if it fails, and label it as the previous result. Preserve the selection during pan, zoom, and failed updates. Clear it when changed timeline settings or a changed range are applied successfully. (2026-11-30T16:48:13Z, **Mode:** chat)

## Q10. [Designer] How should the mockups show the keyboard path, single frames, the dense view and the irregular meter?

Context: this records the detail you asked for when requesting changes after the first review.

- A. As described in the answer
- B. Change it (say how)
- X. Other (please specify)

[Answer]: A. Complete the keyboard path: annotate the heading, landmark, and keyboard entry point for each screen and state, including the irregular-meter example. In the close-up, show a focused tick distinct from the selected tick. Make hover optional in the user flow. Show how arrow keys and Enter let a user select the ticks at frames 4,000 and 4,800 independently. Add a small inset showing adjacent frames 3,999, 4,000, and 4,001 so the mockup also demonstrates single-frame zoom. Preserve all three deferred decisions: N belongs to browser design; integer-frame rounding and wire format belong to contract design. Replace the 64-bar example with a generic dense view within the allowed range so it does not imply a value for N. Use an exact irregular-meter example: at 120 quarter-note BPM and 48 kHz, 7/8 grouped 2+2+3 has beat spans of 24,000, 24,000, and 36,000 frames. A 1/30,000 division gives 0.8 frames per step in the short groups and 1.2 frames in the long group. Mark it unavailable in the first two groups and available in the third. (2026-11-30T16:48:13Z, **Mode:** chat)

## Q11. [Designer] What glossary, keyboard walkthrough and recovery behaviour should the mockups show?

Context: this records what you asked for when requesting changes after the second review.

- A. As described in the answer
- B. Change it (say how)
- X. Other (please specify)

[Answer]: A. Add a short glossary. A tick marks a position on the grid. A subdivision splits a beat into equal parts. The origin is where timeline time and frame numbering start. A sample frame is one numbered position on the sample clock. The wire format is how grid requests and results are encoded. WebAssembly lets the browser run the Rust engine. Make the keyboard walkthrough repeatable: use one consistent path where the skip link goes to the timeline, where focus starts on the first visible tick in the first visible row. Give the controls strip an accessible name, such as Timeline controls. In the walkthrough, name the keys for zooming, moving between rows and ticks, and selecting. Show [X] when a tick is both focused and selected. Use the frame labels 4,000 and 4,800 as checkpoints so the walkthrough works independently of any nearest-tick rule. Confirm the recovery behaviour: on an invalid submission, focus the first invalid field and keep the previous grid visible. Announce loading and errors in text, and make unavailable-span explanations accessible by keyboard as well as by pointer. Keep N, integer-frame rounding, and wire format open. The person then confirmed the proposed keyboard shortcuts, scoped to timeline focus so they do not interfere with editing settings: + and - to zoom, 0 to fit the range, Left and Right to move between ticks, Up and Down to move between subdivision rows, and Enter to select. The skip link focuses the first visible tick in the first visible subdivision row. (2026-11-30T17:00:26Z, **Mode:** chat)
