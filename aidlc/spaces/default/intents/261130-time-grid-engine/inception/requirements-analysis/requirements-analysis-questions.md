# Requirements Analysis — Questions

Reference: the approved intent statement, scope document and team practices (`../../ideation/intent-capture/intent-statement.md`, `../../ideation/scope-definition/scope-document.md`, `../practices-discovery/team-practices.md`), plus the feasibility constraint register and the rough mockups. Most of the product is already settled. This file asks only about facts the earlier stages did not settle and that change what the requirements say. Sweeping each capability against the usual unusual conditions (empty or one-item results, values at their limits, very large results, errors, platforms) produced the questions below. Anything else is written into `requirements.md` as a requirement, an assumption with its reason, or an exclusion that you can correct at the review.

This is a single-user tool that runs locally, so identity, tenant and personal-data conditions do not apply.

## Q1. [Product owner] What happens when a tempo, sample rate or bar number is outside the range you tested?

Context: the feasibility answers tested sample rates 44.1, 48, 88.2, 96 and 192 kHz and tempos from 20 to 400 BPM (fractional allowed). The engine also needs a rule for values outside that range, such as 10 BPM, 500 BPM, a sample rate of 8,000 Hz, zero, or a negative number.

- A. Accept any positive tempo and any positive whole-number sample rate, and treat the tested range as test coverage only; reject zero, negative and non-numeric values with a clear message that names the field
- B. Accept only values inside the tested range (tempo 20 to 400 BPM; sample rates 44.1, 48, 88.2, 96 and 192 kHz); reject everything else with a clear message that names the field and the allowed range
- C. Accept any positive tempo and any whole-number sample rate from 8,000 to 384,000 Hz; reject the rest with a clear message
- D. Not yet defined
- X. Other (please specify)

[Answer]: X. Accept positive values within the engine's documented exact-arithmetic limits. Tempo must be positive and may be fractional. Sample rate, start bar, and bar count must be positive whole numbers, with bar numbering starting at 1. The feasibility ranges are test coverage. Reject invalid or unrepresentable inputs with a field-specific error. The browser's separate bar-count limit `N` remains open. (2026-11-30T17:24:13Z, **Mode:** chat)

## Q2. [Product owner] Which note values can the tempo count, and which time signatures and beat groupings are accepted?

Context: the intent says tempo is BPM together with the note value it counts (for example a quarter note or a dotted quarter), and the scope verifies 4/4, 3/4, 6/8 grouped 3+3 and 7/8 grouped 2+2+3. This sets what the engine must accept and what it must refuse.

- A. Any note value written as a power-of-two fraction of a whole note (whole, half, quarter, eighth, sixteenth, thirty-second), optionally dotted; any time signature whose bottom number is a power of two from 1 to 32 and whose top number is a whole number from 1 to 32; and any beat grouping whose parts add up to the top number
- B. Only the note values and time signatures named in the scope (quarter and dotted quarter; 4/4, 3/4, 6/8 and 7/8 with the groupings above)
- C. Not yet defined
- X. Other (please specify)

[Answer]: A. Support the general meter and grouping model. Tempo can count a whole, half, quarter, eighth, sixteenth, or thirty-second note, optionally with one dot. Accept meter numerators from 1 through 32 and denominators of 1, 2, 4, 8, 16, or 32. Beat groups must be positive whole numbers that add up to the numerator. Verify the four agreed meter examples, including `6/8` grouped `3+3` and `7/8` grouped `2+2+3`. (2026-11-30T17:24:13Z, **Mode:** chat)

## Q3. [Product owner] What should happen when a request would return a very large number of positions?

Context: the engine returns the complete sample-frame range compactly (a first frame and a count) and generates subdivisions on demand, but a request for a fine division over many bars (for example a 1/30,000 division across hundreds of bars) could still produce millions of positions, in the command line tool or in the browser.

