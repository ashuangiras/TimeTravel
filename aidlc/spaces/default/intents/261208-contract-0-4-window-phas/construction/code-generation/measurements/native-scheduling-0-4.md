# TimeTravel scheduling-preparation measurement, contract 0.4, native Rust

This is report A (native, typed entries, in-process). It contains no Node, WebAssembly or browser figure; those are in the separate Node/Wasm report.

## Run

- Program: `schedule_measure` (timetravel-measure)
- Commit: aeaf67a26a1a061c594f62c4d07ce1394254e3e5; working tree has uncommitted changes: yes (the binary is built from the working tree, not necessarily from the commit)
- Build profile: release; no [profile] section in the workspace Cargo.toml: the release defaults (opt-level 3, no LTO)
- Compiler: rustc 1.93.1 (01f6ddf75 2026-02-11)
- Clock: std::time::Instant (monotonic), around one query; the typed request building, the engine call and the drop of the result are inside the timer
- Run started (Unix time, s): 1796700279
- Sampling: warm-up up to 100 queries (at most 10.0 s), measured up to 1000 queries (at most 30.0 s a case); warm-up runs are reported apart from the samples and never counted in them; every case prints the counts it actually took
- Limit: --max-minutes 20 (the run stops cleanly at it, exit status 3, and is not a pass)
- First-window budgets B1 (ms, informational thresholds): [1.0, 2.0, 5.0]
- Short-window budgets (ms, taken as input): [1.0, 2.0, 5.0]
- Unit of every time in the tables: microseconds (µs)

### Machine

- Model: MacBookPro18,1
- Chip: Apple M1 Pro
- Cores (logical): 10
- Memory: 32 GiB
- OS: macos aarch64 (macOS 26.7.3)
- These figures are for this machine only.

The machine is idle only if you left it idle: nothing here controls other load.

## A1. Short lookahead windows

- **SW-480-sparse**: TA, `time`, divisions [5, 6]: consecutive windows of 480 frames (10 ms) sliding across the 32-bar region [0, 3072000) (6400 windows, wrapping), one window per query.
- **SW-4800-sparse**: TA, `time`, divisions [5, 6]: consecutive windows of 4800 frames (100 ms) sliding across the 32-bar region [0, 3072000) (640 windows, wrapping), one window per query.
- **SW-48000-sparse**: TA, `time`, divisions [5, 6]: consecutive windows of 48000 frames (1000 ms) sliding across the 32-bar region [0, 3072000) (64 windows, wrapping), one window per query.
- **SW-480-medium**: TA, `time`, divisions [5, 6, 7, 9, 10, 12, 16, 24, 32, 48, 60, 64]: consecutive windows of 480 frames (10 ms) sliding across the 32-bar region [0, 3072000) (6400 windows, wrapping), one window per query.
- **SW-4800-medium**: TA, `time`, divisions [5, 6, 7, 9, 10, 12, 16, 24, 32, 48, 60, 64]: consecutive windows of 4800 frames (100 ms) sliding across the 32-bar region [0, 3072000) (640 windows, wrapping), one window per query.
- **SW-48000-medium**: TA, `time`, divisions [5, 6, 7, 9, 10, 12, 16, 24, 32, 48, 60, 64]: consecutive windows of 48000 frames (1000 ms) sliding across the 32-bar region [0, 3072000) (64 windows, wrapping), one window per query.
- **SW-480-dense**: TA, `time`, divisions [1000, 1500, 2000, 2400, 3000, 4000, 4800, 6000]: consecutive windows of 480 frames (10 ms) sliding across the 32-bar region [0, 3072000) (6400 windows, wrapping), one window per query.
- **SW-4800-dense**: TA, `time`, divisions [1000, 1500, 2000, 2400, 3000, 4000, 4800, 6000]: consecutive windows of 4800 frames (100 ms) sliding across the 32-bar region [0, 3072000) (640 windows, wrapping), one window per query.
- **SW-48000-dense**: TA, `time`, divisions [1000, 1500, 2000, 2400, 3000, 4000, 4800, 6000]: consecutive windows of 48000 frames (1000 ms) sliding across the 32-bar region [0, 3072000) (64 windows, wrapping), one window per query.

