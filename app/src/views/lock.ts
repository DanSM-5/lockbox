import { api } from "../api.ts";
import type { LockResult } from "../api.ts";
import { COMPRESSIONS, withCompression } from "../compression.ts";
import type { Compression } from "../compression.ts";
import { busy, clear, errorNotice, h, notice, passwordField, progressPanel } from "../dom.ts";
import { baseName, formatBytes, formatFiles, joinPath } from "../format.ts";
import { t } from "../i18n/index.ts";
import type { MessageKey } from "../i18n/index.ts";
import { checkNewPassphrase } from "../passphrase.ts";
import { getPreference, PREFERENCES } from "../preferences.ts";
import { mergeItems, removeItem, totals } from "../selection.ts";
import type { Item } from "../selection.ts";
import type { Ctx } from "./context.ts";

/** The screen's state survives navigation, so a half-made selection isn't lost. */
const state = {
  items: [] as Item[],
  compression: null as Compression | null,
  usePassphrase: false,
  /** Selected public keys. `null` until the user changes a box: follow the defaults until then. */
  recipients: null as Set<string> | null,
  outDir: "",
  outName: "",
  /** True once the user picked a name/folder themselves; stop suggesting then. */
  outChosen: false,
  skipped: [] as string[],
};

let rerender: (() => void) | null = null;

/** Adds paths (from pickers or drag and drop) to the selection. */
export async function addToLock(paths: string[]): Promise<void> {
  if (paths.length === 0) return;
  const added = await api.describe(paths);
  const merged = mergeItems(state.items, added);
  state.items = merged.items;
  state.skipped = merged.skipped;
  rerender?.();
}

function defaultRecipients(ctx: Ctx): Set<string> {
  const keys = new Set<string>();
  if (ctx.info.myPublicKey) keys.add(ctx.info.myPublicKey);
  for (const c of ctx.info.contacts) if (c.always) keys.add(c.key);
  return keys;
}

async function suggest(compression: Compression): Promise<void> {
  if (state.items.length === 0) {
    state.outDir = "";
    state.outName = "";
    return;
  }
  if (state.outChosen) {
    state.outName = withCompression(state.outName, compression);
    return;
  }
  const s = await api.suggestOutput(state.items.map((i) => i.path), compression);
  state.outDir = s.dir;
  state.outName = s.name;
}