- A. Refuse a request whose result would exceed a stated size, with a clear message that says the limit and suggests a narrower range or a coarser division; the limit is set in contract design
- B. Return the result in pages that the caller asks for one at a time, with no refusal
- C. Return everything regardless of size
- D. Not yet defined
- X. Other (please specify)

[Answer]: A. Reject oversized requests before expanding the subdivisions. Report the applicable limit and suggest a narrower range, fewer subdivision rows, or a coarser division. Set the limits in contract design. The compact sample-frame range is separate from the number of subdivision positions the caller asks to generate. (2026-11-30T17:24:13Z, **Mode:** chat)

## Q4. [Product owner] What compatibility promise does the versioned public contract make?

Context: the intent says the contract is stable and versioned. Other tools may depend on it, so the promise needs to be stated.

- A. Every request and result names the contract version. While the version is below 1.0, anything may change between versions. From 1.0 on, a change that breaks existing callers needs a new major version. A request that names a version the engine does not support is refused with a message that lists the supported versions
- B. The same as A, and the engine also keeps accepting the previous major version for one release
- C. No compatibility promise for the first version; the version label is informational
- D. Not yet defined
- X. Other (please specify)

[Answer]: A. Version requests and responses. The library, CLI, and browser bridge must agree on the meaning of the same declared version. Before 1.0, a new version may introduce breaking changes. From 1.0 onward, breaking changes require a new major version. Reject unsupported versions and report the supported versions. (2026-11-30T17:24:13Z, **Mode:** chat)

## Q5. [Product owner] What are the viewer's starting values, and should it remember them?

Context: the first time the viewer opens it has no data. The mockups show an empty state that asks for a tempo, meter, sample rate, start bar and bars to show.

- A. Start with the worked-example values pre-filled (120 quarter-note BPM, 4/4, 48,000 Hz, start bar 1, a small number of bars) and show the grid immediately; the viewer does not remember anything between visits
- B. Start empty, as in the mockup, and show the grid only after the person chooses Update grid; the viewer does not remember anything between visits
- C. Start with the worked-example values, and keep the settings in the page address so a view can be reloaded or shared as a link
- D. Not yet defined
- X. Other (please specify)

[Answer]: X. Prefill the settings and open with an empty timeline. Use 120 quarter-note BPM, `4/4` grouped `1+1+1+1`, 48,000 Hz, Start bar 1, and Bars to show 2 as the proposed defaults. Generate the grid when the user chooses Update grid, as in the approved mockups. Persistence and shareable URLs are outside the MVP. (2026-11-30T17:24:13Z, **Mode:** chat)

## Q6. [Developer] Which computers must the build, the command line tool and the viewer's local server run on?

Context: the reference machine is the owner's Apple-silicon MacBook, and the team practices require a build and run from a clean checkout with documented prerequisites. Other systems cannot be tested here.

- A. macOS on Apple silicon only for the first version; other systems are unverified and the documentation says so
- B. macOS and Linux, with Linux checked before the first version is called done
- C. macOS, Linux and Windows
- D. Not yet defined
- X. Other (please specify)

[Answer]: A. Apple-silicon macOS is the verified local platform for v1. Verify the build, CLI, and local viewer server on the reference MacBook. Document other operating systems as unverified. Keep Chrome, Firefox, and Safari as the browser targets. (2026-11-30T17:24:13Z, **Mode:** chat)

## Q7. [Quality engineer] How fast must the engine answer?

Context: the viewer targets about 60 frames per second while panning and zooming on the reference laptop. This asks for a target for the engine itself when it computes a grid, which the "Updating grid" and loading states in the mockups depend on.

- A. A typical request (about two bars, five subdivision rows, the test sample rates and tempos) returns in under 50 milliseconds on the reference laptop, through the library and through the WebAssembly bridge
- B. Under 200 milliseconds for that request
- C. No numeric target for the first version; measure and record the timings
- D. Not yet defined
- X. Other (please specify)