| Case | Warm-up | Samples | Events per query (min / median / max) | Events built (measured samples) | p50 µs | p95 µs | p99 µs | worst µs | Budget misses (misses/samples) | Checks |
|---|---|---|---|---|---|---|---|---|---|---|
| SW-480-sparse | 100 | 1000 | 0 / 0 / 1 | 200 | 9.1 | 11.9 | 12.5 | 33.9 | 1 ms: 0/1000 (95% upper bound 0.300%); 2 ms: 0/1000 (95% upper bound 0.300%); 5 ms: 0/1000 (95% upper bound 0.300%) | window equals count (1) |
| SW-4800-sparse | 100 | 1000 | 2 / 2 / 2 | 2000 | 12.1 | 12.6 | 14.9 | 51.2 | 1 ms: 0/1000 (95% upper bound 0.300%); 2 ms: 0/1000 (95% upper bound 0.300%); 5 ms: 0/1000 (95% upper bound 0.300%) | window equals count (2) |
| SW-48000-sparse | 100 | 1000 | 20 / 20 / 20 | 20000 | 22.6 | 23.2 | 23.8 | 54.5 | 1 ms: 0/1000 (95% upper bound 0.300%); 2 ms: 0/1000 (95% upper bound 0.300%); 5 ms: 0/1000 (95% upper bound 0.300%) | window equals count (20) |
| SW-480-medium | 100 | 1000 | 1 / 3 / 6 | 3120 | 32.4 | 35.0 | 42.7 | 62.9 | 1 ms: 0/1000 (95% upper bound 0.300%); 2 ms: 0/1000 (95% upper bound 0.300%); 5 ms: 0/1000 (95% upper bound 0.300%) | window equals count (3) |
| SW-4800-medium | 100 | 1000 | 30 / 32 / 32 | 31200 | 53.4 | 55.7 | 75.4 | 99.0 | 1 ms: 0/1000 (95% upper bound 0.300%); 2 ms: 0/1000 (95% upper bound 0.300%); 5 ms: 0/1000 (95% upper bound 0.300%) | window equals count (30) |
| SW-48000-medium | 100 | 1000 | 312 / 312 / 312 | 312000 | 246.5 | 278.2 | 306.9 | 367.5 | 1 ms: 0/1000 (95% upper bound 0.300%); 2 ms: 0/1000 (95% upper bound 0.300%); 5 ms: 0/1000 (95% upper bound 0.300%) | window equals count (312) |
| SW-480-dense | 100 | 1000 | 224 / 224 / 224 | 224000 | 245.0 | 269.1 | 296.4 | 331.2 | 1 ms: 0/1000 (95% upper bound 0.300%); 2 ms: 0/1000 (95% upper bound 0.300%); 5 ms: 0/1000 (95% upper bound 0.300%) | window equals count (224) |
| SW-4800-dense | 100 | 1000 | 2240 / 2240 / 2240 | 2240000 | 1762.4 | 1888.2 | 2080.0 | 2500.0 | 1 ms: 1000/1000; 2 ms: 15/1000; 5 ms: 0/1000 (95% upper bound 0.300%) | window equals count (2240) |
| SW-48000-dense | 100 | 1000 | 22400 / 22400 / 22400 | 22400000 | 16627.2 | 17503.0 | 18500.5 | 40058.5 | 1 ms: 1000/1000; 2 ms: 1000/1000; 5 ms: 1000/1000 | window equals count (22400) |

## A2. Section queries

