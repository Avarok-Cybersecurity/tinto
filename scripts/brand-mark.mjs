// Generates the tinto mark: an escape bracket followed by three tinted runs of text, the
// shape a styled terminal line takes. Colours come from assets/palette.json (SSOT).
// Usage: node scripts/brand-mark.mjs   (writes assets/mark.svg and assets/mark-ondark.svg)
import { readFileSync, writeFileSync } from 'node:fs';
import { fileURLToPath } from 'node:url';

const ASSETS = new URL('../assets/', import.meta.url);
const BRACKET = 'M18 8 H8 V56 H18';
const STROKE = 6;
const RUNS = [
  { x: 24, y: 12, w: 34, tint: 'dye' },
  { x: 24, y: 28, w: 24, tint: 'ink' },
  { x: 24, y: 44, w: 30, tint: 'dye' },
];
const RUN_H = 9;

export function markBody(colors) {
  const bracket = `<path d="${BRACKET}" fill="none" stroke="${colors.ink}" stroke-width="${STROKE}" stroke-linecap="round" stroke-linejoin="round"/>`;
  const runs = RUNS.map(
    (r) => `<rect x="${r.x}" y="${r.y}" width="${r.w}" height="${RUN_H}" rx="4.5" fill="${colors[r.tint]}"/>`,
  );
  return [bracket, ...runs].join('\n  ');
}

export function loadPalette() {
  return JSON.parse(readFileSync(new URL('palette.json', ASSETS), 'utf8'));
}

function markSvg(colors, name) {
  return `<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 64 64" width="64" height="64" role="img" aria-label="${name}">
  <title>${name}</title>
  ${markBody(colors)}
</svg>
`;
}

if (process.argv[1] === fileURLToPath(import.meta.url)) {
  const p = loadPalette();
  writeFileSync(new URL('mark.svg', ASSETS), markSvg(p.mark.light, p.name));
  writeFileSync(new URL('mark-ondark.svg', ASSETS), markSvg(p.mark.dark, p.name));
  console.log('wrote assets/mark.svg, assets/mark-ondark.svg');
}