[Answer]: A. Aim for under 50 ms for a typical request. On the M1 Pro MacBook, measure repeated warm requests through the native library and the initialized WebAssembly bridge, including the bridge's result conversion. Use two bars at 120 quarter-note BPM, `4/4`, and 48 kHz with the five default subdivision rows. Record the 95th-percentile time for each path. Measure browser startup and the separate 60 FPS pan-and-zoom target independently. (2026-11-30T17:24:13Z, **Mode:** chat)

## Q8. [Developer] How should the command line tool report results and errors to other tools?

Context: other tools call the command line tool, so it needs predictable output and exit codes. The exact output format belongs to the contract's wire format, which is still open.

- A. Results go to standard output in the contract's machine-readable format; errors go to standard error as a short plain message plus a machine-readable error with the same wording as the library; the exit code is zero for success and non-zero for any failure, with different codes for an invalid request and an internal error
- B. The same as A, with a single non-zero exit code for every failure
- C. Not yet defined
- X. Other (please specify)

[Answer]: X. Give callers one parseable result or error. On success, emit the machine-readable result on standard output and exit with code zero. On failure, emit one machine-readable error on standard error with a stable error code and a human-readable message. Keep standard output empty on failure and distinguish invalid requests from internal failures with different nonzero exit codes. Keep the encoding and numeric exit codes open for contract design. (2026-11-30T17:24:13Z, **Mode:** chat)

## Consolidated Summary Confirmation

- Input validation: tempo must be positive and may be fractional; sample rate, start bar and bar count must be positive whole numbers, with bars numbered from 1; the feasibility ranges are test coverage only; invalid or unrepresentable input is rejected with a field-specific error; the browser's bar-count limit N stays open (Q1)
- Meters and tempo notes: the tempo can count a whole, half, quarter, eighth, sixteenth or thirty-second note, optionally with one dot; meter numerators 1 to 32 and denominators 1, 2, 4, 8, 16 or 32; beat groups are positive whole numbers that add up to the numerator; the four agreed meter examples, including 6/8 grouped 3+3 and 7/8 grouped 2+2+3, are verified (Q2)
- Large requests: an oversized request is rejected before subdivisions are expanded, naming the limit and suggesting a narrower range, fewer rows or a coarser division; limits are set in contract design; the compact frame range is separate from the number of subdivision positions requested (Q3)
- Versioning: requests and responses name a contract version, and the library, command line tool and browser bridge agree on its meaning; before 1.0 breaking changes are allowed, from 1.0 they need a new major version; unsupported versions are rejected with the supported ones listed (Q4)
- Viewer start: settings prefilled with 120 quarter-note BPM, 4/4 grouped 1+1+1+1, 48,000 Hz, Start bar 1 and Bars to show 2 (proposed defaults) and an empty timeline until Update grid; persistence and shareable links are outside the first version (Q5)
- Platform: Apple-silicon macOS is the verified platform for the build, command line tool and local viewer server; other systems are documented as unverified; Chrome, Firefox and Safari stay the browser targets (Q6)
- Speed: under 50 ms for a typical request (two bars, 120 quarter-note BPM, 4/4, 48 kHz, five default rows), measured as repeated warm requests through the native library and the initialized WebAssembly bridge including result conversion, recording the 95th percentile for each path; browser startup and the 60 FPS pan-and-zoom target are measured separately (Q7)
- Command line results: one parseable result on standard output with exit code zero, or one machine-readable error on standard error with a stable error code and human-readable message, empty standard output on failure, and different non-zero exit codes for invalid requests and internal failures; the encoding and numeric exit codes stay open for contract design (Q8)
- Decisions made at review (Q9): ranges are half-open [start, end), a frame belongs to a range when its timestamp is at or after the start and strictly before the end, so the first frame is ceil(start) and the exclusive end is ceil(end) (at 128 quarter-note BPM, 4/4 and 44.1 kHz bar 1 ends at frame coordinate 82,687.5, bar 1 holds frames 0 to 82,687 and bar 2 holds 82,688 to 165,374, with no gap or overlap when queried together; rounding a single musical position stays open); tempo is written as base-10 digits with an optional decimal point and digits, 133.3 means exactly 1333/10, and a value beyond the contract's documented exact input or arithmetic limits is rejected with a structured error (limits set in contract design, tested at the limit and just beyond); the four proposed requirements are confirmed (duplicate divisions collapsed; positions in ascending exact musical order with division memberships ascending; only the latest Update grid may change the viewer's result or status; identical requests under one contract version give identical grid data across library, CLI and browser bridge); division values that are zero, negative or fractional are rejected, an empty division list is valid and returns the range with its bar and beat structure, a division of exactly one frame per step is available and a finer one is unavailable (tested at 120 quarter-note BPM and 48 kHz with divisions 24,000 and 24,001 against a 24,000-frame beat); the CLI reads one request from standard input, treats empty or malformed input as an invalid request with a structured error on standard error and empty standard output, and keeps the encoding and exit codes open; keyboard operation for range selection, panning, zooming and tick inspection is required and tested with the panning keys settled in browser design; 60 FPS stays a measured target on the reference laptop and WCAG AA text contrast a design aim, while visible focus, keyboard operation and the text inspector are concrete acceptance checks (Q9)