- **SEC-8B-sparse-window**: TA, divisions [5, 6]: one `window` of [0, 768000) under `time`. Contract-computed events: 320.
- **SEC-8B-sparse-count**: TA, divisions [5, 6]: one `count` of [0, 768000) under `time`. Contract-computed events: 320.
- **SEC-8B-sparse-tiled**: TA, divisions [5, 6]: [0, 768000) as 8 adjacent half-open `window` tiles of one bar (96,000 frames), all built in one query. Contract-computed events: 320.
- **SEC-32B-sparse-window**: TA, divisions [5, 6]: one `window` of [0, 3072000) under `time`. Contract-computed events: 1280.
- **SEC-32B-sparse-count**: TA, divisions [5, 6]: one `count` of [0, 3072000) under `time`. Contract-computed events: 1280.
- **SEC-32B-sparse-tiled**: TA, divisions [5, 6]: [0, 3072000) as 32 adjacent half-open `window` tiles of one bar (96,000 frames), all built in one query. Contract-computed events: 1280.
- **SEC-8B-medium-window**: TA, divisions [5, 6, 7, 9, 10, 12, 16, 24, 32, 48, 60, 64]: one `window` of [0, 768000) under `time`. Contract-computed events: 4992.
- **SEC-8B-medium-count**: TA, divisions [5, 6, 7, 9, 10, 12, 16, 24, 32, 48, 60, 64]: one `count` of [0, 768000) under `time`. Contract-computed events: 4992.
- **SEC-8B-medium-tiled**: TA, divisions [5, 6, 7, 9, 10, 12, 16, 24, 32, 48, 60, 64]: [0, 768000) as 8 adjacent half-open `window` tiles of one bar (96,000 frames), all built in one query. Contract-computed events: 4992.
- **SEC-32B-medium-window**: TA, divisions [5, 6, 7, 9, 10, 12, 16, 24, 32, 48, 60, 64]: one `window` of [0, 3072000) under `time`. Contract-computed events: 19968.
- **SEC-32B-medium-count**: TA, divisions [5, 6, 7, 9, 10, 12, 16, 24, 32, 48, 60, 64]: one `count` of [0, 3072000) under `time`. Contract-computed events: 19968.
- **SEC-32B-medium-tiled**: TA, divisions [5, 6, 7, 9, 10, 12, 16, 24, 32, 48, 60, 64]: [0, 3072000) as 32 adjacent half-open `window` tiles of one bar (96,000 frames), all built in one query. Contract-computed events: 19968.
- **SEC-4B-dense-window**: TA, divisions [1000, 1500, 2000, 2400, 3000, 4000, 4800, 6000]: one `window` of [0, 384000) under `time`. Contract-computed events: 179200.
- **SEC-8B-dense-count**: TA, divisions [1000, 1500, 2000, 2400, 3000, 4000, 4800, 6000]: one `count` of [0, 768000) under `time`. Contract-computed events: 358400.
- **SEC-8B-dense-tiled**: TA, divisions [1000, 1500, 2000, 2400, 3000, 4000, 4800, 6000]: [0, 768000) as 8 adjacent half-open `window` tiles of one bar (96,000 frames), all built in one query. Contract-computed events: 358400.
- **SEC-32B-dense-count**: TA, divisions [1000, 1500, 2000, 2400, 3000, 4000, 4800, 6000]: one `count` of [0, 3072000) under `time`. Contract-computed events: 1433600.
- **SEC-32B-dense-tiled**: TA, divisions [1000, 1500, 2000, 2400, 3000, 4000, 4800, 6000]: [0, 3072000) as 32 adjacent half-open `window` tiles of one bar (96,000 frames), all built in one query. Contract-computed events: 1433600.