export function renderLock(root: HTMLElement, ctx: Ctx): void {
  rerender = () => {
    if (root.isConnected) {
      clear(root);
      renderLock(root, ctx);
    }
  };
  const compression = state.compression ?? getPreference(PREFERENCES.compression);
  // On Android files are added with pickers only, and the locked file is saved afterwards (D-025).
  const android = ctx.info.platform === "android";
  const out = h("div", { class: "messages" });

  // --- What to lock
  const list = h("ul", { class: "items", "aria-label": t("lock.selection") });
  for (const item of state.items) {
    list.append(
      h(
        "li",
        {},
        h("span", { class: "item-icon", "aria-hidden": "true" }, item.isDir ? "📁" : "📄"),
        h("span", { class: "item-name", title: item.path }, item.name),
        h("span", { class: "muted" }, item.isDir ? t("lock.folderSize", { files: formatFiles(item.files), size: formatBytes(item.size) }) : formatBytes(item.size)),
        h(
          "button",
          {
            type: "button",
            class: "icon",
            "aria-label": t("common.removeNamed", { name: item.name }),
            onclick: () => {
              state.items = removeItem(state.items, item.path);
              rerender?.();
            },
          },
          "✕",
        ),
      ),
    );
  }
  const sum = totals(state.items);
  const pick = (picker: () => Promise<string[]>) => async (e: Event) => {
    const b = e.currentTarget as HTMLButtonElement;
    await busy(b, out, async () => addToLock(await picker()));
  };
  const what = h(
    "section",
    { class: "card" },
    h("h2", {}, t("lock.what")),
    state.items.length ? list : h("p", { class: "empty" }, t(android ? "lock.empty.android" : "lock.empty")),
    state.skipped.length ? notice("info", t("lock.alreadyIncluded", { names: state.skipped.join(", ") })) : null,
    h(
      "div",
      { class: "row" },
      h("button", { type: "button", onclick: pick(() => api.pickFiles(t("dialog.pickFiles"))) }, t("lock.addFiles")),
      h("button", { type: "button", onclick: pick(() => api.pickFolders(t("dialog.pickFolders"))) }, t("lock.addFolders")),
      state.items.length
        ? h("span", { class: "muted push" }, t("lock.total", { files: formatFiles(sum.files), size: formatBytes(sum.size) }))
        : null,
    ),
  );
  state.skipped = [];

  // --- Who can open it
  const people = h("div", { class: "choices" });
  const selected = state.recipients ?? defaultRecipients(ctx);
  const addKeyChoice = (key: string, label: string, hint: string) => {
    const id = `r-${people.childElementCount}`;
    const box = h("input", { type: "checkbox", id, checked: selected.has(key) });
    box.addEventListener("change", () => {
      if (box.checked) selected.add(key);
      else selected.delete(key);
      state.recipients = selected;
    });
    people.append(h("div", { class: "choice" }, box, h("label", { for: id }, label, hint ? h("span", { class: "muted" }, ` ${hint}`) : null)));
  };
  if (ctx.info.myPublicKey) addKeyChoice(ctx.info.myPublicKey, t("lock.me"), t("lock.myKey"));
  for (const c of ctx.info.contacts) addKeyChoice(c.key, c.label, c.always ? t("lock.alwaysIncluded") : "");
  if (!ctx.info.myPublicKey && ctx.info.contacts.length === 0) {
    people.append(
      h("p", { class: "muted" }, `${t("lock.noKeys")} `, h("a", { href: "#keys" }, t("lock.noKeys.create")), ` ${t("lock.noKeys.or")}`),
    );
  }
  const pass1 = passwordField(t("common.passphrase"), "lock-pass", "new-password");
  const pass2 = passwordField(t("common.typeAgain"), "lock-pass2", "new-password");
  const passBox = h(
    "div",
    { class: "passphrase-box" },
    h("p", { class: "muted" }, t("lock.passphraseWarning")),
    pass1.field,
    pass2.field,
  );
  const modeKeys = h("input", { type: "radio", name: "mode", id: "mode-keys", checked: !state.usePassphrase });
  const modePass = h("input", { type: "radio", name: "mode", id: "mode-pass", checked: state.usePassphrase });
  const syncMode = () => {
    state.usePassphrase = modePass.checked;
    people.hidden = state.usePassphrase;
    passBox.hidden = !state.usePassphrase;
  };
  modeKeys.addEventListener("change", syncMode);
  modePass.addEventListener("change", syncMode);
  const who = h(
    "section",
    { class: "card" },
    h("h2", {}, t("lock.who")),
    h("div", { class: "choice" }, modeKeys, h("label", { for: "mode-keys" }, t("lock.withKeys"))),
    people,
    h("div", { class: "choice" }, modePass, h("label", { for: "mode-pass" }, t("lock.withPassphrase"))),
    passBox,
  );
  syncMode();

  // --- Compression
  const comp = h("fieldset", { class: "choices compression" }, h("legend", {}, t("lock.compression")));
  const advanced = h("details", {}, h("summary", {}, t("lock.more")));
  for (const c of COMPRESSIONS) {
    const id = `c-${c.value}`;
    const radio = h("input", { type: "radio", name: "compression", id, value: c.value, checked: c.value === compression });
    radio.addEventListener("change", async () => {
      state.compression = c.value;
      await suggest(c.value).catch(() => undefined);
      rerender?.();
    });
    const row = h("div", { class: "choice" }, radio, h("label", { for: id }, t(`compression.${c.value}` as MessageKey), h("span", { class: "muted" }, ` ${t(`compression.${c.value}.hint` as MessageKey)}`)));
    (c.advanced ? advanced : comp).append(row);
  }
  if (compression === "bzip2") advanced.open = true;
  comp.append(advanced);
  const compCard = h("section", { class: "card" }, comp);

  // --- Save as
  const where = h(
    "section",
    { class: "card" },
    h("h2", {}, t("lock.saveAs")),
    state.outName
      ? h("p", { class: "path" }, h("strong", {}, state.outName), h("br", {}), h("span", { class: "muted" }, t("lock.in", { dir: state.outDir })))
      : h("p", { class: "muted" }, t("lock.addFirst")),
    h(
      "button",
      {
        type: "button",
        disabled: !state.outName,
        onclick: async (e: Event) => {
          await busy(e.currentTarget as HTMLButtonElement, out, async () => {
            const p = await api.pickSaveFile(t("dialog.saveAs"), state.outDir, state.outName);
            if (!p) return;
            state.outDir = p.slice(0, p.length - baseName(p).length).replace(/[\\/]$/, "");
            state.outName = withCompression(baseName(p), compression);
            state.outChosen = true;
            rerender?.();
          });
        },
      },
      t("common.change"),
    ),
  );

  // --- Go
  const lockButton = h("button", { type: "button", class: "primary big-button", disabled: state.items.length === 0 }, t("lock.go"));
  lockButton.addEventListener("click", () => void start());

  async function start(): Promise<void> {
    clear(out);
    let passphrase: string | null = null;
    if (state.usePassphrase) {
      const problem = checkNewPassphrase(pass1.input.value, pass2.input.value);
      if (problem) {
        out.append(notice("error", problem));
        return;
      }
      passphrase = pass1.input.value;
    } else if (selected.size === 0) {
      out.append(notice("error", t("lock.chooseSomeone")));
      return;
    }
    const panel = progressPanel(t("lock.progress"), () => void api.cancelJob());
    root.replaceChildren(panel.el);
    try {
      const result = await api.lock(
        {
          inputs: state.items.map((i) => i.path),
          output: joinPath(state.outDir, state.outName),
          compression,
          recipients: [...selected],
          passphrase,
        },
        panel.update,
      );
      showDone(root, ctx, result);
    } catch (e) {
      rerender?.();
      root.prepend(errorNotice(e));
    }
  }

  root.append(h("h1", {}, t("lock.title")), what, who, compCard, ...(android ? [] : [where]), out, h("div", { class: "actions" }, lockButton));
  if (state.items.length && !state.outName) {
    void suggest(compression).then(() => rerender?.(), (e) => out.append(errorNotice(e)));
  }
}

