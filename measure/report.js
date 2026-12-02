// The fixed report layout of NFR3.8, shared by the browser measurement page
// (measure/index.html) and the frame-rate script (measure/frame-rate.mjs). The
// native timing program (crates/timetravel-measure) prints the same rows in the
// same order, so any of the three can be pasted unchanged into the checkpoint
// report.
//
// This file uses no browser or Node API, so both can import it.

export const TARGET_P95_MS = 50;
export const TARGET_FPS = 60;

/** The nearest-rank percentile of samples already sorted ascending. */
export function nearestRank(sorted, percent) {
  if (sorted.length === 0 || percent <= 0 || percent > 100) {
    return null;
  }
  const rank = Math.ceil((percent * sorted.length) / 100);
  return sorted[rank - 1];
}

const LABEL_WIDTH = 15;
const row = (label, value) => `${label.padEnd(LABEL_WIDTH)}${value}`;

function milliseconds(value) {
  return `${value.toFixed(3)} ms`;
}

/**
 * Renders the report. Fields:
 *
 *   measured, request, machine, browser, build, clock   plain text
 *   runs         text for the Runs row
 *   startup      milliseconds or null (not applicable)
 *   p50, p95     milliseconds or null (not measured by this tool)
 *   frameRows    array of text lines, or null (not measured by this tool)
 *   fps          the overall frame rate, or null
 *   fpsRule      how the frame-rate target was judged
 *   notes        array of text lines
 *
 * Optional, for the measurement cases a to i: caseRow, wideRow, responseRow,
 * memoryRow (text rows) and targetApplies (false for every case but the typical
 * request: the 50 ms target is judged for that one only); targetRow, a complete
 * text for the 50 ms row, used by the window-latency script to report its
 * figure beside the line without judging it.
 */
export function renderReport(report) {
  const lines = [
    "TimeTravel measurement report (NFR3.8)",
    row("Measured:", report.measured),
    row("Request:", report.request),
  ];
  // The rows of the measurement cases a to g (NFR3.4); absent for other reports.
  if (report.caseRow) lines.push(row("Case:", report.caseRow));
  if (report.wideRow) lines.push(row("Wide path:", report.wideRow));
  if (report.responseRow) lines.push(row("Response:", report.responseRow));
  lines.push(
    row("Machine:", report.machine),
    row("Browser:", report.browser),
    row("Build:", report.build),
    row("Clock:", report.clock),
    row("Runs:", report.runs),
    row("Start-up:", report.startup === null ? "not applicable" : milliseconds(report.startup)),
    row("p50:", report.p50 === null ? "not measured by this tool" : milliseconds(report.p50)),
    row("p95:", report.p95 === null ? "not measured by this tool" : milliseconds(report.p95)),
  );
  if (report.memoryRow) lines.push(row("Memory:", report.memoryRow));
  if (report.frameRows === null) {
    lines.push(row("Frame rate:", "not measured by this tool"));
  } else {
    lines.push(row("Frame rate:", "per Zoom in press, then overall"));
    for (const frameRow of report.frameRows) {
      lines.push(`  ${frameRow}`);
    }
  }
  if (report.p95 === null) {
    lines.push("Target 50 ms (engine speed, p95): not measured by this tool");
  } else if (report.targetRow) {
    // A report that sets the line beside the target without judging it (the
    // worker round trip of the viewer, which is not the approved path).
    lines.push(report.targetRow);
  } else if (report.targetApplies === false) {
    lines.push("Target 50 ms (engine speed, p95): applies to the typical request only; this case is a recorded baseline");
  } else {
    const verdict = report.p95 < TARGET_P95_MS ? "met" : "missed";
    lines.push(
      `Target 50 ms (engine speed, p95): ${verdict} (${milliseconds(report.p95)} against ${TARGET_P95_MS} ms; a target, not a gate)`,
    );
  }
  if (report.fps === null) {
    lines.push("Target 60 FPS (zoom frame rate): not measured by this tool");
  } else {
    const verdict = report.fps >= TARGET_FPS ? "met" : "missed";
    lines.push(
      `Target 60 FPS (zoom frame rate): ${verdict} (${report.fps.toFixed(1)} FPS overall against ${TARGET_FPS} FPS; ${report.fpsRule}; a target, not a gate)`,
    );
  }
  for (const note of report.notes) {
    lines.push(`Note: ${note}`);
  }
  return lines.join("\n");
}
