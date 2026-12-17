// Compression choices as the user sees them (D-004). Labels come from the dictionaries
// (`compression.<value>` and `compression.<value>.hint`).

export type Compression = "gzip" | "xz" | "zstd" | "bzip2" | "none";

export interface CompressionChoice {
  value: Compression;
  extension: string;
  advanced: boolean;
}

export const COMPRESSIONS: readonly CompressionChoice[] = [
  { value: "gzip", extension: ".tar.gz.age", advanced: false },
  { value: "xz", extension: ".tar.xz.age", advanced: false },
  { value: "zstd", extension: ".tar.zst.age", advanced: false },
  { value: "none", extension: ".tar.age", advanced: false },
  { value: "bzip2", extension: ".tar.bz2.age", advanced: true },
];

export function isCompression(v: string): v is Compression {
  return COMPRESSIONS.some((c) => c.value === v);
}

/** Replaces a locked file name's layer extensions to match a compression. */
export function withCompression(fileName: string, c: Compression): string {
  const base = fileName.replace(/(\.tar)?(\.(gz|xz|zst|bz2))?\.age$/i, "");
  const ext = COMPRESSIONS.find((x) => x.value === c)!.extension;
  return base + ext;
}
