# Refined Mockups & UX Design — Questions

Reference: the approved rough mockups (`../../ideation/rough-mockups/wireframes.md` and `user-flow.md`), the approved user stories (`../user-stories/stories.md`), the requirements (`../requirements-analysis/requirements.md`) and the team practices (`../practices-discovery/team-practices.md`). The rough mockups settled the layout, the keyboard shortcuts, focus versus selection, the state transitions and the irregular-meter example. This stage turns them into mockups, an interaction specification, a design-system mapping and an accessibility checklist for the viewer. The questions below settle only what the earlier stages left open for browser design. The bar-count limit N, integer-frame rounding and the wire format are not decided here unless a question below says so.

## Q1. [Designer] In what form should the refined mockups be delivered?

Context: the rough mockups are plain-text sketches. The refined ones should show real proportions, labels, states and the exact wording of messages, for each user story of the viewer (US7.1 to US7.5, and the recorded-response mode of US6.3). The team's toolchain must be open source and free of paid services.

- A. Markdown with plain-text screen layouts, one per screen and state, plus tables for labels, messages and measurements (the same format as the rough mockups, no new tools)
- B. Markdown as in A, plus a static HTML and CSS mock-up of the main screen that can be opened in any browser, so the owner can see real type, spacing and the focus and selection markers
- C. Not yet defined
- X. Other (please specify)

[Answer]: B. Use Markdown for the screen states, labels, and measurements, plus a static HTML/CSS mockup of the main screen. Show the overview and close-up with the same selected bars so the ruler, row alignment, focus, and selection are easy to compare. (2026-11-30T18:12:23Z, **Mode:** chat)

## Q2. [Designer] Which keys pan the timeline by keyboard?

Context: pan by drag and the scrollbar are settled, and so are the other timeline keys (+ and − zoom, 0 fits the range, Left and Right move between ticks, Up and Down move between rows, Enter selects). The requirements need keyboard panning but leave the keys open for browser design. The keys work only while focus is on the timeline. Panning keeps the focused and selected ticks as they are, and it stops at the selected range boundary.

- A. Shift with Left and Right pans by a part of the visible width (for example a quarter of it); Home and End jump to the start and the end of the range
- B. Page Up and Page Down pan by one visible width; Home and End jump to the start and the end of the range
- C. Both A and B, so either set of keys works
- D. Not yet defined
- X. Other (please specify)

[Answer]: A. `Shift+Left` and `Shift+Right` pan by a quarter of the visible width. `Home` and `End` move the view to the selected range's edges. Apply these shortcuts while the timeline has focus and preserve the selected tick and inspector. (2026-11-30T18:12:23Z, **Mode:** chat)

## Q3. [Designer] Where does keyboard focus land after Up or Down moves it to another row?

Context: rows are aligned but their ticks are at different positions, so moving to another row needs a rule. The acceptance walkthrough uses the frame labels 4,000 and 4,800 as checkpoints, so it does not depend on this rule. The rule shapes how predictable the keyboard feels. An unavailable span can also take focus so its explanation can be read.

- A. The tick nearest in time to the tick that had focus (the earlier one if two are equally near); if the row has no tick in view, the first visible tick of that row
- B. Always the first visible tick of the new row
- C. The tick at the same position if the row has one, otherwise the nearest one
- D. Not yet defined
- X. Other (please specify)

[Answer]: X. Move to a tick at the same exact position if the new row has one. Otherwise, focus its first visible tick. If the row has no visible ticks, focus its label or status so the user can read why and continue with Up or Down. The selected tick stays selected until Enter is pressed on another tick. (2026-11-30T18:12:23Z, **Mode:** chat)

## Q4. [Designer] When does a row switch from ticks to a density band?

Context: ticks too close together to draw are replaced by a density band with a prompt to zoom in. The stories deliberately leave the threshold to browser design. The band is a visual indicator only, and the ticks are never lost: zooming in shows them again.

- A. When the gap between neighbouring ticks in a row would be under 4 screen pixels, the row (not the whole timeline) shows a band; other rows still show ticks
- B. A larger gap, under 8 screen pixels, so ticks are always easy to tell apart
- C. One threshold for the whole timeline: if any row is too dense, every row shows a band
- D. Not yet defined
- X. Other (please specify)

[Answer]: A. Use 4 CSS pixels as the proposed threshold. A row switches to a density band when neighbouring ticks in its visible portion are closer than that. Other rows keep their ticks. The band prompts the user to zoom in. (2026-11-30T18:12:23Z, **Mode:** chat)

## Q5. [Product owner] Should the bar-count limit N be decided in this stage?

Context: Bars to show is a whole number from 1 through N − 1. N is owned by browser design, and the mockups currently say "N is still to be decided". A number lets the message wording and the invalid-value example become concrete, and it limits how much a single request can ask of the engine and the canvas. The engine's own size limits are decided separately in contract design.

