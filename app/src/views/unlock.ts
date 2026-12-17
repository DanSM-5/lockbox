import { api } from "../api.ts";
import type { FileInfo, ListEntry, OpenRequest, UnlockResult } from "../api.ts";
import { busy, clear, errorNotice, h, notice, passwordField, progressPanel } from "../dom.ts";
import { formatBytes, plural } from "../format.ts";
import type { Ctx } from "./context.ts";

const state = {
  path: "",
  file: null as FileInfo | null,
  dest: "",
  error: null as unknown,
};

let rerender: (() => void) | null = null;

/** Opens a file for unlocking (from the picker, drag and drop or a double-click). */
export async function openForUnlock(path: string): Promise<void> {
  state.path = path;
  state.file = null;
  state.error = null;
  try {
    state.file = await api.inspectFile(path);
    state.dest = state.file.dir;
  } catch (e) {
    state.error = e;
  }
  rerender?.();
}

export function renderUnlock(root: HTMLElement, ctx: Ctx): void {
  rerender = () => {
    if (root.isConnected) {
      clear(root);
      renderUnlock(root, ctx);
    }
  };
  const out = h("div", { class: "messages" });
  const choose = h("button", { type: "button", class: state.file ? "" : "primary" }, state.file ? "Choose another file…" : "Choose a locked file…");
  choose.addEventListener("click", () =>
    busy(choose, out, async () => {
      const p = await api.pickLockedFile();
      if (p) await openForUnlock(p);
    }),
  );

  root.append(h("h1", {}, "Unlock a file"));
  const fileCard = h("section", { class: "card" }, h("h2", {}, "1. Which file"));
  if (state.file) {
    fileCard.append(h("p", { class: "path" }, h("strong", {}, state.file.name), " ", h("span", { class: "muted" }, formatBytes(state.file.size))));
  } else {
    fileCard.append(h("p", { class: "empty" }, "Choose a file ending in .age, or drop it on this window."));
  }
  if (state.error) fileCard.append(errorNotice(state.error));
  fileCard.append(choose);
  root.append(fileCard);
  if (!state.file) return;
  const file = state.file;

  // --- Key or passphrase
  const keyCard = h("section", { class: "card" }, h("h2", {}, "2. Open it"));
  let secret: HTMLInputElement | null = null;
  if (file.needs === "passphrase") {
    const f = passwordField("The file's passphrase", "file-pass");
    secret = f.input;
    keyCard.append(h("p", { class: "muted" }, "This file was locked with a passphrase."), f.field);
  } else if (!ctx.info.hasKey) {
    keyCard.append(notice("error", "This file opens with a key, and you don't have one yet.", "If you have a key backup, import it on the Keys page."));
  } else {
    const f = passwordField("Your key's passphrase", "key-pass");
    secret = f.input;
    keyCard.append(h("p", { class: "muted" }, "This file opens with a key. Your key is protected by your passphrase."), f.field);
  }
  root.append(keyCard);

  // --- Destination
  const destCard = h(
    "section",
    { class: "card" },
    h("h2", {}, "3. Where to put the files"),
    h("p", { class: "path" }, state.dest, h("br", {}), h("span", { class: "muted" }, "A new folder is created there; nothing is overwritten.")),
  );
  const change = h("button", { type: "button" }, "Change…");
  change.addEventListener("click", () =>
    busy(change, out, async () => {
      const p = await api.pickFolder("Unlock into which folder?", state.dest || null);
      if (p) {
        state.dest = p;
        rerender?.();
      }
    }),
  );
  destCard.append(change);
  root.append(destCard);

  const request = (): OpenRequest | null => {
    const value = secret?.value ?? "";
    if (!secret || value.length === 0) {
      clear(out);
      out.append(notice("error", "Type the passphrase first."));
      secret?.focus();
      return null;
    }
    return file.needs === "passphrase"
      ? { path: state.path, passphrase: value, keyPassphrase: null }
      : { path: state.path, passphrase: null, keyPassphrase: value };
  };

  const unlockBtn = h("button", { type: "button", class: "primary big-button", disabled: !secret }, "Unlock");
  const peekBtn = h("button", { type: "button", disabled: !secret }, "See what's inside");
  unlockBtn.addEventListener("click", () => {
    const req = request();
    if (req) void run(root, ctx, "Unlocking…", (p) => api.unlock(req, state.dest, p), showUnlocked);
  });
  peekBtn.addEventListener("click", () => {
    const req = request();
    if (req) void run(root, ctx, "Checking the file…", (p) => api.listContents(req, p), showListing);
  });
  secret?.addEventListener("keydown", (e) => {
    if (e.key === "Enter") unlockBtn.click();
  });
  root.append(out, h("div", { class: "actions" }, peekBtn, unlockBtn));
  secret?.focus();
}

async function run<T>(
  root: HTMLElement,
  ctx: Ctx,
  title: string,
  job: (onProgress: Parameters<typeof api.unlock>[2]) => Promise<T>,
  done: (root: HTMLElement, ctx: Ctx, result: T) => void,
): Promise<void> {
  const panel = progressPanel(title, () => void api.cancelJob());
  root.replaceChildren(panel.el);
  try {
    done(root, ctx, await job(panel.update));
  } catch (e) {
    rerender?.();
    const n = errorNotice(e);
    root.querySelector(".messages")?.append(n);
    n.scrollIntoView({ block: "center" });
  }
}

function showUnlocked(root: HTMLElement, ctx: Ctx, r: UnlockResult): void {
  state.file = null;
  state.path = "";
  const warnings = r.warnings.length
    ? h("details", { class: "warnings" }, h("summary", {}, `${plural(r.warnings.length, "item")} needed attention`), h("ul", {}, ...r.warnings.map((w) => h("li", {}, w))))
    : h("span", {});
  root.replaceChildren(
    h("h1", {}, "Unlocked"),
    notice("ok", `${plural(r.files, "file")} unlocked into:`, r.output),
    warnings,
    h(
      "div",
      { class: "actions" },
      h("button", { type: "button", onclick: () => ctx.go("home") }, "Finish"),
      h("button", { type: "button", class: "primary", onclick: () => void api.openPath(r.output) }, "Open folder"),
    ),
  );
}

function showListing(root: HTMLElement, _ctx: Ctx, entries: ListEntry[]): void {
  const files = entries.filter((e) => !e.isDir);
  const total = files.reduce((s, e) => s + e.size, 0);
  root.replaceChildren(
    h("h1", {}, "What's inside"),
    notice("ok", `The file is intact: ${plural(files.length, "file")}, ${formatBytes(total)}.`),
    h(
      "ul",
      { class: "listing" },
      ...entries.map((e) => h("li", {}, h("span", { "aria-hidden": "true" }, e.isDir ? "📁 " : "📄 "), e.path, e.isDir ? "" : h("span", { class: "muted" }, `  ${formatBytes(e.size)}`))),
    ),
    h("div", { class: "actions" }, h("button", { type: "button", class: "primary", onclick: () => rerender?.() }, "Back")),
  );
}
