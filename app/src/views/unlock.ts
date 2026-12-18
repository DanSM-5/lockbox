import { api } from "../api.ts";
import type { FileInfo, ListEntry, OpenRequest, UnlockResult, UnlockWarning } from "../api.ts";
import { busy, clear, errorNotice, h, notice, passwordField, progressPanel } from "../dom.ts";
import { formatBytes, formatFiles } from "../format.ts";
import { t, tn } from "../i18n/index.ts";
import { closeSubview, openSubview } from "../subview.ts";
import type { Ctx } from "./context.ts";

const state = {
  path: "",
  file: null as FileInfo | null,
  dest: "",
  error: null as unknown,
  /** What's typed in the passphrase box; kept while the person stays on this screen. */
  secret: "",
};

/** Forgets the typed passphrase. Called when leaving the Unlock screen. */
export function forgetUnlockSecret(): void {
  state.secret = "";
}

let rerender: (() => void) | null = null;

/** Opens a file for unlocking (from the picker, drag and drop or a double-click). */
export async function openForUnlock(path: string): Promise<void> {
  const needed = state.file?.needs;
  // Android: drop the copy of the previous file (D-025). Ignored on desktop.
  if (state.path && state.path !== path) void api.discardTemp([state.path]).catch(() => undefined);
  state.path = path;
  state.file = null;
  state.error = null;
  try {
    state.file = await api.inspectFile(path);
    state.dest = state.file.dir;
    // A different kind of passphrase is needed: what was typed can't be right.
    if (state.file.needs !== needed) state.secret = "";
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
  const choose = h("button", { type: "button", class: state.file ? "" : "primary" }, state.file ? t("unlock.chooseAnother") : t("unlock.choose"));
  choose.addEventListener("click", () =>
    busy(choose, out, async () => {
      const p = await api.pickLockedFile(t("dialog.pickLocked"), t("dialog.lockedFiles"), t("dialog.allFiles"));
      if (p) await openForUnlock(p);
    }),
  );

  root.append(h("h1", {}, t("unlock.title")));
  const fileCard = h("section", { class: "card" }, h("h2", {}, t("unlock.which")));
  if (state.file) {
    fileCard.append(h("p", { class: "path" }, h("strong", {}, state.file.name), " ", h("span", { class: "muted" }, formatBytes(state.file.size))));
  } else {
    fileCard.append(h("p", { class: "empty" }, t(ctx.info.platform === "android" ? "unlock.empty.android" : "unlock.empty")));
  }
  if (state.error) fileCard.append(errorNotice(state.error));
  fileCard.append(choose);
  root.append(fileCard);
  if (!state.file) return;
  const file = state.file;

  // --- Key or passphrase
  const keyCard = h("section", { class: "card" }, h("h2", {}, t("unlock.open")));
  let secret: HTMLInputElement | null = null;
  if (file.needs === "passphrase") {
    const f = passwordField(t("unlock.filePassphrase"), "file-pass");
    secret = f.input;
    keyCard.append(h("p", { class: "muted" }, t("unlock.lockedWithPassphrase")), f.field);
  } else if (!ctx.info.hasKey) {
    keyCard.append(notice("error", t("unlock.needsKey"), t("unlock.needsKey.detail")));
  } else {
    const f = passwordField(t("unlock.keyPassphrase"), "key-pass");
    secret = f.input;
    keyCard.append(h("p", { class: "muted" }, t("unlock.lockedWithKey")), f.field);
  }
  if (secret) {
    const input = secret;
    input.value = state.secret;
    input.addEventListener("input", () => {
      state.secret = input.value;
    });
  }
  root.append(keyCard);

  // --- Destination
  const destCard = h(
    "section",
    { class: "card" },
    h("h2", {}, t("unlock.where")),
    h("p", { class: "path" }, state.dest, h("br", {}), h("span", { class: "muted" }, t("unlock.where.hint"))),
  );
  const change = h("button", { type: "button" }, t("common.change"));
  change.addEventListener("click", () =>
    busy(change, out, async () => {
      const p = await api.pickFolder(t("dialog.unlockInto"), state.dest || null);
      if (p) {
        state.dest = p;
        rerender?.();
      }
    }),
  );
  destCard.append(change);
  // On Android the folder is chosen after unlocking (D-025).
  const android = ctx.info.platform === "android";
  if (!android) root.append(destCard);

  const request = (): OpenRequest | null => {
    const value = secret?.value ?? "";
    if (!secret || value.length === 0) {
      clear(out);
      out.append(notice("error", t("unlock.typeFirst")));
      secret?.focus();
      return null;
    }
    return file.needs === "passphrase"
      ? { path: state.path, passphrase: value, keyPassphrase: null }
      : { path: state.path, passphrase: null, keyPassphrase: value };
  };

  const unlockBtn = h("button", { type: "button", class: "primary big-button", disabled: !secret }, t("unlock.go"));
  const peekBtn = h("button", { type: "button", disabled: !secret }, t("unlock.peek"));
  unlockBtn.addEventListener("click", () => {
    const req = request();
    if (req) void run(root, ctx, t("unlock.progress"), (p) => api.unlock(req, state.dest, p), showUnlocked);
  });
  peekBtn.addEventListener("click", () => {
    const req = request();
    if (req) void run(root, ctx, t("unlock.checking"), (p) => api.listContents(req, p), showListing);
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
  state.secret = "";
  if (ctx.info.platform === "android") {
    showSaveUnlocked(root, ctx, r);
    return;
  }
  const warnings = warningsList(r.warnings);
  root.replaceChildren(
    h("h1", {}, t("unlock.done")),
    notice("ok", tn("unlock.done.summary", r.files), r.output),
    warnings,
    h(
      "div",
      { class: "actions" },
      h("button", { type: "button", onclick: () => ctx.go("home") }, t("common.finish")),
      h("button", { type: "button", class: "primary", onclick: () => void api.openPath(r.output) }, t("unlock.openFolder")),
    ),
  );
}

/** Android: the files were unlocked in app storage; the person picks the folder to put them in. */
function showSaveUnlocked(root: HTMLElement, ctx: Ctx, r: UnlockResult): void {
  const status = h("div", { class: "messages" });
  const saveButton = h("button", { type: "button", class: "primary" }, t("unlock.saveNow"));
  const finish = h("button", { type: "button" }, t("common.finish"));
  finish.addEventListener("click", () => {
    // The unlocked copy sits next to the copy of the locked file: both go.
    void api.discardTemp([r.output]);
    ctx.go("home");
  });
  const save = () =>
    busy(saveButton, status, async () => {
      const place = await api.exportFolder(r.output);
      if (place) {
        status.append(notice("ok", t("unlock.saved", { place })));
        saveButton.hidden = true;
        finish.classList.add("primary");
      } else {
        status.append(notice("info", t("unlock.notSaved")));
      }
    });
  saveButton.addEventListener("click", () => void save());
  root.replaceChildren(
    h("h1", {}, t("unlock.done")),
    notice("ok", tn("unlock.done.count", r.files)),
    warningsList(r.warnings),
    status,
    h("div", { class: "actions" }, finish, saveButton),
  );
  void save();
}

function showListing(root: HTMLElement, _ctx: Ctx, entries: ListEntry[]): void {
  openSubview(() => rerender?.());
  const files = entries.filter((e) => !e.isDir);
  const total = files.reduce((s, e) => s + e.size, 0);
  root.replaceChildren(
    h("h1", {}, t("unlock.inside")),
    notice("ok", t("unlock.intact", { files: formatFiles(files.length), size: formatBytes(total) })),
    h(
      "ul",
      { class: "listing" },
      ...entries.map((e) => h("li", {}, h("span", { "aria-hidden": "true" }, e.isDir ? "📁" : "📄"), h("span", { class: "grow" }, e.path), e.isDir ? "" : h("span", { class: "muted" }, formatBytes(e.size)))),
    ),
    h("div", { class: "actions" }, h("button", { type: "button", class: "primary", onclick: closeSubview }, t("common.back"))),
  );
}

function warningsList(warnings: UnlockWarning[]): HTMLElement {
  return warnings.length
    ? h(
        "details",
        { class: "warnings" },
        h("summary", {}, tn("unlock.attention", warnings.length)),
        h("ul", {}, ...warnings.map((w) => h("li", {}, describeWarning(w)))),
      )
    : h("span", {});
}

/** An unlock warning in the UI language. */
export function describeWarning(w: UnlockWarning): string {
  return t(`warning.${w.kind}`, { path: w.path, to: w.to ?? "" });
}