- A. Keep N open here; the mockups keep the wording "a whole number of bars from 1 through N − 1" and Functional Design decides N
- B. Decide N now; I will give the number, and the mockups and messages use it
- C. Not yet defined
- X. Other (please specify)

[Answer]: A. Keep N open for Functional Design. Use examples that leave its value open. (2026-11-30T18:12:23Z, **Mode:** chat)

## Q6. [Designer] How should the viewer look: type, colour and spacing?

Context: there is no existing design system or component library; the viewer is built with Leptos and Canvas 2D. The mockups must still show how it looks. One layout serves light and dark themes, and the theme-switch control is left for later. Text contrast aims at WCAG AA (a design aim, not a pass or fail check). Status is never shown by colour alone.

- A. A small set of design tokens defined in the mapping document: the system font stack with a monospaced font for frame numbers and positions, a few spacing steps, and named colour roles (text, background, row, tick, selected, focused, unavailable, previous result, error), each with a light and a dark value that follows the system theme setting; every colour role also has a marker, pattern or text cue
- B. The same as A, but light only for the first version, with dark values listed for later
- C. Not yet defined
- X. Other (please specify)

[Answer]: A. Use a system font stack and a monospaced font for frame numbers. Define a small set of spacing and color values for light and dark themes, following the system preference. Distinguish keyboard focus, selection, shared positions, and unavailable spans with shape, pattern, or text as well as color. (2026-11-30T18:12:23Z, **Mode:** chat)

## Q7. [Designer] What screen sizes does the layout support?

Context: the rough mockups cover desktop and laptop screens only, and tablet layouts are out of scope for the first version. The reference laptop is a MacBook Pro. A timeline with several rows and readable labels needs a minimum width.

- A. Laptop and desktop windows of 1024 pixels wide and up; below that width the page keeps its layout and scrolls sideways, with no separate small-screen design
- B. 1280 pixels wide and up, and below that a plain message says the window is too narrow
- C. Not yet defined
- X. Other (please specify)

[Answer]: A. Target desktop windows 1024 CSS pixels wide and up. Below that, preserve the layout with page-level horizontal scrolling so the controls remain reachable. (2026-11-30T18:12:23Z, **Mode:** chat)

## Q8. [Designer] How should recorded-response mode (US6.3, should have) appear in the viewer?

Context: recorded grid responses let the layout, zoom and navigation be developed and checked against the same contract. A person using the viewer should never mistake a recorded grid for a live one. Persistence between visits and shareable links are outside the first version.

- A. No control for ordinary users. A developer setting at build or start-up time turns it on, and while it is on a visible banner reads "Recorded response: <name>" above the timeline and in the inspector area
- B. A visible switch in the settings bar so anyone can choose between live and recorded responses
- C. Not yet defined
- X. Other (please specify)

[Answer]: A. Keep it a developer setting at build or startup. When enabled, identify the recorded response above the timeline and in the inspector so its origin is clear. It stays Should have. (2026-11-30T18:12:23Z, **Mode:** chat)

## Q9. [Designer] How should an engine error be shown?

Context: when the engine cannot compute a grid, the viewer shows its plain-language reason and keeps the previous result if there is one. The engine also gives each error a stable code, which the contract fixes later. Showing the code helps when someone reports a problem or compares the viewer with the command line.

- A. Show the plain-language message first and the stable code after it as text ("Code: ..."), both announced as text; keep the previous result when there is one
- B. Show the plain-language message only; the code goes to the browser console
- C. Not yet defined
- X. Other (please specify)

[Answer]: A. Show and announce the plain-language message first, then the stable error code. If a previous grid exists, keep it visible and label it Previous result. Preserve its selection. (2026-11-30T18:12:23Z, **Mode:** chat)

## Q10. [Designer] Should I settle the remaining small notes from the rough mockups as I go?

Context: the reviews of the rough mockups left a few small items for this stage: where focus goes in each accessibility note, the Screen 4 row label ("1/30,000 of a group") and the midpoint in group 3, and plain-language definitions for terms such as landmark, heading level, WCAG AA and BPM (beats per minute).

- A. Yes. Settle them in the mockups and the accessibility checklist, and add the plain-language definitions to a short glossary at the top of `mockups.md`
- B. Settle them, but list only the ones that change a design decision
- C. Not yet defined
- X. Other (please specify)

[Answer]: A. Resolve the focus wording, use 1/2 beat consistently, and center the midpoint marker in the third group of the 7/8 example. Add the plain-language glossary at the top of mockups.md. (2026-11-30T18:12:23Z, **Mode:** chat)

## Q11. [Designer] Which findings from the product lead's review should be fixed, and how?

Context: the review of the first draft found one major and ten minor findings (R-01 to R-11). The major one is that the stories require removing a subdivision row but the mockups show no way to do it. The owner asked for that to be fixed and for the consistency findings to be resolved in the same pass.

