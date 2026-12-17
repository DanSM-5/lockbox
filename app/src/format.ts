// Formatting helpers. Pure apart from the current language; unit-tested in
// tests/format.test.ts.

import { language, tn } from "./i18n/index.ts";

const UNITS = ["KB", "MB", "GB", "TB"] as const;

/** 1536 → "1.5 KB" ("1,5 KB" in Spanish). 1024-based units, like the Windows file manager. */
export function formatBytes(n: number): string {
  if (!Number.isFinite(n) || n < 0) return "?";
  if (n < 1024) return tn("bytes", n);
  let unit = -1;
  let value = n;
  while (value >= 1024 && unit < UNITS.length - 1) {
    value /= 1024;
    unit++;
  }
  const digits = value >= 100 ? 0 : 1;
  const number = value.toLocaleString(language(), { minimumFractionDigits: digits, maximumFractionDigits: digits });
  return `${number} ${UNITS[unit]}`;
}

/** "3 files", "1 file", in the UI language. */
export function formatFiles(n: number): string {
  return tn("files", n);
}

/** Whole percent, clamped to 0–100. An unknown total counts as 0%. */
export function percent(done: number, total: number): number {
  if (total <= 0) return 0;
  return Math.max(0, Math.min(100, Math.floor((done / total) * 100)));
}

/** The last part of a path, for either separator. */
export function baseName(path: string): string {
  const parts = path.split(/[\\/]+/).filter(Boolean);
  return parts.at(-1) ?? path;
}

/** Joins a folder and a file name using the folder's own separator style. */
export function joinPath(dir: string, name: string): string {
  const sep = dir.includes("\\") && !dir.includes("/") ? "\\" : "/";
  return dir.endsWith(sep) ? dir + name : dir + sep + name;
}
