// QR codes (D-034): drawing the module grid the backend makes, and the full-screen view that
// shows one. Always dark on white with a 4-module quiet zone, in both themes, so it scans.

import type { QrView } from "./api.ts";
import { api } from "./api.ts";
import { h } from "./dom.ts";
import { t } from "./i18n/index.ts";
import { closeSubview, openSubview } from "./subview.ts";

const QUIET = 4;

/** SVG path data for the dark modules: one rectangle per horizontal run, offset by the quiet zone. */
export function qrPath(qr: QrView): string {
  const parts: string[] = [];
  for (let y = 0; y < qr.width; y++) {
    let x = 0;
    while (x < qr.width) {
      if (qr.modules[y * qr.width + x] !== "1") {
        x++;
        continue;
      }
      const start = x;
      while (x < qr.width && qr.modules[y * qr.width + x] === "1") x++;
      parts.push(`M${start + QUIET} ${y + QUIET}h${x - start}v1h-${x - start}z`);
    }
  }
  return parts.join("");
}

const SVG = "http://www.w3.org/2000/svg";

/** The QR code as an SVG element that scales to its container. */
export function qrSvg(qr: QrView, label: string): SVGSVGElement {
  const side = qr.width + 2 * QUIET;
  const svg = document.createElementNS(SVG, "svg");
  svg.setAttribute("viewBox", `0 0 ${side} ${side}`);
  svg.setAttribute("class", "qr");
  svg.setAttribute("role", "img");
  svg.setAttribute("aria-label", label);
  svg.setAttribute("shape-rendering", "crispEdges");
  const bg = document.createElementNS(SVG, "rect");
  bg.setAttribute("width", String(side));
  bg.setAttribute("height", String(side));
  bg.setAttribute("fill", "#fff");
  const path = document.createElementNS(SVG, "path");
  path.setAttribute("d", qrPath(qr));
  path.setAttribute("fill", "#000");
  svg.append(bg, path);
  return svg;
}

export interface QrScreen {
  title: string;
  /** Shown under the title, e.g. whose key it is. */
  subtitle?: string;
  qr: QrView;
  /** Extra content under the QR code (the key as text, a transfer code, a warning…). */
  body?: (Node | string)[];
  /** Extra buttons next to Close. */
  actions?: HTMLButtonElement[];
  /** Private content: blocks screenshots on Android (D-035). */
  secure?: boolean;
  /** Called once when the view closes, however it closes. */
  onClose?: () => void;
}

/** Shows a QR code full-screen. The phone's Back button closes it, like Close. */
export function showQr(screen: QrScreen): { close: () => void } {
  const android = document.documentElement.dataset.platform === "android";
  const close = h("button", { type: "button", class: "primary" }, t("common.close"));
  const dialog = h(
    "dialog",
    { class: "modal qr-view" },
    h("h2", {}, screen.title),
    screen.subtitle ? h("p", { class: "muted" }, screen.subtitle) : "",
    h("div", { class: "qr-box" }, qrSvg(screen.qr, screen.title)),
    ...(screen.body ?? []),
    h("div", { class: "actions" }, ...(screen.actions ?? []), close),
  );
  let closed = false;
  const finish = (): void => {
    if (closed) return;
    closed = true;
    if (dialog.open) dialog.close();
    dialog.remove();
    if (android) void api.qrScreen(false, false).catch(() => {});
    screen.onClose?.();
  };
  close.addEventListener("click", closeSubview);
  dialog.addEventListener("cancel", (e) => {
    e.preventDefault(); // Escape goes through history too, like Back
    closeSubview();
  });
  document.body.append(dialog);
  dialog.showModal();
  openSubview(finish);
  if (android) void api.qrScreen(true, screen.secure ?? false).catch(() => {});
  close.focus();
  return { close: closeSubview };
}

/** A button that shares text on Android (share sheet) or copies it on desktop. */
export function shareTextButton(text: string, onDone: (copied: boolean) => void): HTMLButtonElement {
  const android = document.documentElement.dataset.platform === "android";
  const b = h("button", { type: "button" }, android ? t("keys.share") : t("keys.copy"));
  b.addEventListener("click", async () => {
    if (android) {
      await api.shareText(text, t("keys.share.title"));
      onDone(false);
      return;
    }
    await copyText(text);
    onDone(true);
  });
  return b;
}

/** Copies text to the clipboard, falling back to the old way where the async API isn't allowed. */
export async function copyText(text: string): Promise<void> {
  try {
    await navigator.clipboard.writeText(text);
  } catch {
    const area = h("textarea", { readonly: true, class: "sr-only" });
    area.value = text;
    document.body.append(area);
    area.select();
    document.execCommand("copy");
    area.remove();
  }
}