| Case | Warm-up | Samples | Events per query (min / median / max) | Events built (measured samples) | p50 µs | p95 µs | p99 µs | worst µs | Budget misses (misses/samples) | Checks |
|---|---|---|---|---|---|---|---|---|---|---|
| SEC-8B-sparse-window | 100 | 1000 | 320 / 320 / 320 | 320000 | 175.4 | 189.6 | 218.8 | 277.3 | none stated for this case | every sample returned 320 |
| SEC-8B-sparse-count | 100 | 1000 | 320 / 320 / 320 | 320000 | 5.2 | 5.5 | 7.5 | 10.4 | none stated for this case | every sample returned 320 |
| SEC-8B-sparse-tiled | 100 | 1000 | 320 / 320 / 320 | 320000 | 227.2 | 242.1 | 268.3 | 345.9 | none stated for this case | every sample returned 320 |
| SEC-32B-sparse-window | 100 | 1000 | 1280 / 1280 / 1280 | 1280000 | 677.5 | 716.2 | 756.8 | 817.8 | none stated for this case | every sample returned 1280 |
| SEC-32B-sparse-count | 100 | 1000 | 1280 / 1280 / 1280 | 1280000 | 5.2 | 5.5 | 5.8 | 18.0 | none stated for this case | every sample returned 1280 |
| SEC-32B-sparse-tiled | 100 | 1000 | 1280 / 1280 / 1280 | 1280000 | 927.9 | 999.0 | 1062.7 | 3053.9 | none stated for this case | every sample returned 1280 |
| SEC-8B-medium-window | 100 | 1000 | 4992 / 4992 / 4992 | 4992000 | 3045.0 | 3242.3 | 3322.5 | 3817.0 | none stated for this case | every sample returned 4992 |
| SEC-8B-medium-count | 100 | 1000 | 4992 / 4992 / 4992 | 4992000 | 18.3 | 19.9 | 22.2 | 78.4 | none stated for this case | every sample returned 4992 |
| SEC-8B-medium-tiled | 100 | 1000 | 4992 / 4992 / 4992 | 4992000 | 3374.8 | 3531.2 | 3600.3 | 3700.8 | none stated for this case | every sample returned 4992 |
| SEC-32B-medium-window | 100 | 1000 | 19968 / 19968 / 19968 | 19968000 | 12224.2 | 13136.5 | 13914.7 | 126619.4 | none stated for this case | every sample returned 19968 |
| SEC-32B-medium-count | 100 | 1000 | 19968 / 19968 / 19968 | 19968000 | 18.8 | 19.8 | 20.8 | 112.8 | none stated for this case | every sample returned 19968 |
| SEC-32B-medium-tiled | 100 | 1000 | 19968 / 19968 / 19968 | 19968000 | 13802.3 | 14259.3 | 14965.9 | 15766.3 | none stated for this case | every sample returned 19968 |
| SEC-4B-dense-window | 84 | 251 of 1000 (stopped: case time limit (--case-seconds)) | 179200 / 179200 / 179200 | 44979200 | 118806.5 | 124460.5 | 127816.4 | 262118.8 | none stated for this case | every sample returned 179200 |
| SEC-8B-dense-count | 100 | 1000 | 358400 / 358400 / 358400 | 358400000 | 49.8 | 52.8 | 66.1 | 164.8 | none stated for this case | every sample returned 358400 |
| SEC-8B-dense-tiled | 38 | 113 of 1000 (stopped: case time limit (--case-seconds)) | 358400 / 358400 / 358400 | 40499200 | 263589.5 | 276106.1 | 343582.6 | 403276.7 | none stated for this case | every sample returned 358400 |
| SEC-32B-dense-count | 100 | 1000 | 1433600 / 1433600 / 1433600 | 1433600000 | 49.9 | 53.8 | 68.1 | 105.9 | none stated for this case | every sample returned 1433600 |
| SEC-32B-dense-tiled | 10 | 28 of 1000 (stopped: case time limit (--case-seconds)) | 1433600 / 1433600 / 1433600 | 40140800 | 1086345.0 | 1103208.4 | 1106965.3 | 1106965.3 | none stated for this case | every sample returned 1433600 |

## A3. Repeated edits (T1 and T2 apart)

- **ED-1s**: TA, `time`: a scheduler holding 1 s of prepared windows of 100 ms (4,800 frames) = 10 windows, placed at a random whole frame of the 32-bar region; a random edit (window chosen uniformly) changes the divisions (alternating [5, 6] and [5, 6, 7, 9, 10, 12, 16, 24, 32, 48, 60, 64]) and invalidates every window from the edit to the horizon; they are rebuilt in order on one thread. T1 = the edit through the first replacement window; T2 = the other invalidated windows (the clock reads at the end of each window and the reads are inside T2).

**ED-1s**: warm-up edits 100 (discarded), measured edits 1000

| ED-1s per edit | min / median / max | total over the measured edits |
|---|---|---|
| Windows rebuilt | 1 / 5 / 10 | 5304 |
| Events rebuilt | 1 / 28 / 312 | 88772 |

| ED-1s time (apart, never merged) | Samples | p50 µs | p95 µs | p99 µs | worst µs |
|---|---|---|---|---|---|
| T1: first replacement window | 1000 | 51.5 | 73.6 | 85.2 | 434.0 |
| T2: the remaining windows (edits that have any: 905 of 1000) | 905 | 112.4 | 508.2 | 640.7 | 105697.6 |
| T1 + T2 (a third figure; replaces neither) | 1000 | 124.1 | 567.1 | 715.0 | 105753.1 |

