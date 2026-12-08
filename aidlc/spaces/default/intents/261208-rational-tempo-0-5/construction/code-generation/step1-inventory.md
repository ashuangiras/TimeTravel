# Step 1 inventory (taken at e1413c8 on branch b2-u1-rational-tempo-0-5)

Searches run with the repository search tool, outside `fixtures/compat`, `aidlc`, `target`, `docs/proposals`, `docs/checkpoints`, `Cargo.lock` and `.git`. This is the checklist Step 4 closes. The design's inventory (delivery plan section 7) said 34 assertion sites in 11 files and about 24 `"0.5"` probes in 15 files; the differences are stated at the end.

## (a) Places that name the four supported versions (must become five)

Live raw fixtures (expected answer changes): `fixtures/raw/version-99-0.json:6`, `fixtures/raw/unsupported-version-0-9.json:6`.

Source: `crates/timetravel-contract/src/version.rs:14` (`LATEST_VERSION`), `:39` (doctest), `:54` (`SUPPORTED_VERSIONS: [&str; 4]`); doc comments `version.rs:41, :81`.

Tests, single-line text or list assertions:
- contract: `tests/timing.rs:123, :128, :1122, :1589`; `tests/operations.rs:101, :917`; `tests/vocabulary.rs:198, :215`; `tests/decoder.rs:202, :716`; `tests/window.rs:185, :400, :2212`
- engine: `tests/api.rs:507, :1364`; `tests/fixtures.rs:1058`; `tests/compat_0_2.rs:762, :766`; `tests/compat_0_3.rs:835-836, :875`; `tests/compat_0_4.rs:1328, :1402-1403, :1420`; `tests/compat_0_5.rs:814` (the B1 record's own recorded text: **stays**, it asserts the recorded 0.4 answer)
- CLI: `tests/agreement.rs:921, :1795, :1799, :1836` (`FOUR_VERSIONS`), `:2224-2225, :2630, :3225-3226`

Tests, multi-line arrays of `to_owned()` strings (found by the second search, not by the first):
- bridge `src/lib.rs:226-233`; engine `tests/timing.rs:1608-1615`, `tests/api.rs:1410-1417`, `tests/fixtures.rs:1045-1052`, `tests/timing_typed.rs:241-248`; CLI `tests/agreement.rs:2653-2660` (and `:1828-1829, :2260-2261, :3244-3245` through `FOUR_VERSIONS`); contract `tests/timing.rs:1577-1584`, `tests/window.rs:2198-2205`, `tests/vocabulary.rs:203-210`, `tests/fixtures_format.rs:561-567`

Assertions that `LATEST_VERSION` is `"0.4"` (become `"0.5"`): contract `tests/timing.rs:124`, `tests/operations.rs:102`, `tests/window.rs:186`.

Derivation and documents: `fixtures/derivation/generate_fixtures.py:624`, `fixtures/derivation/README.md:52`, `fixtures/derivation/MESSAGES.md:73-74`, `README.md:289`, `docs/api.md:1062`, `docs/wire-reference.md:539, :542, :937, :1313`. Historical, left alone: `docs/schema/outcome-0.4.schema.json:23`.

Not the list (matched by the pattern, left alone): `decode.rs:219` (`INSTANT_FIELDS`), `engine tests/reference_model.rs:1967` (`U1_RECORDS`), `contract tests/recorded.rs:26` (`U1_NAMES`), `agreement.rs:1277` and `:2984` (arrays of four unrelated names).

## (b) `"0.5"` used as a requested, unsupported version (becomes `"0.6"`)

- contract: `src/version.rs:52` (doctest); `tests/timing.rs:134, :175, :1093, :1117`; `tests/operations.rs:902`; `tests/decoder.rs:544, :711`; `tests/window.rs:190, :395, :419`; `tests/nesting.rs:228`
- engine: `tests/timing.rs:1600, :1605`; `tests/api.rs:1404`; `tests/operations.rs:859, :1008`; `tests/timing_typed.rs:238`; `tests/cycle.rs:1339`; `tests/window.rs:930`; `tests/compat_0_3.rs:868-870`; `tests/compat_0_4.rs:1446-1448`
- CLI: `tests/agreement.rs:913, :2248`
- documents that name `"0.5"` as the example: `README.md:289`, `docs/api.md:1062`, `docs/wire-reference.md:542`

Not probes (left alone): `fixtures/matrix/requests.jsonl:501` and `engine tests/timeline.rs:259` (decimal tempo `0.5`), `measure/hang-guard.test.mjs:32` (`0.5` minutes), `num-bigint 0.5.1` in `Cargo.lock`.

## Differences from the design inventory

More sites than the design counted: the bridge's own test (`crates/timetravel-bridge/src/lib.rs:226-233`), `fixtures_format.rs`, `timing_typed.rs`, the three `LATEST_VERSION` assertions, and the multi-line arrays; about 55 line-level sites in 24 files for (a) against the design's 34 in 11, and 33 line-level sites in 18 files for (b) against about 24 in 15. The checklist above, not the design count, is the gate.