Does this all look correct before I generate the artifact?

- Looks correct
- Request changes

[Answer]: Looks correct

## Q9. [Product owner] What did you decide about range membership, tempo input, the four proposed requirements, subdivision boundaries, CLI input and targets?

Context: this records what you decided when requesting changes after the review of the first requirements.

- A. As described in the answer
- B. Change it (say how)
- X. Other (please specify)

[Answer]: A. R-01: use half-open ranges [start, end). A sample frame belongs to the range when its timestamp is at or after the start and strictly before the end. In exact frame coordinates, the first frame is ceil(start) and the exclusive end is ceil(end). At 128 quarter-note BPM, 4/4, and 44.1 kHz, the first bar ends at frame coordinate 82,687.5. Bar 1 contains frames 0-82,687, and bar 2 contains 82,688-165,374. Verify that querying the bars together produces the same frames, with no gap or overlap. This rule defines range membership. Rounding an individual musical position to an integer frame remains open. R-02: accept positive base-10 tempo values written as digits with an optional decimal point followed by digits. Interpret 133.3 as exactly 1333/10. An input or derived value is unrepresentable if it exceeds the contract's documented exact input or arithmetic limits. Reject it with a structured error and preserve exactness. Set the numeric limits in contract design, then test the limit and a value just beyond it. R-03: confirm the four proposed requirements. Deduplicate repeated division requests. Return positions in ascending exact musical order and list their division memberships in ascending order. Only the latest submitted Update grid request may change the viewer's result or status. Identical requests under the same contract version must produce identical grid data across the library, CLI, and browser bridge. Cite this confirmation as the source for those requirements. R-04: reject zero, negative, and fractional division values. An empty division list is valid and returns the range and its bar and beat structure without subdivision ticks. A division at exactly one frame per step is available. A finer division is unavailable in that beat group. At 120 quarter-note BPM and 48 kHz, test divisions 24,000 and 24,001 against a 24,000-frame beat. R-05: read one request from standard input. Treat empty or malformed input as an invalid request, with a structured error on standard error and empty standard output. Keep the wire encoding and numeric exit codes open. R-06 and R-07: require and test keyboard operation for range selection, panning, zooming, and tick inspection. The exact panning keys can be settled in browser design. Keep 60 FPS as a measured target on the reference laptop and WCAG AA text contrast as a design aim. Visible focus, keyboard operation, and the text inspector remain concrete acceptance checks. (2026-11-30T17:30:59Z, **Mode:** chat)