- A. Fix all findings as the review suggested
- B. Fix only the major finding
- X. Other (please specify)

[Answer]: X. Fix R-01 to R-11 with the owner's own wording. Removing a row (R-01): each subdivision row gets a keyboard-accessible Remove control named for its division, such as "Remove 1/5 beat row"; Add and Remove apply directly to the displayed grid using its last applied timeline settings; before the first grid, they configure the rows for the next Update grid; the selected position is kept if a remaining row still reaches it, otherwise it is cleared and the inspector is updated; if a row change fails, the previous rows and selection are kept and the agreed error message and code are shown. Focus and selection (R-02 to R-06): in the walkthrough, Up from the selected 1/6 tick moves to frame 0 on the 1/5 row, Right moves to 4,800, and Enter selects it; frame 4,000 is the selected position in both the overview and the initial close-up, then selection changes to 4,800; each readout sits beside its view; the same focus and selection markers are used in Markdown and HTML, including the taller selected tick and the horizontal scrollbar; the documents say where focus goes after a validation failure, an engine failure and a successful update; if a focused row is removed, focus moves to the next row, then the preceding row, or the Add control if needed. Supporting details (R-07 to R-11): one message list, including invalid tempo and sample rate; text colours are distinguished from graphic roles, and the "Previous result" label plus a border keep the old grid readable; add sketches for keyboard selection of bar 2 and for panning up to a range edge; if a recorded response does not match the request, say so and stay in recorded mode; link the glossary from the interaction and accessibility documents and define "canvas" and "live region" in plain language. N, integer-frame rounding and the wire format stay open. (2026-11-30T18:29:31Z, **Mode:** chat)

## Consolidated Summary Confirmation

- Deliverables: Markdown for the screen states, labels and measurements, plus a static HTML and CSS mock-up of the main screen; the overview and the close-up use the same selected bars so the ruler, row alignment, focus and selection are easy to compare (Q1)
- Keyboard panning: Shift+Left and Shift+Right pan by a quarter of the visible width; Home and End move the view to the selected range's edges; they work while the timeline has focus and keep the selected tick and the inspector (Q2)
- Focus between rows: Up or Down moves to the tick at the same exact position if the new row has one, otherwise to its first visible tick; if the row has no visible ticks, focus goes to its label or status so the reason can be read and Up or Down continues; the selected tick stays selected until Enter is pressed on another tick (Q3)
- Density bands: a row switches to a band when neighbouring ticks in its visible portion are closer than 4 CSS pixels; other rows keep their ticks; the band prompts the user to zoom in (Q4)
- Bar-count limit N stays open for Functional Design; the examples leave its value open (Q5)
- Look and feel: a system font stack with a monospaced font for frame numbers, a small set of spacing and colour values for light and dark themes that follow the system preference, and focus, selection, shared positions and unavailable spans distinguished by shape, pattern or text as well as colour (Q6)
- Screen sizes: desktop windows 1024 CSS pixels wide and up; below that the layout is kept and the page scrolls sideways so the controls stay reachable (Q7)
- Recorded-response mode: a developer setting at build or start-up, with the recorded response identified above the timeline and in the inspector; it stays Should have (Q8)
- Engine errors: the plain-language message first, then the stable error code, both announced as text; a previous grid stays visible labelled Previous result with its selection kept (Q9)
- Small notes: the focus wording is resolved, 1/2 beat is used consistently, the midpoint marker is centred in the third group of the 7/8 example, and a plain-language glossary is added at the top of mockups.md (Q10)
- Still open for later stages: N (Functional Design), integer-frame rounding and the wire format (contract design)
- Review changes: each subdivision row gets a keyboard-accessible Remove control named for its division (for example "Remove 1/5 beat row"). Add and Remove apply directly to the displayed grid using its last applied timeline settings; before the first grid they configure the rows for the next Update grid. The selected position is kept if a remaining row still reaches it, otherwise it is cleared and the inspector updated; a failed row change keeps the previous rows and selection and shows the agreed message and code. If a focused row is removed, focus moves to the next row, then the preceding row, or the Add control. In the walkthrough, Up from the selected 1/6 tick moves to frame 0 on the 1/5 row, Right moves to 4,800 and Enter selects it; frame 4,000 is selected in both the overview and the initial close-up, then selection changes to 4,800, with each readout beside its view; Markdown and HTML use the same markers, including the taller selected tick and the horizontal scrollbar; the documents say where focus goes after a validation failure, an engine failure and a successful update. One message list covers invalid tempo and sample rate; text colours are separated from graphic roles; the "Previous result" label and a border keep the old grid readable; new sketches show keyboard selection of bar 2 and panning up to a range edge; an unmatched recorded response is reported and recorded mode stays on; the glossary is linked from the interaction and accessibility documents, with "canvas" and "live region" defined in plain language (Q11)

Does this all look correct before I generate the artifacts?

- Looks correct
- Request changes

[Answer]: Looks correct
