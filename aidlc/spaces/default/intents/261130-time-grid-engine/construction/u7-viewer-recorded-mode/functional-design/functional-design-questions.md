# Functional Design Questions — u7-viewer-recorded-mode

Reference: the unit definition (`../../../inception/units-generation/unit-of-work.md`, U7), story US6.3 and criteria AC6.3.1 and AC6.3.2, requirement FR6.6, the refined mockups and interaction specification (`../../../inception/refined-mockups/`, Screen 3 and the RecordedBanner), the components `GridSession` and `RecordedResponses` (`../../../inception/domain-design/components.md`), the contract's recorded-response files (C4, `../../../inception/contract-design/contract-summary.md`), U4's lookup (`crates/timetravel-contract/src/recorded.rs`), the 16 grid fixtures (`fixtures/grid/`), and U5's request planning (`../u5-viewer-session-and-timeline/functional-design/functional-spec.md`, W1 to W6, M4).

Settled already, so not asked again:
- **Live is the default.** The viewer computes every grid through the engine unless a developer has turned recorded mode on. Recorded mode is a developer setting with no control for ordinary users (interaction spec). Nothing in live mode changes: no banner, no source line, no new text. (Owner, 2026-12-03.)
- **Recorded mode never computes live.** AC6.3.1: it shows the recorded grid without calling the engine, and a request with no recording is a miss, never a fallback to the engine (mockup Screen 3).
- **A miss at Update grid:** the current grid stays visible as the previous result, labelled as in a failed update; the message is the pinned "No recorded response matches these settings. Recorded mode is still on; nothing was computed live."; recorded mode stays on; focus stays on Update grid; the text is announced (AX-39).
- **The banner and the source line:** a labelled line "RECORDED RESPONSE: <name>" above the timeline in every state (empty, pending, failed, unmatched), and one line "Source: recorded response <name>" in the inspector (RM8, RM11).
- **The lookup is U4's and stays as it is:** two requests are the same when their keys are equal (rule BR2.3): the tempo text exactly as supplied (`120` and `120.0` differ), `dotted` as the default, the beat grouping in the order supplied, the divisions sorted and deduplicated, `frameRounding` as supplied; a request listing more than 64 division entries never matches. The viewer never sends `frameRounding`.
- **The viewer does no musical arithmetic** (ADR-006): a recorded answer is shown exactly as the engine's answer for that request would be shown.
- **What a request is.** The viewer sends one request per Update grid (the first window, with the rows that fit the budget), one per window the planner needs when the view moves to bars it does not hold, one per row added, and one per pinned selection tile. Each has its own start bar, bar count and rows. At the default settings (120 quarter-note BPM, 4/4, 48 kHz, start bar 1, 2 bars, rows 2 to 6) the first window is exactly the fixture `two-bar-divisions-2-6`, and panning or zooming inside two bars needs no further request.
- **Unverified checks stay unverified until run:** Safari, VoiceOver and other screen readers, Firefox for everything after B2 (including AX-15, AX-27/28, AX-29), a real trap outside headless Chrome and Node, normal (non-headless) windows and the 164-frame walkthrough. U7's checks run in headless Chrome and are reported as such.

Five choices are left.

## Q1. [Architect] How do recorded fixtures match the viewer's windowed requests?

Context: a fixture holds one request and its result. The viewer sends several requests, each for its own bars and rows (see "What a request is" above), so a fixture can match the Update grid and yet not the window the planner asks for after a pan. There are 16 fixtures; the viewer can reach those whose request it can build (no `frameRounding`, at least one division, a range its settings allow).

- A. **Exact match for every request, with U4's lookup unchanged.** Each request the viewer sends is looked up as it is. If a recording has exactly that request, its stored result is the answer; otherwise it is a miss (Q2). The answer is, by construction, what the engine returned for that exact request, so AC6.3.2 (the same inspector values as live) holds without any new logic. A developer who wants to explore more of the grid adds fixtures for the requests the viewer sends (Q2 makes those requests easy to get).
- B. **Match at Update grid, then cut.** The Update grid finds one recording; later windows are answered by cutting that recording's result down to the bars and rows asked. One fixture then covers a whole session, but cutting is new logic (which ticks belong to which bar, edge memberships, unavailable spans) that the engine owns today, so the recorded mode could show values that live would not.
- C. **Exact first, then cut.** Both costs, and two ways for a value to arrive.
- X. Other (please specify)