function showDone(root: HTMLElement, ctx: Ctx, r: LockResult): void {
  const inputs = state.items.map((i) => i.path);
  state.items = [];
  state.outName = "";
  state.outChosen = false;
  state.recipients = null;
  const summary = notice(
    "ok",
    t("lock.done.summary", { files: formatFiles(r.files), name: baseName(r.output) }),
    t("lock.done.detail", { before: formatBytes(r.bytesIn), after: formatBytes(r.bytesOut) }),
  );
  if (ctx.info.platform === "android") {
    showSaveLocked(root, ctx, r, summary, inputs);
    return;
  }
  root.replaceChildren(
    h("h1", {}, t("lock.done")),
    summary,
    h(
      "div",
      { class: "actions" },
      h("button", { type: "button", onclick: () => void api.openPath(r.output.slice(0, r.output.length - baseName(r.output).length)) }, t("lock.showInFolder")),
      h("button", { type: "button", class: "primary", onclick: () => ctx.go("home") }, t("common.finish")),
    ),
  );
}

/** Android: the copies of the inputs go, then the person chooses where the locked file is saved. */
function showSaveLocked(root: HTMLElement, ctx: Ctx, r: LockResult, summary: HTMLElement, inputs: string[]): void {
  void api.discardTemp(inputs);
  const status = h("div", { class: "messages" });
  const saveButton = h("button", { type: "button", class: "primary" }, t("lock.saveNow"));
  const finish = h("button", { type: "button" }, t("common.finish"));
  finish.addEventListener("click", () => {
    void api.discardTemp([r.output]);
    ctx.go("home");
  });
  const save = () =>
    busy(saveButton, status, async () => {
      const name = await api.saveFile(r.output);
      if (name) {
        status.append(notice("ok", t("lock.saved", { name })));
        saveButton.hidden = true;
        finish.classList.add("primary");
      } else {
        status.append(notice("info", t("lock.notSaved")));
      }
    });
  saveButton.addEventListener("click", () => void save());
  root.replaceChildren(h("h1", {}, t("lock.done")), summary, status, h("div", { class: "actions" }, finish, saveButton));
  void save();
}