| ED-1s first-window budget B1 | T1 misses (T1 above B1) | Derived: edits whose every remaining window was ready before playback reached it |
|---|---|---|
| 1 ms | 0/1000 (95% upper bound 0.300%) | 904 of 905 (derived: playback reaches the first window 1 ms after the edit, then one every 100 ms) |
| 2 ms | 0/1000 (95% upper bound 0.300%) | 904 of 905 (derived: playback reaches the first window 2 ms after the edit, then one every 100 ms) |
| 5 ms | 0/1000 (95% upper bound 0.300%) | 904 of 905 (derived: playback reaches the first window 5 ms after the edit, then one every 100 ms) |

- **ED-4s**: TA, `time`: a scheduler holding 4 s of prepared windows of 100 ms (4,800 frames) = 40 windows, placed at a random whole frame of the 32-bar region; a random edit (window chosen uniformly) changes the divisions (alternating [5, 6] and [5, 6, 7, 9, 10, 12, 16, 24, 32, 48, 60, 64]) and invalidates every window from the edit to the horizon; they are rebuilt in order on one thread. T1 = the edit through the first replacement window; T2 = the other invalidated windows (the clock reads at the end of each window and the reads are inside T2).

**ED-4s**: warm-up edits 100 (discarded), measured edits 1000

| ED-4s per edit | min / median / max | total over the measured edits |
|---|---|---|
| Windows rebuilt | 1 / 20 / 40 | 20460 |
| Events rebuilt | 1 / 78 / 1248 | 344225 |

| ED-4s time (apart, never merged) | Samples | p50 µs | p95 µs | p99 µs | worst µs |
|---|---|---|---|---|---|
| T1: first replacement window | 1000 | 51.0 | 64.0 | 72.2 | 207.6 |
| T2: the remaining windows (edits that have any: 980 of 1000) | 980 | 447.6 | 2021.8 | 2193.9 | 3525.4 |
| T1 + T2 (a third figure; replaces neither) | 1000 | 455.4 | 2079.8 | 2252.0 | 3590.7 |

| ED-4s first-window budget B1 | T1 misses (T1 above B1) | Derived: edits whose every remaining window was ready before playback reached it |
|---|---|---|
| 1 ms | 0/1000 (95% upper bound 0.300%) | 980 of 980 (derived: playback reaches the first window 1 ms after the edit, then one every 100 ms) |
| 2 ms | 0/1000 (95% upper bound 0.300%) | 980 of 980 (derived: playback reaches the first window 2 ms after the edit, then one every 100 ms) |
| 5 ms | 0/1000 (95% upper bound 0.300%) | 980 of 980 (derived: playback reaches the first window 5 ms after the edit, then one every 100 ms) |

- **ED-16s**: TA, `time`: a scheduler holding 16 s of prepared windows of 100 ms (4,800 frames) = 160 windows, placed at a random whole frame of the 32-bar region; a random edit (window chosen uniformly) changes the divisions (alternating [5, 6] and [5, 6, 7, 9, 10, 12, 16, 24, 32, 48, 60, 64]) and invalidates every window from the edit to the horizon; they are rebuilt in order on one thread. T1 = the edit through the first replacement window; T2 = the other invalidated windows (the clock reads at the end of each window and the reads are inside T2).

**ED-16s**: warm-up edits 100 (discarded), measured edits 1000

| ED-16s per edit | min / median / max | total over the measured edits |
|---|---|---|
| Windows rebuilt | 1 / 80 / 160 | 81355 |
| Events rebuilt | 2 / 307 / 4992 | 1329195 |

| ED-16s time (apart, never merged) | Samples | p50 µs | p95 µs | p99 µs | worst µs |
|---|---|---|---|---|---|
| T1: first replacement window | 1000 | 50.3 | 67.0 | 74.3 | 165.8 |
| T2: the remaining windows (edits that have any: 996 of 1000) | 996 | 1762.9 | 7863.8 | 8632.7 | 8940.6 |
| T1 + T2 (a third figure; replaces neither) | 1000 | 1780.5 | 7920.8 | 8678.0 | 9000.8 |

