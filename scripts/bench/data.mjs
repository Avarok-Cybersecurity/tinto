// Loads benchmark JSON lines and reduces them to medians per cell. The single source for the
// generated table, the charts and every number quoted elsewhere.
import { readFileSync } from 'node:fs';

export function loadRecords(files) {
  const records = files.flatMap((file) =>
    readFileSync(file, 'utf8')
      .split('\n')
      .filter((line) => line.trim() !== '')
      .map((line) => JSON.parse(line)),
  );
  const machines = new Set(records.map((r) => `${r.cpu}, ${r.cores} cores, ${r.ramGB} GB, ${r.os}, ${r.rustc}`));
  if (machines.size !== 1) throw new Error(`results mix machines: ${[...machines].join(' | ')}`);
  return { records, machine: [...machines][0] };
}

export function median(values) {
  if (values.length === 0) return null;
  const s = [...values].sort((a, b) => a - b);
  const mid = Math.floor(s.length / 2);
  return s.length % 2 === 1 ? s[mid] : (s[mid - 1] + s[mid]) / 2;
}

const select = (records, contender, workload, threads) =>
  records.filter((r) => r.contender === contender && r.workload === workload && r.threads === threads);

/** Median ns/op of one cell over its repetitions, or null when the cell was not measured. */
export function cell(records, contender, workload, threads) {
  return median(select(records, contender, workload, threads).map((r) => r.nsPerOp));
}

/** Median allocations per operation of one cell. */
export function allocs(records, contender, workload, threads) {
  return median(select(records, contender, workload, threads).map((r) => r.allocsPerOp));
}

/** The highest 1-minute load recorded while any cell ran. */
export const maxLoad = (records) => Math.max(...records.map((r) => r.load1));

export function reps(records) {
  const counts = new Map();
  for (const r of records) {
    const key = `${r.contender}/${r.workload}/${r.threads}`;
    counts.set(key, (counts.get(key) ?? 0) + 1);
  }
  return Math.min(...counts.values());
}

export const fmtNs = (v) => (v === null ? '–' : v >= 1000 ? `${(v / 1000).toFixed(v >= 1e4 ? 1 : 2)} µs` : `${v.toFixed(v >= 100 ? 0 : v >= 10 ? 1 : 2)} ns`);
export const fmtRatio = (ours, theirs) => (ours === null || theirs === null ? '–' : `${(theirs / ours).toFixed(2)}×`);
export const fmtAllocs = (v) => (v === null ? '–' : `${Math.round(v * 100) / 100}`);
