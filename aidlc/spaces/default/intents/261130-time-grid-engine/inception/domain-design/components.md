# Components — TimeTravel (MVP)

Sources: the approved requirements (**REQ**, `../requirements-analysis/requirements.md`), the approved user stories (**US**, `../user-stories/stories.md`), the team practices (**TP**, `../practices-discovery/team-practices.md`), the approved refined mockups (**RMK**, `../refined-mockups/`) and the answered questions (**DQ1–DQ9**, `domain-design-questions.md`; DQ9 records the owner's decisions after the first review). A component is a bounded piece of code we write, with its own rules and its own data. Databases, the browser's drawing area, the operating system's standard streams and similar things are dependencies of components, not components. How these components are grouped into things that are built and delivered separately is decided in Units Generation, and tools and technology are chosen in later stages. The entities named below are logical model concepts; their Rust representation is decided later. [REQ] [DQ1] [DQ9]

**Deferred decisions, with the stage that owns each.** None of these is given a value here.

| Decision | Owning stage |
|----------|--------------|
| The bar-count limit N (the Bars to show upper bound is N − 1) | Browser design, within Functional Design |
| The rule and rounding for converting an individual musical position to an integer frame address | Contract design |
| The wire format, including how positions are encoded and how the viewport subtraction below is supported | Contract design |
| The numeric exact input, arithmetic and size limits (including those for division, start bar and bar count) | Contract design |
| The numeric command line exit codes and the error encoding | Contract design |

The half-open range-membership rule (REQ FR2.2) is settled and is separate from rounding an individual position.

## Dependency Direction

Dependencies run in one direction, from the viewer down to the engine's building blocks, and never back up. Both adapters (the command line tool and the browser bridge) call `EngineApi`, and `EngineApi` is the only place that translates between `GridContract` (the public vocabulary) and the engine's internal model. An arrow means "calls"; events flow the other way by subscription, so no arrow points back up. [DQ2] [DQ3] [DQ9]

```
Viewer (the browser application)
  SettingsForm  --> GridSession, Messages
  Messages      --> GridSession                      (reads status; Navigation supplies the selection-cleared notice
                                                      through an input that Messages owns)
  Inspector     --> GridSession, Navigation          (reads only)
  Navigation    --> GridSession, TimelineView, Messages  (calls TimelineView for pan, zoom and markers;
                                                      supplies the selection-cleared notice to Messages' input;
                                                      hit positions reach Navigation by subscription)
  TimelineView  --> GridSession                      (reads the grid; forwards row actions)
  GridSession   --> BrowserBridge                    (live mode)
  GridSession   --> RecordedResponses                (recorded mode: lookup by request)
  GridSession   --> GridContract

Adapters
  BrowserBridge   --> EngineApi, GridContract
  CommandLineTool --> EngineApi, GridContract

Engine
  EngineApi          --> GridContract                (translates in both directions)
  EngineApi          --> TimelineDefinition, RangeResolver, GridGenerator
  EngineApi          --> ExactArithmetic             (builds the limits it supplies)
  GridGenerator      --> RangeResolver, TimelineDefinition, ExactArithmetic
  RangeResolver      --> TimelineDefinition, ExactArithmetic
  TimelineDefinition --> ExactArithmetic

Shared vocabulary
  RecordedResponses --> GridContract
  GridContract      --> (nothing)
```

The full set of edges is in the catalogue below and in the diagram that follows; the sketch and the layer table are summaries of them.

| Layer | Components | Calls |
|-------|------------|-------|
| Viewer | SettingsForm, Messages, Inspector, Navigation, TimelineView, GridSession | SettingsForm calls GridSession and Messages; Messages reads GridSession and the selection-cleared notice that Navigation supplies through Messages' input; Inspector reads GridSession and Navigation; Navigation calls TimelineView and reads GridSession; TimelineView reads GridSession and forwards row actions to it; GridSession calls BrowserBridge, RecordedResponses and GridContract |
| Adapters | BrowserBridge, CommandLineTool | EngineApi and GridContract only |
| Engine entry point | EngineApi | GridContract, TimelineDefinition, RangeResolver, GridGenerator and ExactArithmetic |
| Engine building blocks | GridGenerator, RangeResolver, TimelineDefinition, ExactArithmetic | GridGenerator calls RangeResolver, TimelineDefinition and ExactArithmetic; RangeResolver calls TimelineDefinition and ExactArithmetic; TimelineDefinition calls ExactArithmetic |
| Shared vocabulary | GridContract, RecordedResponses | GridContract calls nothing; RecordedResponses calls GridContract |

## Component Catalogue

```yaml
components:
  - name: ExactArithmetic
    summary: Checked exact-number operations for every musical position, elapsed time and frame, under limits it is given.
    behaviour: >
      Holds numbers as exact fractions and never uses floating point (REQ NFR1). Provides checked rational
      operations: add, subtract, multiply, divide, compare, ceiling and floor to a whole frame, and a test
      for whether a position falls exactly on a frame (needed to report "between frames 3,428 and 3,429",
      the frames per step and the ceiling the half-open range rule uses, REQ FR2.2, FR3.2, FR4.4). Every
      operation is checked against the exact input and arithmetic limits it is given: a value or a derived
      value beyond a limit is reported as unrepresentable and is never rounded to fit (REQ FR1.7, FR1.8).
      It holds no limit values of its own; EngineApi supplies them per request, taken from the limits
      GridContract documents. The numeric limits are decided in contract design.
    responsibilities:
      - Checked exact fractions and their operations (add, subtract, multiply, divide, compare)
      - Ceiling, floor and the whole-frame test
      - Limit checks for inputs and derived values, using limits supplied by the caller
    depends_on: []
    dependents:
      - component: TimelineDefinition
        interaction: Reads tempo and note values as exact numbers and derives exact beat spans and elapsed times
      - component: RangeResolver
        interaction: Computes exact frame coordinates for the start and end of a range and their ceilings
      - component: GridGenerator
        interaction: Computes exact division positions and the frames per step
      - component: EngineApi
        interaction: Builds the limits value from the contract's documented limits and supplies it to the engine's blocks
    external_dependencies: []
    entities: []

  - name: TimelineDefinition
    summary: The one timeline a request defines (tempo, counted note, meter, beat grouping, sample rate) and its validation.
    behaviour: >
      Accepts a positive tempo written as base-10 digits with an optional decimal point and digits, read
      exactly (133.3 is exactly 1333/10), together with the counted note (whole to thirty-second, with at
      most one dot). Accepts a time signature with numerator 1 to 32 and denominator 1, 2, 4, 8, 16 or 32,
      a beat grouping of positive whole numbers that adds up to the numerator, and a positive whole sample
      rate (REQ FR1.1 to FR1.6). Rejects any other value with a field-specific error and returns no partial
      result (REQ FR1.7); the exact input and arithmetic limits it enforces are supplied by EngineApi on
      each request. Derives the BeatSpans of a bar and the exact elapsed time of any position from the
      origin, with one tempo, one meter and one sample rate for the whole timeline and bar 1 as the origin
      (REQ FR1.5). Is the authority for timeline validation; no adapter validates musical values.
    responsibilities:
      - Timeline settings and their validation
      - BeatSpans of a bar and their exact lengths in frames
      - Exact elapsed time of a position
    depends_on:
      - component: ExactArithmetic
        interaction: Exact tempo, beat span lengths and elapsed times, and limit checks
        style: sync
    dependents:
      - component: RangeResolver
        interaction: Needs the exact length of a bar in frames
      - component: GridGenerator
        interaction: Needs the BeatSpans that divisions split
      - component: EngineApi
        interaction: Builds a Timeline from the request's settings
    external_dependencies: []
    entities:
      - name: Timeline
        identifier: the five timeline settings taken together
        attributes: [tempo, countedNote, meter, beatGrouping, sampleRate]
      - name: BeatSpan
        identifier: its index within the bar
        attributes: [lengthInMeterNotes, lengthInFramesExact]

  - name: RangeResolver
    summary: Resolves a start bar and a number of bars to frames, with the half-open range-membership rule.
    behaviour: >
      Takes a start bar and a bar count, both positive whole numbers, with bar numbering starting at 1
      (REQ FR2.1). Treats a range as half-open [start, end) in exact frame coordinates: the first frame is
      ceil(start) and the exclusive end is ceil(end), so a frame belongs to the range when its time is at or
      after the start and strictly before the end (REQ FR2.2). Reports the first frame, the frame count and
      the exclusive end, so the frame range is represented without listing every frame. Guarantees that
      adjacent bars queried together give exactly the same frames as queried separately, with no gap and no
      overlap, including when a bar boundary falls between two frames (REQ FR2.6). Owns only which whole
      frames belong to a range; it does not round an individual musical position (REQ FR2.7, FR3.4).
    responsibilities:
      - Range membership by the half-open rule
      - First frame, frame count and exclusive end
      - Bar and beat structure of a range
    depends_on:
      - component: ExactArithmetic
        interaction: Exact start and end coordinates and their ceilings
        style: sync
      - component: TimelineDefinition
        interaction: The exact length of a bar and its BeatSpans
        style: sync
    dependents:
      - component: GridGenerator
        interaction: Needs the resolved range and its BeatSpans to generate positions inside it
      - component: EngineApi
        interaction: Resolves the request's range
    external_dependencies: []
    entities:
      - name: BarRange
        identifier: the start bar and the bar count together
        attributes: [startBar, barCount, firstFrame, frameCount, exclusiveEnd]
        references:
          - entity: Timeline
            owned_by: TimelineDefinition
            relationship: each range is resolved against one timeline

  - name: GridGenerator
    summary: Generates the subdivision positions a request asks for, with shared memberships and unavailable spans.
    behaviour: >
      Generates only the requested divisions (REQ FR4.2). Treats a division as a whole number of equal parts
      of a BeatSpan; zero, negative and fractional divisions are rejected with a field-specific error, and
      repeating a division returns it once (REQ FR4.1, FR4.5). Returns each position once, in ascending
      exact musical order, with every requested division that reaches it listed in ascending order (REQ
      FR4.3, FR4.7). A division whose step is exactly one frame or more inside a BeatSpan is available
      there; a finer division is reported as an unavailable span for that BeatSpan, with the reason and the
      frames per step, and is never dropped silently (REQ FR4.4). An empty list of divisions is valid and
      returns the range and its bar and beat structure without subdivision ticks (REQ FR4.8). Checks the
      result-size limit before expanding any positions and rejects an oversized request with the limit and
      a suggestion of a narrower range, fewer rows or a coarser division (REQ FR4.6); the limit value is
      supplied by EngineApi on each request, and the compact frame range does not count towards it. Owns the meaning of GridPosition and UnavailableSpan. A
      position that falls between two frames reports the two frames and stays exact; where an integer frame
      is needed, the rule is the contract's (open, REQ FR3.4).
    responsibilities:
      - Division positions, memberships and ordering
      - Unavailable spans
      - The size guard, applied before expansion
      - The meaning of GridPosition and UnavailableSpan
    depends_on:
      - component: ExactArithmetic
        interaction: Exact position arithmetic and frames per step
        style: sync
      - component: TimelineDefinition
        interaction: The BeatSpans that each division splits
        style: sync
      - component: RangeResolver
        interaction: The resolved range that bounds the generated positions
        style: sync
    dependents:
      - component: EngineApi
        interaction: Generates the grid for the request's divisions
    external_dependencies: []
    entities:
      - name: Division
        identifier: the division number
        attributes: [number]
      - name: GridPosition
        identifier: its exact musical coordinate (bar, BeatSpan and fraction of the BeatSpan)
        attributes: [musicalCoordinate, exactElapsedTime, frameOrNeighbourFrames, divisionMemberships]
        references:
          - entity: BarRange
            owned_by: RangeResolver
            relationship: each position lies inside one resolved range
      - name: UnavailableSpan
        identifier: the division together with the BeatSpan
        attributes: [reason, framesPerStep]

  - name: GridContract
    summary: The versioned public vocabulary shared by every surface: requests, results, errors and the version policy.
    behaviour: >
      Names a contract version in every request and result (REQ FR5.1). Defines musical coordinates, sample
      addresses, range boundaries including the exclusive end, and how a result expresses division
      membership (REQ FR5.3). Owns how GridPosition and UnavailableSpan are expressed publicly, while the
      meaning of both belongs to GridGenerator. Owns the error catalogue: a stable error code and a
      human-readable message for every public failure, a field-specific error for invalid input, and the
      list of supported versions for an unsupported one (REQ FR5.5, FR6.3). Owns the version policy: before
      1.0 a new version may break compatibility; from 1.0 a breaking change needs a new major version (REQ
      FR5.4). Identical requests under the same version produce identical grid data across the library, the
      command line tool and the browser bridge (REQ FR5.2). Documents the public limits (the exact input and
      arithmetic limits and the size limits, including those for division, start bar and bar count); the
      values are decided in contract design, and EngineApi supplies them to the engine logic that enforces
      them, so the engine's blocks do not depend on GridContract. The wire format, the integer-frame rule
      and the numeric limits are decided in contract design and nothing here fixes them (REQ FR5.6). The
      wire format must preserve enough information for the viewer to subtract an exact viewport origin
      from an exact position (see TimelineView). References from contract entities to domain concepts
      (Timeline, GridPosition, UnavailableSpan) mean "expresses publicly": they carry no call and no
      compile-time dependency from GridContract to the engine, and EngineApi is the only place that maps
      between the two. Also owns one shared decoder for encoded requests (the byte-limit policy, document
      parsing, the version check, the unknown-field check and the shape checks, with the shared error rules):
      the command line tool and the browser bridge each enforce the byte cap at their own boundary and then
      call it, and EngineApi handles decoded and typed requests through the same semantic validation (REQ
      FR5.2; contract-summary.md, Contract Design).
    responsibilities:
      - Contract version and version policy
      - Request, result and error vocabulary
      - The public expression of positions and unavailable spans
      - Documenting the public limits
      - The shared decoder for encoded requests: the byte-limit policy, document parsing, the version check, the unknown-field check and the shape checks, with the shared error rules
    depends_on: []
    dependents:
      - component: EngineApi
        interaction: Translates between the contract and the internal model
      - component: CommandLineTool
        interaction: Decodes a request and encodes a result or an error
      - component: BrowserBridge
        interaction: Passes requests and results across the WebAssembly boundary
      - component: RecordedResponses
        interaction: Stores requests and results in the contract's vocabulary
      - component: GridSession
        interaction: Builds requests and reads results and errors
    external_dependencies: []
    entities:
      - name: ContractVersion
        identifier: the version number
        attributes: [number, supported]
      - name: GridRequest
        identifier: the contract version together with the request fields
        attributes: [version, timelineSettings, startBar, barCount, divisions]
        references:
          - entity: Timeline
            owned_by: TimelineDefinition
            relationship: a request publicly expresses the settings of one timeline (no dependency)
      - name: GridResult
        identifier: the request it answers
        attributes: [version, range, beatStructure, positions, unavailableSpans]
        references:
          - entity: GridPosition
            owned_by: GridGenerator
            relationship: a result publicly expresses each position (no dependency)
          - entity: UnavailableSpan
            owned_by: GridGenerator
            relationship: a result publicly expresses each unavailable span (no dependency)
      - name: ContractError
        identifier: the stable error code
        attributes: [code, message, field, supportedVersions]

  - name: EngineApi
    summary: The library's one entry point; it translates between the contract and the engine's internal model.
    behaviour: >
      Receives a GridRequest in the contract's vocabulary, checks the declared version, translates the
      request into the engine's internal model, asks TimelineDefinition, RangeResolver and GridGenerator for
      their parts, and translates the outcome back into one GridResult or one ContractError. Owns no musical
      rules of its own, so timeline arithmetic and grid generation stay independent of the public message
      layout. This is the only component that knows both vocabularies. It also supplies the engine logic
      that enforces them with the public limits GridContract documents (the exact input and arithmetic
      limits and the size limits), so the engine's blocks never depend on GridContract. The engine
      independently validates every public request, whichever surface sent it (the viewer's own input checks
      are a convenience, not a substitute). A duplicate division in an engine request is deduplicated
      (REQ FR4.5). Because both adapters call it, the
      library, the command line tool and the browser bridge give identical results for the same request
      (REQ FR5.2, FR6.4, NFR2, NFR10).
    responsibilities:
      - Version check and translation in both directions
      - Composing the engine's parts into one result or one error
      - Supplying the documented public limits to the engine logic that enforces them
    depends_on:
      - component: GridContract
        interaction: Reads requests and writes results and errors in the public vocabulary, and reads the documented public limits
        style: sync
      - component: ExactArithmetic
        interaction: Builds the limits value from the contract's documented limits and supplies it to the engine's blocks
        style: sync
      - component: TimelineDefinition
        interaction: Builds and validates the timeline
        style: sync
      - component: RangeResolver
        interaction: Resolves the range
        style: sync
      - component: GridGenerator
        interaction: Generates the grid
        style: sync
    dependents:
      - component: CommandLineTool
        interaction: Calls the entry point with one decoded request
      - component: BrowserBridge
        interaction: Calls the entry point with one request from the browser
    external_dependencies: []
    entities: []

  - name: CommandLineTool
    summary: A thin adapter that reads one request from standard input and reports one result or one error.
    behaviour: >
      Reads one request from standard input, decodes it, calls EngineApi and reports through its own
      medium. On success it writes one parseable result on standard output and exits with code zero. On
      failure it writes one machine-readable error on standard error with a stable code and a
      human-readable message, leaves standard output empty, and exits non-zero; empty or malformed input is
      an invalid request, and invalid requests and internal failures use different non-zero exit codes
      (REQ FR6.2, FR6.3). It contains no timeline, range or grid logic and no musical validation; the
      engine is the authority. Whether a successful call may write diagnostics to standard error, the
      encoding and the numeric exit codes are contract design decisions.
    responsibilities:
      - Reading standard input and decoding the request
      - Writing the result, the error and the exit code
    depends_on:
      - component: EngineApi
        interaction: Calls the entry point with the decoded request
        style: sync
      - component: GridContract
        interaction: Decodes and encodes the public messages
        style: sync
    dependents: []
    external_dependencies:
      - name: Operating system standard streams and exit status
        kind: other
        purpose: Reading the request and reporting the outcome
    entities: []

  - name: BrowserBridge
    summary: A thin adapter that lets the browser call the engine through WebAssembly and converts the result.
    behaviour: >
      Receives a request from the viewer through the WebAssembly interface, calls EngineApi and converts
      the result or the error for the browser, with the same requests and results as the other surfaces
      (REQ FR6.4). It contains no timeline, range or grid logic and no musical validation. Result
      conversion is included in the typical-request time target (REQ NFR3). Large positions cross the
      boundary without losing exactness; how larger values travel is a wire-format decision (REQ FR5.6).
    responsibilities:
      - The WebAssembly entry and result conversion
    depends_on:
      - component: EngineApi
        interaction: Calls the entry point with the viewer's request
        style: sync
      - component: GridContract
        interaction: Passes requests and results across the boundary
        style: sync
    dependents:
      - component: GridSession
        interaction: Submits requests and receives results and errors
    external_dependencies:
      - name: WebAssembly runtime in the browser
        kind: other
        purpose: Runs the Rust engine inside the browser
    entities: []

  - name: RecordedResponses
    summary: One shared set of recorded requests and their expected results.
    behaviour: >
      Keeps the worked examples as recorded requests with their expected results, in the contract's
      vocabulary: bars 5 to 8, the half-beat at frame 12,000, one seventh of a beat, the 1/5-beat and
      1/6-beat ticks, the 128 BPM bar boundary, divisions 24,000 and 24,001, the four agreed meters and
      representative results (REQ FR6.5, FR6.6). The automated cross-surface checks in the test suite and
      the viewer's optional recorded-response mode use the same records. Supplies the matching record for
      a request (lookup by request) and reports a miss when none matches; GridSession chooses recorded mode
      and handles the miss, and Messages owns the wording. The records are this component's own data, kept
      as files with the project. Live grid generation never depends on them.
    responsibilities:
      - Recorded requests and expected results
      - Lookup of the matching record, and reporting a miss
    depends_on:
      - component: GridContract
        interaction: Stores requests and results in the public vocabulary
        style: sync
    dependents:
      - component: GridSession
        interaction: Asks for the record that matches a request in recorded mode and handles a miss
    external_dependencies: []
    entities:
      - name: RecordedExample
        identifier: the example name
        attributes: [name, description, request, expectedResult]
        references:
          - entity: GridRequest
            owned_by: GridContract
            relationship: each example holds one request
          - entity: GridResult
            owned_by: GridContract
            relationship: each example holds the result expected for that request

  - name: SettingsForm
    summary: The settings bar: field entry and the Update grid action.
    behaviour: >
      Holds the field values (tempo, counted note, meter, grouping, sample rate, Start bar and Bars to
      show), pre-filled at first open with 120 quarter-note BPM, 4/4 grouped 1+1+1+1, 48,000 Hz, Start bar 1
      and Bars to show 2 (REQ FR7.1). Owns the viewer's checks on the fields themselves: whether each field
      can be parsed (a whole number where a whole number is needed, a number at all) and the browser-only
      limit on Bars to show, 1 through N − 1 (REQ FR7.2; N is open for browser design within Functional
      Design). These checks run when Update grid is chosen, so typing is never interrupted. It does not
      decide whether a musical value is valid; the engine is the authority and independently validates
      every public request, and the form shows the engine's field-specific message in the "Settings
      problem" format. Hands the settings to GridSession only when Update grid is chosen and shows the
      messages for invalid fields, moving focus to the first invalid field (REQ FR7.10).
    responsibilities:
      - Field values and the Update grid action
      - Parse checks of the fields and the Bars to show limit of 1 through N − 1
      - Showing field messages and moving focus to the first invalid field
    depends_on:
      - component: GridSession
        interaction: Submits the settings and reads the outcome
        style: sync
      - component: Messages
        interaction: Shows the wording for each invalid field
        style: sync
    dependents: []
    external_dependencies: []
    entities:
      - name: SettingsDraft
        identifier: the form's current field values
        attributes: [tempo, countedNote, meter, beatGrouping, sampleRate, startBar, barsToShow]

  - name: GridSession
    summary: The viewer's state: submissions, the displayed and previous grids, the rows and the status.
    behaviour: >
      Turns each Update grid into a numbered submission, calls BrowserBridge (or RecordedResponses in
      recorded mode) and lets only the latest submission change the result or the status; an earlier
      result that arrives later is discarded (REQ FR7.10). Keeps the displayed grid and, while an update is
      pending or after it fails, keeps the last valid grid visible as the previous result (REQ FR7.9).
      Owns the list of rows (divisions) and row changes: before the first grid they only change the rows
      for the next Update grid; afterwards they apply to the displayed grid with its last applied settings
      (US AC7.2.2). Rejects an Add row action for a nonpositive, fractional or already-present division
      before calling the engine, with the matching message (REQ FR7.3); this is a viewer-only check, and the
      engine independently validates every public request (a duplicate division in an engine request is
      still deduplicated). A row change that fails keeps the previous rows. Chooses live or recorded mode:
      in live mode it calls BrowserBridge, in recorded mode it asks RecordedResponses for the matching
      record, and when none matches it keeps the current grid, stays in recorded mode and reports the
      mismatch (Messages owns the wording). Records the source of each displayed grid (live, or recorded
      with the example name) so the viewer can show it. Does no musical arithmetic: every position and
      membership comes from the engine's results (DQ6). The finer rules for row changes in flight, in
      recorded mode and for keeping Update grid enabled are Functional Design decisions (see Assumptions &
      Open Questions).
    responsibilities:
      - Submissions with latest-wins
      - The displayed grid, its source and the previous result
      - The row list, row changes and the viewer-only checks on Add row
      - Choosing live or recorded mode and handling a missing match
      - The status
    depends_on:
      - component: BrowserBridge
        interaction: Submits live requests and receives results and errors
        style: async
      - component: RecordedResponses
        interaction: Asks for the matching record in recorded mode and handles a miss
        style: sync
      - component: GridContract
        interaction: Builds requests and reads results and errors
        style: sync
    dependents:
      - component: SettingsForm
        interaction: Receives submitted settings and reports the outcome
      - component: TimelineView
        interaction: Reads the displayed grid to draw
      - component: Navigation
        interaction: Reads the committed grid and row set to reconcile focus and selection
      - component: Inspector
        interaction: Reads the displayed grid for the readout
      - component: Messages
        interaction: Reads the status for loading and error text
    external_dependencies: []
    entities:
      - name: Submission
        identifier: its sequence number
        attributes: [sequenceNumber, settings, rows, outcome]
        references:
          - entity: GridRequest
            owned_by: GridContract
            relationship: each submission sends one request
      - name: DisplayedGrid
        identifier: the submission it came from
        attributes: [submission, result, isPreviousResult, source]
        references:
          - entity: GridResult
            owned_by: GridContract
            relationship: each displayed grid shows one result
      - name: RowSet
        identifier: the divisions listed, in order
        attributes: [divisions, appliedState]
        references:
          - entity: Division
            owned_by: GridGenerator
            relationship: each row displays one division

  - name: TimelineView
    summary: The timeline's viewport, drawing and hit testing.
    behaviour: >
      Owns the viewport: pan and zoom from the whole selected range down to single frames, and the edges
      (panning stops at the range boundary) (REQ FR7.4 to FR7.6). Owns the pan and zoom actions it is given
      (from Navigation for the shortcut keys, and its own pointer input: drag, wheel, the Zoom in, Zoom out
      and Fit range buttons and the scrollbar), and renders the timeline controls and the row label column
      with its Remove buttons and the Add field, forwarding row actions to GridSession. Lays out and
      draws the ruler, the rows, the ticks, the unavailable spans and the density bands (a row shows a
      band when neighbouring ticks are closer than 4 CSS pixels, a proposed threshold). Does hit testing:
      it tells which ticks are visible and what lies under the pointer, and publishes the hit position so
      that Navigation, which subscribes to it, can set focus or selection; TimelineView does not call
      Navigation, which keeps the graph acyclic. Draws the focus and selection markers it is given.
      Owns subtracting the exact viewport origin from an exact position before converting the resulting
      offset to pixels, so deep zoom far from the origin loses no detail; this is exact arithmetic on
      values the engine supplied and the only exact step the viewer performs, and the wire format must
      preserve enough information for it. Decimal display and pixel projection are presentation operations
      and the exact values stay exact (REQ NFR1, DQ6).
    responsibilities:
      - The viewport, zoom and pan, including the pointer controls and the scrollbar
      - Drawing and layout, including the timeline controls and the row label column
      - Hit testing and visible ticks, published to subscribers
      - The exact viewport-origin subtraction before pixel conversion
    depends_on:
      - component: GridSession
        interaction: Reads the displayed grid and the rows to draw, and forwards Add and Remove row actions
        style: event
    dependents:
      - component: Navigation
        interaction: Calls pan, zoom and marker actions, asks which ticks are visible, and subscribes to hit positions
    external_dependencies:
      - name: Canvas 2D
        kind: other
        purpose: Drawing the timeline
    entities:
      - name: Viewport
        identifier: the one timeline viewport
        attributes: [exactOrigin, visibleSpan, zoomLevel, rangeEdges]

  - name: Navigation
    summary: Keyboard focus on ticks, unavailable spans and row statuses, the pending move, the selection with its unverified state, and the shortcut keys.
    behaviour: >
      Owns focus and selection (REQ FR7.5, FR7.7) and the shortcut keys: it turns the keys into actions
      (the arrow keys move focus; + and − zoom, 0 fits the range, Shift+Left, Shift+Right, Home and End
      pan, all as pan and zoom calls to TimelineView) and applies them only while the timeline has focus;
      exactly the listed keys are handled (also = and the keypad +, − and 0), a key with Ctrl, Meta or Alt
      held or typed while an input method composes is not handled, and the page stops the browser's own
      action only for a handled key.
      A hit position that TimelineView publishes (a click) reaches Navigation by subscription, and
      Navigation sets focus or selection from it. Focus moves with the arrow keys and never changes the
      selection; Enter, or a click on a tick, selects; the selection stays until another tick is selected or a
      successful changed update clears it.
      A focus is a stop (a tick, an unavailable span, or a row's status when the row shows neither) kept with
      a snapshot of its row's division, exact position, remembered position and focus-line text, so it
      survives a load or an eviction with no change and no announcement. Left and Right ask the read model
      for the neighbouring stop (a stop, the range end, blocked, or beyond the loaded data); beyond the loaded
      data the focus stays, the view is brought to the edge of the wanted bar and a pending move completes when
      the data arrives, if nothing newer has happened (a newer key, a click, a blur, a changed update, a removed
      row, a wheel turn, a drag, the scrollbar, Zoom in, Zoom out and Fit range cancel it). A move that can never
      load says why once, in U5's words, through a status message Navigation queues and U5's board shows last
      in the frame, unless a newer window failure that covers the move's target has just raised U5's alert.
      Where focus lands after Up or Down follows the agreed rule (the tick at the same exact position, else
      the first visible tick, else the first visible span, else the row's status). When a new grid or row set is committed it
      reconciles focus and selection: a successful update with changed settings or a changed range clears
      both; a row change keeps the selection while a remaining row still reaches it, clears it only when
      the engine's own membership says no remaining row reaches it, and otherwise (none known to reach it
      but some rows could not be checked) retains it with an explicit unverified status that names those
      rows, to be decided again when their membership is known; a fetch, an eviction or a failed check
      alone never clears it (REQ FR7.9, DQ5). Reach is decided from the engine's membership lists, not recomputed (DQ6).
      [amended 2026-12-03, U6 / Bolt 6]
    responsibilities:
      - Focus, selection and their reconciliation
      - The stops of a row, the focus snapshot and the pending move with its one outcome per retry
      - Keyboard shortcuts, where they apply, and turning them into pan and zoom calls (zoom anchored on the focus)
      - Setting focus or selection from the hit positions TimelineView publishes, and the hover hit for the preview
      - Deciding the selection from the engine's evidence, including the unverified state and its announcement
    depends_on:
      - component: GridSession
        interaction: Reads the committed grid and row set through the read model (the stops, the row states, the engine's membership lists, whether a load for a bar is outstanding, the window-failure serial) and reconciles focus and selection
        style: event
      - component: TimelineView
        interaction: Sends pan and zoom actions, asks which ticks are visible, reveals a stop or a bar edge in the view as one exact change, hands over the markers (the focus mark has three shapes), and subscribes to hit positions
        style: sync
      - component: Messages
        interaction: Supplies a selection notice (cleared, or unverified with its rows) and the blocked-move line through the inputs that Messages owns
        style: event
    dependents:
      - component: Inspector
        interaction: Reads the selection and focus for the readout
    external_dependencies: []
    entities:
      - name: Selection
        identifier: the selected position
        attributes: [position, reachingDivisions, unverified]
        references:
          - entity: GridPosition
            owned_by: GridGenerator
            relationship: a selection names one position of the displayed grid
      - name: FocusPosition
        identifier: the focus stop
        attributes: [row, stop, position, snapshot]
        references:
          - entity: GridPosition
            owned_by: GridGenerator
            relationship: a focus stop is a tick, or an unavailable span or a row's status
          - entity: UnavailableSpan
            owned_by: GridGenerator
            relationship: an unavailable span can be a focus stop

  - name: Inspector
    summary: The text readout of the selected tick, the keyboard focus line, the unverified status and the recorded-response source line.
    behaviour: >
      Reads the displayed grid and Navigation's selection and focus and shows them as text without hover:
      bar, beat and fraction of the beat; the exact musical position; the elapsed time (exact, with a
      decimal shown only for display); the frame it falls on, or the two frames it lies between, with no
      rounded frame; the divisions that share the position; the focus line; and the source line when a
      recorded response is shown, which it reads from the displayed grid's source (REQ FR7.8, NFR6). Frames
      4,000 and 4,800 are read independently.
      The focus line is a pure function of the focus snapshot and of whether the focused tick is the selected
      one: it describes a tick, an unavailable span or a row's status, or reads "Keyboard focus: none"; it is
      written, and announced, only when focus lands on a different stop or that selected state changes.
      While the selection is retained as unverified, the selected tick's lines are followed by the unverified
      lines, worked out from the engine's evidence each time they are shown: a first line, then one sentence for
      each reason (not checked yet, too large to ask on its own, the check failed) naming its rows, never
      promising an answer except for rows really not checked yet. The hover preview for a tick or a span is
      built here from the same words as the focus line and the inspector. [amended 2026-12-03, U6 / Bolt 6]
    responsibilities:
      - The selected-tick readout and the focus line
      - The unverified status lines and the hover preview text
    depends_on:
      - component: GridSession
        interaction: Reads the displayed grid and its source
        style: event
      - component: Navigation
        interaction: Reads the selection and the focus
        style: event
    dependents: []
    external_dependencies: []
    entities: []

  - name: Messages
    summary: The one message list for the viewer, and the announcements.
    behaviour: >
      Owns the wording of every message, from one list: update, row-change and recorded-response messages
      (including "No recorded response matches these settings"), the viewer-only refusals (Add row, and the
      Start bar and Bars to show checks), the "Settings problem" messages for each field, the engine's
      message followed by its stable code, the
      "Previous result" label, and "Nothing selected yet" with its reasons. Decides which are announced as
      status text and which as alerts, so loading and error messages are always announced as text and never
      shown by colour alone (REQ FR7.10, NFR6).
    responsibilities:
      - The message list and its wording
      - Announcements as text
    depends_on:
      - component: GridSession
        interaction: Reads the status for loading, success and error messages
        style: event
    dependents:
      - component: SettingsForm
        interaction: Supplies the wording for invalid fields
      - component: Navigation
        interaction: Supplies a selection-cleared notice (for example after a row removal) through an input that Messages owns; Messages reads that input and does not call Navigation
    external_dependencies: []
    entities:
      - name: Message
        identifier: the message key
        attributes: [key, text, kind, announcement]
```

## Component Diagram

```mermaid
graph TD
    SF[SettingsForm] -->|submits settings, reads outcome| GS[GridSession]
    SF -->|wording| MS[Messages]
    MS -->|status| GS
    NV[Navigation] -->|selection-cleared notice| MS
    IN[Inspector] -->|displayed grid| GS
    IN -->|selection and focus| NV
    NV -->|committed grid and rows| GS
    NV -->|pan and zoom calls, markers, visible ticks| TV[TimelineView]
    TV -.->|hit positions, by subscription| NV
    TV -->|displayed grid, row actions| GS
    GS -->|async requests| BB[BrowserBridge]
    GS -->|recorded mode, lookup| RR[RecordedResponses]
    GS -->|requests and results| GC[GridContract]
    BB -->|calls| EA[EngineApi]
    CLI[CommandLineTool] -->|calls| EA
    BB --> GC
    CLI --> GC
    RR --> GC
    EA -->|translates, reads public limits| GC
    EA -->|builds the limits it supplies| XA[ExactArithmetic]
    EA --> GG[GridGenerator]
    EA --> RRS[RangeResolver]
    EA --> TD[TimelineDefinition]
    GG --> RRS
    GG --> TD
    GG --> XA
    RRS --> TD
    RRS --> XA
    TD --> XA
```

The dotted arrow is a subscription, not a call: Navigation subscribes to the hit positions TimelineView publishes, so the call graph stays acyclic.

## Component Summary

| Component | Purpose | Depends On | Dependents | Entities Owned |
|-----------|---------|------------|------------|----------------|
| ExactArithmetic | Checked exact numbers, ceiling, floor, limit checks | none | TimelineDefinition, RangeResolver, GridGenerator, EngineApi | none |
| TimelineDefinition | The timeline and its validation | ExactArithmetic | RangeResolver, GridGenerator, EngineApi | Timeline, BeatSpan |
| RangeResolver | Bar range to frames, half-open rule | ExactArithmetic, TimelineDefinition | GridGenerator, EngineApi | BarRange |
| GridGenerator | Division positions, memberships, unavailable spans, size guard | ExactArithmetic, TimelineDefinition, RangeResolver | EngineApi | Division, GridPosition, UnavailableSpan |
| GridContract | Versioned public requests, results, errors; documents the public limits; the shared decoder for encoded requests | none | EngineApi, CommandLineTool, BrowserBridge, RecordedResponses, GridSession | ContractVersion, GridRequest, GridResult, ContractError |
| EngineApi | The library entry point; translates contract and internal model; supplies the limits | GridContract, ExactArithmetic, TimelineDefinition, RangeResolver, GridGenerator | CommandLineTool, BrowserBridge | none |
| CommandLineTool | Standard input, output, error and exit codes | EngineApi, GridContract | none | none |
| BrowserBridge | WebAssembly entry and result conversion | EngineApi, GridContract | GridSession | none |
| RecordedResponses | Shared recorded requests, lookup by request, reporting a miss | GridContract | GridSession | RecordedExample |
| SettingsForm | The settings bar, field parse checks, the Bars to show limit, Update grid | GridSession, Messages | none | SettingsDraft |
| GridSession | Submissions, displayed grid and its source, rows and Add checks, live or recorded mode, status | BrowserBridge, RecordedResponses, GridContract | SettingsForm, TimelineView, Navigation, Inspector, Messages | Submission, DisplayedGrid, RowSet |
| TimelineView | Viewport, drawing, controls, row labels, hit testing, exact origin subtraction | GridSession | Navigation | Viewport |
| Navigation | Focus (ticks, unavailable spans, row statuses), the pending move, selection with its unverified state, shortcut keys as pan and zoom calls, and supplying the selection notice and the blocked-move line | GridSession, TimelineView, Messages | Inspector | Selection, FocusPosition |
| Inspector | The text readout, the focus line and the unverified lines | GridSession, Navigation | none | none |
| Messages | The one message list and announcements, and the input for the selection-cleared notice | GridSession | SettingsForm, Navigation | Message |

## Entity Ownership

Each entity has exactly one owning component. The entities are logical model concepts; their Rust representation, types, limits and relationships are Functional Design's job. References from contract entities to domain concepts mean "publicly expresses" and carry no dependency. [DQ7] [DQ9]

| Entity | Owning Component | Identifier | Attributes | References |
|--------|------------------|------------|------------|------------|
| Timeline | TimelineDefinition | the five timeline settings taken together | tempo, countedNote, meter, beatGrouping, sampleRate | none |
| BeatSpan | TimelineDefinition | its index within the bar | lengthInMeterNotes, lengthInFramesExact | none |
| BarRange | RangeResolver | the start bar and the bar count together | startBar, barCount, firstFrame, frameCount, exclusiveEnd | Timeline (TimelineDefinition) |
| Division | GridGenerator | the division number | number | none (availability per BeatSpan is carried by UnavailableSpan) |
| GridPosition | GridGenerator | its exact musical coordinate | musicalCoordinate, exactElapsedTime, frameOrNeighbourFrames, divisionMemberships | BarRange (RangeResolver) |
| UnavailableSpan | GridGenerator | the division together with the BeatSpan | reason, framesPerStep | none |
| ContractVersion | GridContract | the version number | number, supported | none |
| GridRequest | GridContract | the contract version with the request fields | version, timelineSettings, startBar, barCount, divisions | Timeline (TimelineDefinition), publicly expressed |
| GridResult | GridContract | the request it answers | version, range, beatStructure, positions, unavailableSpans | GridPosition, UnavailableSpan (GridGenerator), publicly expressed |
| ContractError | GridContract | the stable error code | code, message, field, supportedVersions | none |
| RecordedExample | RecordedResponses | the example name | name, description, request, expectedResult | GridRequest, GridResult (GridContract) |
| SettingsDraft | SettingsForm | the form's current field values | tempo, countedNote, meter, beatGrouping, sampleRate, startBar, barsToShow | none |
| Submission | GridSession | its sequence number | sequenceNumber, settings, rows, outcome | GridRequest (GridContract) |
| DisplayedGrid | GridSession | the submission it came from | submission, result, isPreviousResult, source (live, or recorded with the example name) | GridResult (GridContract) |
| RowSet | GridSession | the divisions listed, in order | divisions, appliedState | Division (GridGenerator) |
| Viewport | TimelineView | the one timeline viewport | exactOrigin, visibleSpan, zoomLevel, rangeEdges | none |
| Selection | Navigation | the selected position | position, reachingDivisions, unverified | GridPosition (GridGenerator) |
| FocusPosition | Navigation | the focus stop | row, stop, position, snapshot | GridPosition, UnavailableSpan (GridGenerator) |
| Message | Messages | the message key | key, text, kind, announcement | none |

`GridGenerator` owns what a `GridPosition` and an `UnavailableSpan` mean; `GridContract` owns how public results express them. This assigns responsibility without prescribing duplicate Rust types. [DQ7]

## External Dependencies

| Component | Dependency | Kind | Purpose |
|-----------|------------|------|---------|
| CommandLineTool | Operating system standard streams and exit status | other | Reading the request and reporting the outcome |
| BrowserBridge | WebAssembly runtime in the browser | other | Running the Rust engine inside the browser |
| TimelineView | Canvas 2D | other | Drawing the timeline |

The recorded examples are `RecordedResponses`' own data (files kept with the project), not an external dependency.

## Rationale

Every component is a separate block for at least one of: a distinct concern, a distinct data owner, a distinct lifecycle or a distinct change rate. The dependency graph has no cycle; the deliberate choices are explained in `decisions.md`.

| Component | Why a separate building block |
|-----------|-------------------------------|
| ExactArithmetic | Distinct concern and the point where exactness (NFR1) and the numeric limits are enforced once for everyone; changes only when the limits or the number representation change |
| TimelineDefinition | Distinct data owner (the timeline) and authority for timeline validation; changes with meter and tempo rules |
| RangeResolver | Distinct concern: the half-open range rule has its own acceptance checks and must not be mixed with rounding an individual position |
| GridGenerator | Distinct concern and change rate: subdivision rules, memberships, unavailable spans and the size guard change independently of ranges |
| GridContract | Distinct data owner and change rate: the public vocabulary and version policy are agreed across three surfaces and change on their own schedule |
| EngineApi | Distinct role: the only place that knows both the contract and the internal model, so the internals can change without changing the contract |
| CommandLineTool | Distinct lifecycle and medium: standard streams and exit codes, with no musical logic |
| BrowserBridge | Distinct lifecycle and medium: the WebAssembly boundary and result conversion, with no musical logic |
| RecordedResponses | Distinct data owner: records shared by the cross-surface checks and the viewer's recorded mode |
| SettingsForm | Distinct concern: field entry and the viewer-only checks (parseable fields, the Bars to show limit); the engine, not the form, decides musical validity |
| GridSession | Distinct concern and the state owner: latest-wins, previous result, rows and their Add checks, live or recorded mode, status |
| TimelineView | Distinct concern: viewport and drawing change at the rhythm of the interaction design |
| Navigation | Distinct concern: focus and selection rules, which the accessibility checks target directly |
| Inspector | Distinct concern: the text readout that works without hover or sight |
| Messages | Distinct concern: one list of wording and announcements, so every file and state uses the same text |

**Alternatives Rejected.**

- **One Engine component** (instead of five blocks and an entry point): simpler to name, but exactness, range membership and the size guard each have their own acceptance checks and change rates; keeping them as named responsibilities makes the test-first practice easier to follow. The blocks live inside one Rust engine, and how they are packaged is a Units Generation decision. [DQ1]
- **The contract inside EngineApi, or engine types as the contract:** rejected because internal changes would then change the public vocabulary and the surfaces would depend on engine internals. [DQ2]
- **Surfaces that validate or format musical values:** rejected because the three surfaces could then disagree. [DQ3]
- **A named CrossSurfaceChecks component:** rejected; cross-surface checks are part of the automated test suite from the first slice, not a building block users run. [DQ4]
- **A four-block viewer** (messages with GridSession, navigation with TimelineView): rejected because focus and selection rules and the one message list each need their own owner to stay consistent. [DQ5]
- **A viewer that recomputes positions or memberships:** rejected; it would break the exactness rule and could disagree with the engine. [DQ6]
- **GridPosition as a contract entity:** rejected; its meaning belongs with the generation rules and the contract only expresses it. [DQ7]

## Assumptions & Open Questions

- Open for later stages, all with the project owner, collected in the table at the top of this document: the bar-count limit N (browser design, within Functional Design); the integer-frame rule and rounding, the wire format, the numeric limits and the numeric command line exit codes (contract design). The half-open range-membership rule is settled and separate from that rounding. [REQ] [DQ1] [DQ9]
- The wire format must preserve enough information for TimelineView to subtract an exact viewport origin from an exact position before converting to pixels; this is a constraint on the wire format, which stays open. [DQ9]
- Carried to Functional Design from the refined mockups review: Update grid stays enabled and focused while a request is pending and only the latest submission may update the result or status; one row change is processed at a time and row changes pause while a grid update is pending; in recorded mode a row change needs a matching recorded response and, if none matches, the current grid is kept and the mismatch is reported (GridSession, RecordedResponses and Messages carry this); FR7.9 and AC7.2.2 are clarified together so that removing a row clears the selection only if no remaining row reaches the selected position. These shape GridSession and Navigation but are not decided here. [RMK] [DQ9]
- Amended 2026-12-02 (U5 Code Generation, with FR7.9 and AC7.2.2): Navigation's reconciliation after a row removal has a third outcome. It clears the selection only when the engine's own membership says no remaining row reaches it, and retains it with an explicit unverified status naming the rows that could not be checked when none is known to reach it but some could not be checked. GridSession (U5) supplies the engine's membership for the selected position; Navigation (U6) decides. [REQ FR7.9] [US AC7.2.2]
- Amended 2026-12-03 (U6 / Bolt 6 Code Generation): `Navigation` and `Inspector` are described as built. Navigation holds focus as a stop with a snapshot, the pending move, the selection with its unverified flag (the rows and reasons are worked out from the read model each time, never stored), the hover hit and the queued blocked-move line; it reads GridSession only through a read model (a read-only trait: stops, row states, membership lists, whether a load is outstanding for a bar, the window-failure counter) and calls the viewport's reveal and zoom operations; it never draws. The dependency direction is unchanged: U5 never calls U6. Messages gained the unverified notice and the blocked-move line (Navigation supplies them, Messages does not read Navigation). **Differences from the earlier text:** the Navigation entry's "keeps the focused tick in view" became "reveals the destination of a move and anchors keyboard zoom on the focus"; the label focus stop became a row status stop (the row's words, spoken and shown outside the canvas); the `Selection` entity gains an `unverified` attribute and `FocusPosition` a `snapshot`.
- Confirmed by the owner in DQ9: `SettingsDraft` (owned by SettingsForm), `Message` (owned by Messages), `BeatSpan` (TimelineDefinition), `Division` (GridGenerator) and `ContractVersion` (GridContract) are logical model concepts; their Rust representation is decided later. [DQ9]
- The 4 CSS pixel density threshold is a proposal confirmed when the viewer is built; the performance measurement setup belongs to NFR Requirements. [REQ NFR3] [REQ NFR4]
- The cross-surface checks (REQ FR6.5) are automated from the first slice as part of the test suite and use RecordedResponses; the local pre-merge check and the 80% engine coverage floor apply to the engine components. [TP] [REQ NFR8]