[Answer]: A. Use U4's exact-key lookup for every request the viewer sends. Keep the existing planner and return the stored response unchanged. A missing fixture is a miss. (2026-12-03, **Mode:** chat)

## Q2. [Design] What happens, and what does a developer see, when a request that is not an Update grid has no recording?

Context: Screen 3 settles the Update grid miss. A later window, a row added, or a pinned selection tile can miss as well. In live mode those failures have their own texts and rules (U5 M4 and W5b: "Ticks could not be loaded. The ticks already shown stay."; a failed row change keeps the previous rows). A recorded miss is not an engine failure, and a developer who sees one needs to know which request to record.

- A. **Same handling as the live failure of that kind, with recorded wording, plus one console line.** The tiles already shown stay; the bars the window would have covered show *load failed* as they do live; a row change that misses keeps the previous rows; a pinned tile that misses leaves the selection unverified as live does. The text is one alert, once per miss: "No recorded response covers bars {a} to {b}. Recorded mode is still on; nothing was computed live." (for a row change "... covers this row change ..."). In recorded mode only, one console line holds the exact request text that found nothing, so a developer can run it through the command line tool and keep the result as a new fixture. The line is not drawn on the page and not announced.
- B. **Reuse the live texts** ("Ticks could not be loaded ..."), with no console line. Nothing new to word or test, but a person cannot tell a missing recording from an engine failure, and a developer has to rebuild the request by hand.
- C. **Treat any miss as the whole grid being unmatched:** clear the tiles and show the Update grid message. Simple, but a pan loses what was on screen.
- X. Other (please specify)

[Answer]: A. Preserve the existing failure behaviour for each request type, with recorded-mode wording. Log the exact unmatched request once in the developer console, in recorded mode only. Keep the pinned Update grid message and leave the previous grid visible. (2026-12-03, **Mode:** chat)

## Q3. [Design] How does the viewer identify the source of a displayed grid when it is built from several requests?

Context: one displayed grid is made of the first window and every window loaded later. With exact matching (Q1) each of those can in principle be answered by a different fixture, so "the recorded response" might be more than one. The banner and the inspector line name a recording (RM8), and a person must never take a mixture for one source or for live.

- A. **One grid, one source.** The Update grid's recording names the grid. A later window, row or pin request is answered only by that same recording (its request must match exactly and belong to it); an answer from another recording counts as a miss (Q2). The banner reads "RECORDED RESPONSE: <name>  (not computed live; developer setting is on)" and the inspector line "Source: recorded response <name>" is the same name everywhere. Before any recording is shown (the empty state, or an Update grid that missed), the banner reads "RECORDED RESPONSE MODE: no response shown yet  (nothing is computed live; developer setting is on)" and the inspector shows no source line. Simple and unambiguous; a developer who wants several windows of one range records them as one example set later if it is ever needed.
- B. **Several sources allowed.** Any exact match is accepted. The banner names the first window's recording and says "and {n} more" when other recordings supplied tiles; the inspector line names the recording that supplied the selected tick's tile. More coverage with fewer constraints on fixtures, but a grid can mix two recordings, and the banner has to explain it.
- X. Other (please specify)

[Answer]: B. Allow different fixtures to supply different windows (a fixture matches one exact request, so requiring the same fixture for every window would rule out multi-window recorded sessions). The banner names the initial fixture and shows when other fixtures contribute. The inspector names the fixture that supplied the selected tick. If an update misses and the previous grid stays visible, that grid keeps its source label. (2026-12-03, **Mode:** chat)

## Q4. [Architect] How is recorded mode switched on, with live kept as the default?

