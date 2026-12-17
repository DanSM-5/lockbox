// The list of things to lock. Pure functions, unit-tested in tests/selection.test.ts.

export interface Item {
  path: string;
  name: string;
  isDir: boolean;
  size: number;
  files: number;
}

function separatorOf(path: string): string {
  return /^[A-Za-z]:\\/.test(path) || (path.includes("\\") && !path.includes("/")) ? "\\" : "/";
}

function normalise(path: string): string {
  const sep = separatorOf(path);
  let p = path.length > 1 && path.endsWith(sep) ? path.slice(0, -1) : path;
  if (sep === "\\") p = p.toLowerCase(); // Windows paths are case-insensitive
  return p;
}

/** True if `child` is inside the folder `parent` (not equal to it). */
export function isInside(child: string, parent: string): boolean {
  const c = normalise(child);
  const p = normalise(parent);
  const sep = separatorOf(parent);
  return c.length > p.length && c.startsWith(p.endsWith(sep) ? p : p + sep);
}

export interface MergeResult {
  items: Item[];
  /** Names that were already covered by the selection. */
  skipped: string[];
}

/**
 * Adds items to a selection, skipping duplicates and anything already inside a selected
 * folder; a newly added folder replaces items it contains.
 */
export function mergeItems(current: readonly Item[], added: readonly Item[]): MergeResult {
  const items = [...current];
  const skipped: string[] = [];
  for (const item of added) {
    const covered = items.some(
      (i) => normalise(i.path) === normalise(item.path) || (i.isDir && isInside(item.path, i.path)),
    );
    if (covered) {
      skipped.push(item.name);
      continue;
    }
    if (item.isDir) {
      for (let k = items.length - 1; k >= 0; k--) {
        if (isInside(items[k]!.path, item.path)) items.splice(k, 1);
      }
    }
    items.push(item);
  }
  return { items, skipped };
}

export function removeItem(items: readonly Item[], path: string): Item[] {
  return items.filter((i) => i.path !== path);
}

export function totals(items: readonly Item[]): { size: number; files: number } {
  return items.reduce((t, i) => ({ size: t.size + i.size, files: t.files + i.files }), { size: 0, files: 0 });
}
