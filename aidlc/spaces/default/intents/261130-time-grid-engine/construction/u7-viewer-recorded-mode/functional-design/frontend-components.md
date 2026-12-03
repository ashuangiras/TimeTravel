# Frontend Components — u7-viewer-recorded-mode

Which component owns each part of Bolt 8, what it holds and how the parts connect. The rules, texts and numbers are in `functional-spec.md` (FS); this file does not repeat them. U7 changes no component's responsibility in live mode.

## Sources

- **FS** `functional-spec.md` (rules M, L, D, X, S, B, I, V, P and the scenarios) and `functional-design-questions.md`.
- **U5, U6** `../u5-viewer-session-and-timeline/functional-design/frontend-components.md` and `../u6-viewer-navigation-inspector/functional-design/frontend-components.md` (the page wiring, the read model, the events), and the built code on `main` at `51bfea1`.
- **RM** the refined mockups, Screen 3, and the design-system mapping (`RecordedBanner`: a bordered line above the timeline, tokens `--text`, `--border`, `--surface`).

## Where the code lives

| Place | What |
|-------|------|
| `crates/timetravel-viewer-core/src/session.rs`, `tiles.rs`, `navigation.rs`, `message.rs`, `inspector.rs` | The logic: the miss answer, the miss branches, the sources, the used fixtures, the texts, the source line. Pure Rust, tested natively. The parts that carry recorded wording sit behind the Cargo feature `recorded`; an optional `source` on a tile is plain, ungated data (FS M4). `TickRef` is not changed. |
| `crates/timetravel-viewer/src/recorded.rs` (new, feature `recorded`) | The page's recorded side: the flag reader, the embedded fixtures and the `RecordedSet`, `call_recorded`, the console line. |
| `crates/timetravel-viewer/src/scheduler.rs`, `app.rs` | One more place each: the choice of `call_recorded` or the live call; the banner element above the timeline. |
| `crates/timetravel-viewer/index-recorded.html`, `recorded-loader.js`, `build.rs` | The recorded page with its inline start-up script, the live loader it loads only in live mode, and the embedding of `fixtures/grid/` and `fixtures/viewer/` (and the optional extra directory; `build.rs` does nothing unless the feature is on). The shipped `index.html` and `bridge-loader.js` are unchanged. |
| `fixtures/viewer/` (new) | Two small fixtures for the pinned tile of the default grid (FS L5), kept apart from U4's `fixtures/grid/`. |
| `scripts/check-recorded.sh`, `scripts/check.sh`, `measure/` | The separate command; the marker check; the Chrome checks. |

## Component hierarchy

```
Page (index-recorded.html)
  inline script ............. reads ?recorded once, before any module; live mode -> loads recorded-loader.js (creates the bridge client, as bridge-loader.js)
  Viewer (Leptos)
    SettingsForm             unchanged
    RecordedBanner  (new)    only in recorded mode; above the "Timeline" heading
    Messages                 + the texts of FS X1 to X4 (recorded mode only)
    TimelineView             unchanged (draws what GridSession gives it; the load-failed row text is a recorded variant)
    InspectorPanel           + the source line (FS I1)
  GridSession (core)         + NoRecording answers, used fixtures, tile sources
  Scheduler (page)           call_worker (live)  |  call_recorded (recorded mode)
```

## Components

### Start-up script and `recorded-loader.js`  [FS M2, M3, D2]
- **Holds:** nothing but the one global flag the inline script sets.
- **Does:** the inline classic script reads `location.search` once, synchronously, before any module is evaluated. With a `recorded` parameter (any value) it sets the flag and loads nothing else. Without it, it loads `recorded-loader.js`, which creates the bridge client exactly as `bridge-loader.js` does (the worker is created at that moment), and leaves the flag unset.
- **Never:** calls the viewer, reads the address again, or offers a way to change the mode.

### Recorded answer source (`recorded.rs`)  [FS L1 to L3, D1, D3, M5]
- **Holds:** the `RecordedSet` built once at start-up from the embedded fixtures (and, in test builds, `TT_RECORDED_EXTRA_DIR`); or, when the set cannot be built, the failure kind and names.
- **`call_recorded(outgoing)`:** waits for the next animation frame, decodes the request text with the shared decoder, looks it up, and returns `BridgeAnswer::Document(encode_outcome(expected))` for a hit or `BridgeAnswer::NoRecording(text)` for a miss, a request that does not decode and a request with more than 64 division entries. It also reports the fixture's name for a hit, to the session, with the answer.
- **Console line:** writes the line of FS D3 when the session reports an applied miss.
- **Never:** calls the bridge object, creates a worker, or computes anything.