Context: the specification says a developer setting at build or start-up and no control for ordinary users. Carrying the 16 fixtures (about 240 KB of text) in the shipped viewer, or a mode ordinary users can reach, are both costs. `scripts/check.sh` already proves that the shipped viewer carries none of the measurement build's names; the same proof can cover this mode. A second viewer build adds roughly a minute to `check.sh`, which already takes about six to seven minutes against a five-minute aim, so the choice also decides whether the recorded build is built inside `check.sh` or by a separate command like the measurement build.

- A. **Build time only.** A Cargo feature `recorded` builds a separate viewer into its own folder that embeds the fixtures and starts in recorded mode. The shipped viewer contains neither the fixtures nor the mode, and `check.sh` proves it. Strongest guarantee that the shipped viewer is live; but the recorded build's own default is recorded, and live versus recorded cannot be compared from one build.
- B. **Start-up only.** One build, always carrying the fixtures and the mode; the address parameter `?recorded` switches it on and the plain address is live. Nothing extra to build, but every shipped viewer carries the fixtures and anyone can type the parameter.
- C. **Both: the recorded build (feature) turns the mode on only when the address carries `?recorded`.** The shipped viewer has neither the fixtures nor the mode (proved in `check.sh`); the recorded build behaves exactly like live at its plain address and as recorded with the parameter, so one served folder gives the live-versus-recorded comparison. The recorded build is built and checked by its own command outside `check.sh`, as the measurement build is, apart from the cheap marker proof on the shipped viewer.
- X. Other (please specify)

[Answer]: C. A separate `recorded` build that opens in live mode by default and enables recorded mode with `?recorded`. The fixtures and the activation code stay out of the shipped viewer. The recorded variant is built and tested outside `check.sh`. (2026-12-03, **Mode:** chat)

## Q5. [Architect] Does recorded mode start the engine, and how does a recorded answer reach the viewer?

Context: AC6.3.1 says the viewer shows the recorded grid "without calling the engine". The viewer reaches the engine through one seam (a request text in, an answer out, held by the request gate with its numbers, latest-wins rule and pending states). A recorded answer can use the same seam, so layout, zoom and navigation run through the same code as live (AC6.3.2). The WebAssembly module is loaded by a worker the first time it is needed.

- A. **No engine at all, same seam, answer one frame later.** In recorded mode the worker and the WebAssembly module are never requested (the request list the delivery smoke already records would show none, and a check can assert it), a miss never starts them, and a recorded answer arrives through the same gate one animation frame after the request, so "Updating grid ...", latest-wins and the window-wait logic behave as they do live. The recorded wording of Q2 applies.
- B. **Engine loads as usual but is never called.** One start-up path, nothing to condition, but the page downloads and starts a module it will not use, and "without calling the engine" is then true only of the calls.
- C. **No engine, but answered at once inside the call.** No pending state is ever visible and no waiting logic is exercised, so some of what AC6.3.2 needs to compare with live is skipped.
- X. Other (please specify)

[Answer]: A. Hits and misses are delivered asynchronously through the same request gate, one frame later. Verify that neither a hit nor a miss starts the engine worker or loads the engine WebAssembly module. (2026-12-03, **Mode:** chat)

## Consolidated Summary Confirmation

Does this all look correct before I generate the artifact?

- Looks correct
- Request changes

[Answer]: Looks correct

Confirmation notes (2026-12-03, **Mode:** chat), recorded at the confirmation:
- **Provenance:** keep the selected tick's source label when its original tile is evicted or an Update grid misses and the previous grid stays visible. "Also from" is the fixtures used for that grid since its last successful update.
- **Misses:** use the proposed wording. A pin or membership miss leaves the affected evidence unverified and cannot erase valid engine evidence already held for another row.
- **Multi-fixture verification:** the 1,000-bar walkthrough stays illustrative; use small fixtures or generate the larger responses at test time; verify both source labels and their retention after a miss without committing large fixtures.
- **Approved command:** `scripts/check-recorded.sh` is approved as a separate B8 checkpoint command (outside `check.sh`).