| ED-16s first-window budget B1 | T1 misses (T1 above B1) | Derived: edits whose every remaining window was ready before playback reached it |
|---|---|---|
| 1 ms | 0/1000 (95% upper bound 0.300%) | 996 of 996 (derived: playback reaches the first window 1 ms after the edit, then one every 100 ms) |
| 2 ms | 0/1000 (95% upper bound 0.300%) | 996 of 996 (derived: playback reaches the first window 2 ms after the edit, then one every 100 ms) |
| 5 ms | 0/1000 (95% upper bound 0.300%) | 996 of 996 (derived: playback reaches the first window 5 ms after the edit, then one every 100 ms) |


## A4. Terminal and cap cases

- **TERM-LAST-4800-sparse**: TA, `time`, divisions [5, 6]: the last 4,800 frames of the timeline [96959995200, 96960000000), the end of bar 1,010,000 (L, a whole number).
- **TERM-LAST-4800-medium**: TA, `time`, divisions [5, 6, 7, 9, 10, 12, 16, 24, 32, 48, 60, 64]: the last 4,800 frames of the timeline [96959995200, 96960000000), the end of bar 1,010,000 (L, a whole number).
- **TERM-LAST-4800-dense**: TA, `time`, divisions [1000, 1500, 2000, 2400, 3000, 4000, 4800, 6000]: the last 4,800 frames of the timeline [96959995200, 96960000000), the end of bar 1,010,000 (L, a whole number).
- **TERM-ENDPOINT-nearest-frame-medium**: TA, `nearest-frame`, divisions [5, 6, 7, 9, 10, 12, 16, 24, 32, 48, 60, 64]: the window [96959995201, 96960000001) that ends at the endpoint ceil(L + 1/2) = 96960000001 of that assignment.
- **CAP-WINDOW-200000**: TA, `time`, divisions [6]: the window [0, 800,000,000) at the positions limit (WI5b); contract-computed 200,000 positions (about 51 MB encoded; this program builds the typed result and never encodes it).
- **CAP-WINDOW-REFUSED**: TA, `time`, divisions [5, 6]: the window [0, 480096000) of 5,001 bars, 200,040 positions, refused with `limit-exceeded` (`positions`) before any position is built; the time is the refusal.
- **CAP-COUNT-5001-BARS**: TA, `time`, divisions [5, 6]: `count` of the same 5,001 bars [0, 480096000); contract-computed 200,040.
- **CAP-COUNT-MILLION-BARS-sparse**: TA, `time`, divisions [5, 6]: `count` of a million bars [0, 96000000000); 40 events a bar, computed 40,000,000.
- **CT3-COUNT-MILLION-BARS**: TW, `time`, divisions [1000000, 250000, 3]: `count` of a million bars [0, 4,000,000,000,000) (CT3); contract-computed 4,000,008,000,000.

| Case | Warm-up | Samples | Events per query (min / median / max) | Events built (measured samples) | p50 µs | p95 µs | p99 µs | worst µs | Budget misses (misses/samples) | Checks |
|---|---|---|---|---|---|---|---|---|---|---|
| TERM-LAST-4800-sparse | 100 | 1000 | 2 / 2 / 2 | 2000 | 11.0 | 11.4 | 12.9 | 55.4 | none stated for this case | window equals count (2) |
| TERM-LAST-4800-medium | 100 | 1000 | 30 / 30 / 30 | 30000 | 48.7 | 50.8 | 62.6 | 98.9 | none stated for this case | window equals count (30) |
| TERM-LAST-4800-dense | 100 | 1000 | 2240 / 2240 / 2240 | 2240000 | 1760.3 | 1845.8 | 1876.4 | 1941.2 | none stated for this case | window equals count (2240) |
| TERM-ENDPOINT-nearest-frame-medium | 100 | 1000 | 29 / 29 / 29 | 29000 | 50.5 | 52.2 | 63.5 | 101.5 | none stated for this case | window equals count (29) |
| CAP-WINDOW-200000 | 91 | 276 of 1000 (stopped: case time limit (--case-seconds)) | 200000 / 200000 / 200000 | 55200000 | 108512.3 | 110905.9 | 115086.2 | 116531.0 | none stated for this case | every sample returned 200000 |
| CAP-WINDOW-REFUSED | 100 | 1000 | 0 / 0 / 0 | 0 | 5.6 | 5.8 | 6.0 | 37.3 | none stated for this case | every sample returned 0 |
| CAP-COUNT-5001-BARS | 100 | 1000 | 200040 / 200040 / 200040 | 200040000 | 5.3 | 5.5 | 5.8 | 10.7 | none stated for this case | every sample returned 200040 |
| CAP-COUNT-MILLION-BARS-sparse | 100 | 1000 | 40000000 / 40000000 / 40000000 | 40000000000 | 5.5 | 5.8 | 8.4 | 13.5 | none stated for this case | every sample returned 40000000 |
| CT3-COUNT-MILLION-BARS | 100 | 1000 | 4000008000000 / 4000008000000 / 4000008000000 | 4000008000000000 | 40.6 | 43.3 | 49.4 | 90.7 | none stated for this case | every sample returned 4000008000000 |