### GridSession (core)  [FS L3, X1 to X4, S1 to S3]
- **Adds:** the handling of `BridgeAnswer::NoRecording` beside the live failures: X1 (an Update), X2 (a window the planner asks for), X3 (a row), X4 (the pinned tile and a membership query), each with its recorded text, none latching the bridge, none marking an engine failure, a superseded answer discarded as live (X7).
- **Adds:** the source on every stored or pinned tile (S1), the ordered `used` list of drawn fixtures and its reset on a successful Update (S2; pin and membership hits add nothing), and the report of an applied miss for the console line.
- **Unchanged:** the gate, the planner (it still asks for the pinned tile after every selection, FS L5), the failed-key rules (W5b), the previous-result rule, every number.

### Navigation / selection (U6)  [FS S3, I2]
- **Adds one thing:** the `Selection` carries the source of the tile the tick was read from, copied when the tick is chosen through one read-model accessor, and kept outside the selection's equality. `TickRef` does not change. No new key, no new event.

### InspectorPanel  [FS I1]
- **Adds:** the body line `Source: recorded response <name>` under the "Selected tick" heading when the selection's source is not `None`; the unverified line of X4 for membership misses in recorded mode. Reads only the read model.

### RecordedBanner (new)  [FS B1 to B5]
- **Props:** `recorded` (a bool) and `used` (the ordered names), read from `GridSession`'s read model.
- **Renders:** nothing in live mode. In recorded mode a bordered line above the "Timeline" heading: B1 before any grid, B2 with the initial fixture, B3 with the "Also from" line. Plain text, not a live region, not announced (FS B4). The text builder is a pure function in core and is tested natively.

### Messages  [FS X1 to X5]
- **Adds:** the recorded texts of X1 to X4, the load-failed row text, the unverified line and M5's start-up text, as feature-gated constants and functions beside the live ones. A test compares each character by character.

### Page wiring  [FS D1, D2, M5]
- The scheduler's one choice: in recorded mode `call_recorded`, otherwise the live call. The pump, the gate, the parse and apply tasks and the planner runs are the same code for both.
- In recorded mode `app.rs` never touches `timetravelBridge`; a start-up set that cannot be built raises the alert and console line of M5.

## Events between components

No new event type. The existing ones (`SettingsApplied`, `MembershipChanged`, the message list) carry everything; the banner and the inspector re-read the read model when they change, as live components do.

## Existing tests that change

None in live mode, with one edit: the two test implementors of the read model in viewer-core (`StubModel` and `TileModel`) implement the new accessor (one line each). No `TickRef` literal changes. Tests that compare complete message lists or request lists in live mode stay as they are; the recorded texts exist only behind the feature. U4's tests, constants and documents are untouched (the new fixtures are in `fixtures/viewer/`).

## Test plan summary (the detail is made in Code Generation)

- **Native (feature `recorded`, run by `scripts/check-recorded.sh` together with the whole existing native suites of the two viewer crates, which prove live is unchanged):** the encoded answer for every fixture of `fixtures/grid/` and `fixtures/viewer/` (parse gives the fixture's outcome; the viewer files equal the engine library's answer); each request kind (update, window, pin, row, membership) as a hit and a miss through the gate and `receive`/`apply` (X1 to X4, X7); an error outcome per kind from a test-built set; `used` order, reset, cap and the banner text; S3 across eviction, a missed Update and a kept-selection Update; the texts; the flag reader; the embedded list against both directories; a set that cannot be built.
- **Chrome, headless (`check-recorded.sh`):** V1 (no worker script and nothing under `bridge/`, on load, on a hit, on a miss), V2 (live versus recorded inspector values, with the pin hits), V4 (generated multi-window responses and pin responses: both source labels, their retention after eviction and after a missed Update; the console line), the plain address of the recorded build behaving as live (scenario 14).
- **`check.sh`:** the marker check on the shipped viewer (V5) and nothing else new.
- Browser and assistive-technology checks that stay **unverified until run:** Safari; VoiceOver and other screen readers; Firefox for everything after B2; a real trap outside headless Chrome and Node; normal (non-headless) windows; the 164-frame walkthrough.

## Assumptions & Open Questions

- **C1.** The inline script sets one global flag and the viewer reads it; there is no second reading of the address (FS M2).
- **C2.** `call_recorded` returns the fixture name with the answer through a small struct beside `BridgeAnswer` rather than inside the text, so the contract's result text stays exactly the stored outcome (FS L3). The exact shape is a Code Generation choice.
- **C3.** The banner element is placed where the mockup places it (above the "Timeline" heading, inside `main`); its accessible name is its own text.
- **C5.** (**Refined in NFR Design.**) `recorded-loader.js` is not a new file: the inline script inserts the existing `bridge-loader.js` as a module script in live mode only (`../nfr-design/security-design.md`, S6); read `bridge-loader.js` wherever this file says `recorded-loader.js`.
- **C4.** The proposals A7, A8, A10, A15 and A16 of `functional-spec.md` (not announced; three names then "and {n} more"; the selection's label is a copy; pin and membership hits are not listed; the two pin fixtures) are not yet confirmed by the owner.
