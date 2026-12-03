// Tests of measure/contrast.mjs (Bolt 8, unit U7; performance design P4, NFR6.2):
// the WCAG contrast helper moved out of measure/browser-checks.mjs so that
// measure/recorded-checks.mjs uses the same method for the banner. They need no
// browser: the page-side source is run in a Node `vm` context with a stand-in for
// getComputedStyle.
//
//   node --test measure/contrast.test.mjs
//
// Written before the move: against the checkpoint-1 skeleton these fail on
// behaviour.

import assert from "node:assert/strict";
import test from "node:test";
import vm from "node:vm";

import { contrastHelperSource, contrastRatio, parseColor, relativeLuminance } from "./contrast.mjs";

const WHITE = [255, 255, 255];
const BLACK = [0, 0, 0];
const near = (actual, wanted, label) => assert.ok(Math.abs(actual - wanted) < 1e-9, `${label}: ${actual} is not ${wanted}`);

test("relative luminance: white is 1, black is 0, and mid grey follows the WCAG curve", () => {
  near(relativeLuminance(WHITE), 1, "white");
  near(relativeLuminance(BLACK), 0, "black");
  // sRGB 128 is 0.2158605 after linearisation.
  near(relativeLuminance([128, 128, 128]), 0.21586050011389926, "grey");
  // The channel weights: pure red, green and blue.
  near(relativeLuminance([255, 0, 0]), 0.2126, "red");
  near(relativeLuminance([0, 255, 0]), 0.7152, "green");
  near(relativeLuminance([0, 0, 255]), 0.0722, "blue");
});

test("the low end of the curve is linear (a channel at or below 0.03928 is divided by 12.92)", () => {
  near(relativeLuminance([10, 10, 10]), 10 / 255 / 12.92, "dark");
});

test("contrast ratio: white on black is 21, equal colours are 1, and the order of the arguments does not matter", () => {
  near(contrastRatio(WHITE, BLACK), 21, "white on black");
  near(contrastRatio(BLACK, WHITE), 21, "black on white");
  near(contrastRatio([12, 34, 56], [12, 34, 56]), 1, "same");
  // #767676 on white is the classic 4.54:1.
  assert.equal(contrastRatio([0x76, 0x76, 0x76], WHITE).toFixed(2), "4.54");
});

test("parsing a computed colour: rgb and rgba, with and without alpha", () => {
  assert.deepEqual(parseColor("rgb(10, 20, 30)"), { rgb: [10, 20, 30], alpha: 1 });
  assert.deepEqual(parseColor("rgba(1, 2, 3, 0.5)"), { rgb: [1, 2, 3], alpha: 0.5 });
  assert.deepEqual(parseColor("rgba(0, 0, 0, 0)"), { rgb: [0, 0, 0], alpha: 0 });
  assert.throws(() => parseColor("not a colour"), /colour/);
});

// ---------------------------------------------------------------------------
// The page-side source
// ---------------------------------------------------------------------------

/** A context in which the helper source runs, with a stand-in DOM: elements carry a background and a parent. */
function pageContext() {
  const context = vm.createContext({
    getComputedStyle: (element) => ({ backgroundColor: element.background, color: element.color }),
  });
  vm.runInContext(contrastHelperSource(), context);
  return context;
}

test("the page-side source defines rgb, lum, ratio and background", () => {
  const context = pageContext();
  for (const name of ["rgb", "lum", "ratio", "background"]) assert.equal(typeof context[name], "function", `${name} is defined`);
});

test("the page-side ratio and luminance agree with the Node-side ones", () => {
  const context = pageContext();
  const white = context.rgb("rgb(255, 255, 255)");
  const black = context.rgb("rgb(0, 0, 0)");
  near(context.ratio(white, black), 21, "page-side white on black");
  near(context.lum(context.rgb("rgb(128, 128, 128)")), relativeLuminance([128, 128, 128]), "page-side grey");
  near(context.ratio(context.rgb("rgb(118, 118, 118)"), white), contrastRatio([118, 118, 118], WHITE), "page-side #767676");
});

test("the page-side background is the first ancestor-or-self background that is not transparent, else white", () => {
  const context = pageContext();
  const root = { background: "rgba(0, 0, 0, 0)", parentElement: null };
  const card = { background: "rgb(20, 30, 40)", parentElement: root };
  const text = { background: "rgba(0, 0, 0, 0)", parentElement: card };
  assert.deepEqual(Array.from(context.background(text)), [20, 30, 40], "the card behind the text");
  assert.deepEqual(Array.from(context.background(card)), [20, 30, 40], "itself");
  assert.deepEqual(Array.from(context.background(root)), [255, 255, 255], "nothing opaque: white");
});