## A5. `count` over the high-divisor workload

The 64 divisions (the 64 values up to 1,000,000 with the most divisors, ties by value; timeline TW, 60 quarter-note BPM, 4/4, 1,000,000 Hz):
```
332640 360360 393120 415800 443520 471240 480480 491400 498960 514080 524160 526680 540540
554400 556920 574560 582120 589680 600600 604800 617760 622440 628320 637560 642600 655200
665280 685440 687960 693000 695520 702240 706860 718200 720720 739200 742560 748440 753480
756000 766080 771120 772200 776160 785400 786240 790020 803880 807840 813960 831600 856800
861840 887040 900900 907200 917280 926640 942480 957600 960960 970200 982800 997920
```

- **HD-COUNT-1-BAR**: TW, `time`, the 64 high divisors above: `count` of one bar [0, 4,000,000); contract-computed 113,712,960 (not measured; 2,039 distinct reduced denominators, 36,693 Möbius terms a span).
- **HD-COUNT-1M-BARS**: TW, `time`, the 64 high divisors above: `count` of a million bars [0, 4,000,000,000,000); contract-computed 113,712,960,000,000.

| Case | Warm-up | Samples | Events per query (min / median / max) | Events built (measured samples) | p50 µs | p95 µs | p99 µs | worst µs | Budget misses (misses/samples) | Checks |
|---|---|---|---|---|---|---|---|---|---|---|
| HD-COUNT-1-BAR | 100 | 1000 | 113712960 / 113712960 / 113712960 | 113712960000 | 5211.2 | 5500.0 | 6610.7 | 120346.7 | none stated for this case | every sample returned 113712960 |
| HD-COUNT-1M-BARS | 100 | 1000 | 113712960000000 / 113712960000000 / 113712960000000 | 113712960000000000 | 4971.3 | 5296.5 | 5413.2 | 6081.0 | none stated for this case | every sample returned 113712960000000 |

## Which conclusions this evidence supports, and which it does not

**Supports.** It is scheduling-preparation evidence: the distribution of the time one thread of this machine needed to prepare a window, a section or a rebuild with the native typed API, in the build and at the commit stated above, and how often that time missed the budgets stated. It supports statements of the form "on this machine and build, preparing a 100 ms window of this density took p99 X µs in n samples", "the first replacement window after an edit took p99 X µs and missed a 2 ms budget in m of n edits" and "rebuilding the rest of a 4 s lookahead took p95 X µs".

**Does not support.** It does not support a hard real-time guarantee, any statement about audio dropouts or the audio callback (which is not measured and, by the execution model, does not call TimeTravel), any statement about another machine or build, about worst-case operating-system scheduling or about load (the program is single-threaded, uncontended, the engine allocates, and the worst observed time is a sample maximum, not a bound), and nothing about the browser or WebAssembly. A consumer that needs a guarantee sets its own margin over the worst observed time and prepares further ahead.

**Choices made by this program where the contract leaves a value open.** The budgets for the short lookahead windows default to the same 1, 2 and 5 ms as B1 (the contract says the program takes a budget per window length as an input and prints it); the section tiles are one bar; the repeated-edit horizon placement and the edit position are drawn with a fixed-seed SplitMix64; a case stops sampling at --case-seconds and says so beside its sample count, so a heavy case may report fewer than 1,000 samples.

**Computed, not measured.** Event counts named "contract-computed" come from contract 0.4 and are only checked here (a sample that returns another number fails the case); no time in this report is computed or estimated.

