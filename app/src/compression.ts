// Compression choices as the user sees them (D-004).

export type Compression = "gzip" | "xz" | "zstd" | "bzip2" | "none";

export interface CompressionChoice {
  value: Compression;
  label: string;
  hint: string;
  extension: string;
  advanced: boolean;
}

export const COMPRESSIONS: readonly CompressionChoice[] = [
  { value: "gzip", label: "Standard", hint: "Opens everywhere", extension: ".tar.gz.age", advanced: false },
  { value: "xz", label: "Smaller", hint: "Smallest files, slower", extension: ".tar.xz.age", advanced: false },
  { value: "zstd", label: "Faster", hint: "Quick, still small", extension: ".tar.zst.age", advanced: false },
  { value: "none", label: "No compression", hint: "For photos and videos", extension: ".tar.age", advanced: false },
  { value: "bzip2", label: "bzip2", hint: "Older format", extension: ".tar.bz2.age", advanced: true },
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
