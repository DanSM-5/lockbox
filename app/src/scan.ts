// Reading QR codes from pictures (D-034, D-037). Desktop: the WebView decodes the picture and
// the backend finds the QR in its grayscale pixels (no image libraries). Android: the plugin
// does both with ZXing.

import { api } from "./api.ts";
import { t } from "./i18n/index.ts";

/** Pictures are scaled down to this on their longer side: plenty for a QR code. */
const MAX_SIDE = 2400;

export type PictureResult = { kind: "cancelled" } | { kind: "none" } | { kind: "text"; text: string };

/** Lets the person pick a picture and reads the QR code in it. */
export async function readQrFromPicture(): Promise<PictureResult> {
  if (document.documentElement.dataset.platform === "android") {
    const r = await api.scanPicture();
    if (r.cancelled) return { kind: "cancelled" };
    return r.text === null ? { kind: "none" } : { kind: "text", text: r.text };
  }
  const bytes = await api.pickPicture(t("scan.pictureTitle"), t("scan.pictures"));
  if (bytes.byteLength === 0) return { kind: "cancelled" };
  let bitmap: ImageBitmap;
  try {
    bitmap = await createImageBitmap(new Blob([bytes]));
  } catch {
    throw { code: "noQr", message: "" };
  }
  const { width, height, pixels } = grayscale(bitmap);
  const text = await api.decodeQr(width, height, pixels);
  return text === null ? { kind: "none" } : { kind: "text", text };
}

/** Draws the picture (scaled down if needed) and turns it into one byte of gray per pixel. */
function grayscale(bitmap: ImageBitmap): { width: number; height: number; pixels: Uint8Array } {
  const scale = Math.min(1, MAX_SIDE / Math.max(bitmap.width, bitmap.height));
  const width = Math.max(1, Math.round(bitmap.width * scale));
  const height = Math.max(1, Math.round(bitmap.height * scale));
  const canvas = document.createElement("canvas");
  canvas.width = width;
  canvas.height = height;
  const ctx = canvas.getContext("2d", { willReadFrequently: true });
  if (!ctx) throw { code: "noQr", message: "" };
  ctx.fillStyle = "#fff"; // transparent pixels count as white
  ctx.fillRect(0, 0, width, height);
  ctx.drawImage(bitmap, 0, 0, width, height);
  bitmap.close();
  return { width, height, pixels: toGray(ctx.getImageData(0, 0, width, height).data) };
}

/** RGBA → luma (ITU-R BT.601 weights, in integers). */
export function toGray(rgba: Uint8ClampedArray | Uint8Array): Uint8Array {
  const out = new Uint8Array(rgba.length / 4);
  for (let i = 0, j = 0; j < out.length; i += 4, j++) {
    out[j] = (rgba[i] * 299 + rgba[i + 1] * 587 + rgba[i + 2] * 114 + 500) / 1000;
  }
  return out;
}
