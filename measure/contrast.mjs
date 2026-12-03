// The contrast helper shared by measure/browser-checks.mjs and
// measure/recorded-checks.mjs (Bolt 8, unit U7; performance design P4, NFR6.2).
//
// WCAG 2 relative luminance and contrast ratio, written once. The browser checks
// read computed styles inside the page, so the page-side form of the same
// functions is given as source text (`contrastHelperSource`) to be evaluated in
// the page; the Node-side form is exported for the tests and for the checks'
// own decisions. The method is the one browser-checks.mjs used inline (AX-27,
// AX-28), moved here unchanged: a design aim, reported and never a gate.

/** The red, green and blue of a CSS colour such as "rgb(10, 20, 30)" or "rgba(0, 0, 0, 0.5)": { rgb: [r, g, b], alpha }. */
export function parseColor(css) {
  const numbers = String(css).match(/[\d.]+/g);
  if (numbers === null || numbers.length < 3) throw new Error(`not a colour: ${css}`);
  const [red, green, blue, alpha] = numbers.map(Number);
  return { rgb: [red, green, blue], alpha: alpha === undefined ? 1 : alpha };
}

/** The WCAG relative luminance of an [r, g, b] colour (0 to 255 each). */
export function relativeLuminance(rgb) {
  const channel = (value) => {
    const scaled = value / 255;
    return scaled <= 0.03928 ? scaled / 12.92 : ((scaled + 0.055) / 1.055) ** 2.4;
  };
  return 0.2126 * channel(rgb[0]) + 0.7152 * channel(rgb[1]) + 0.0722 * channel(rgb[2]);
}

/** The WCAG contrast ratio of two [r, g, b] colours: (lighter + 0.05) / (darker + 0.05). */
export function contrastRatio(first, second) {
  const [lighter, darker] = [relativeLuminance(first), relativeLuminance(second)].sort((a, b) => b - a);
  return (lighter + 0.05) / (darker + 0.05);
}

/**
 * JavaScript source that, evaluated in the page, defines `rgb(css)`, `lum(rgb)`,
 * `ratio(a, b)` and `background(element)` (the first ancestor-or-self background
 * colour that is not transparent, white when there is none). Function
 * declarations, so that they are also properties of a Node `vm` context.
 */
export function contrastHelperSource() {
  return `
function rgb(c) { return c.match(/[\\d.]+/g).slice(0, 3).map(Number); }
function lum(c) { var f = function (v) { v /= 255; return v <= 0.03928 ? v / 12.92 : Math.pow((v + 0.055) / 1.055, 2.4); }; return 0.2126 * f(c[0]) + 0.7152 * f(c[1]) + 0.0722 * f(c[2]); }
function ratio(a, b) { var s = [lum(a), lum(b)].sort(function (x, y) { return y - x; }); return (s[0] + 0.05) / (s[1] + 0.05); }
function background(el) { for (var n = el; n; n = n.parentElement) { var c = getComputedStyle(n).backgroundColor; var m = c.match(/[\\d.]+/g); if (m && (m.length < 4 || Number(m[3]) > 0)) return rgb(c); } return [255, 255, 255]; }
`;
}
