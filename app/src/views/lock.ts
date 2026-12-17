import { api } from "../api.ts";
import type { LockResult } from "../api.ts";
import { COMPRESSIONS, withCompression } from "../compression.ts";
import type { Compression } from "../compression.ts";
import { busy, clear, errorNotice, h, notice, passwordField, progressPanel } from "../dom.ts";
import { baseName, formatBytes, joinPath, plural } from "../format.ts";
import { checkNewPassphrase } from "../passphrase.ts";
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
  const compression = state.compression ?? ctx.info.compression;
  const out = h("div", { class: "messages" });

  // --- What to lock
  const list = h("ul", { class: "items", "aria-label": "Selected files and folders" });
  for (const item of state.items) {
    list.append(
      h(
        "li",
        {},
        h("span", { class: "item-icon", "aria-hidden": "true" }, item.isDir ? "📁" : "📄"),
        h("span", { class: "item-name", title: item.path }, item.name),
        h("span", { class: "muted" }, item.isDir ? `${plural(item.files, "file")}, ${formatBytes(item.size)}` : formatBytes(item.size)),
        h(
          "button",
          {
            type: "button",
            class: "icon",
            "aria-label": `Remove ${item.name}`,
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
  const t = totals(state.items);
  const pick = (picker: () => Promise<string[]>) => async (e: Event) => {
    const b = e.currentTarget as HTMLButtonElement;
    await busy(b, out, async () => addToLock(await picker()));
  };
  const what = h(
    "section",
    { class: "card" },
    h("h2", {}, "1. What to lock"),
    state.items.length ? list : h("p", { class: "empty" }, "Nothing yet. Add files or folders, or drop them on this window."),
    state.skipped.length ? notice("info", `Already included: ${state.skipped.join(", ")}`) : null,
    h(
      "div",
      { class: "row" },
      h("button", { type: "button", onclick: pick(api.pickFiles) }, "+ Add files"),
      h("button", { type: "button", onclick: pick(api.pickFolders) }, "+ Add folders"),
      state.items.length ? h("span", { class: "muted push" }, `Total: ${plural(t.files, "file")}, ${formatBytes(t.size)}`) : null,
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
    people.append(h("div", { class: "choice" }, box, h("label", { for: id }, label, h("span", { class: "muted" }, ` ${hint}`))));
  };
  if (ctx.info.myPublicKey) addKeyChoice(ctx.info.myPublicKey, "Me", "(my key)");
  for (const c of ctx.info.contacts) addKeyChoice(c.key, c.label, c.always ? "(always included)" : "");
  if (!ctx.info.myPublicKey && ctx.info.contacts.length === 0) {
    people.append(
      h("p", { class: "muted" }, "You have no keys yet. ", h("a", { href: "#keys" }, "Create your key"), " or use a passphrase."),
    );
  }
  const pass1 = passwordField("Passphrase", "lock-pass", "new-password");
  const pass2 = passwordField("Type it again", "lock-pass2", "new-password");
  const passBox = h(
    "div",
    { class: "passphrase-box" },
    h("p", { class: "muted" }, "Anyone who knows this passphrase can open the file. If it's forgotten, the files are lost."),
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
    h("h2", {}, "2. Who can open it"),
    h("div", { class: "choice" }, modeKeys, h("label", { for: "mode-keys" }, "People with these keys")),
    people,
    h("div", { class: "choice" }, modePass, h("label", { for: "mode-pass" }, "Anyone who knows a passphrase")),
    passBox,
  );
  syncMode();

  // --- Compression
  const comp = h("fieldset", { class: "choices compression" }, h("legend", {}, "3. Compression"));
  const advanced = h("details", {}, h("summary", {}, "More"));
  for (const c of COMPRESSIONS) {
    const id = `c-${c.value}`;
    const radio = h("input", { type: "radio", name: "compression", id, value: c.value, checked: c.value === compression });
    radio.addEventListener("change", async () => {
      state.compression = c.value;
      await suggest(c.value).catch(() => undefined);
      void api.setCompression(c.value).catch(() => undefined);
      rerender?.();
    });
    const row = h("div", { class: "choice" }, radio, h("label", { for: id }, c.label, h("span", { class: "muted" }, ` ${c.hint}`)));
    (c.advanced ? advanced : comp).append(row);
  }
  if (compression === "bzip2") advanced.open = true;
  comp.append(advanced);
  const compCard = h("section", { class: "card" }, comp);

  // --- Save as
  const where = h(
    "section",
    { class: "card" },
    h("h2", {}, "4. Save as"),
    state.outName
      ? h("p", { class: "path" }, h("strong", {}, state.outName), h("br", {}), h("span", { class: "muted" }, `in ${state.outDir}`))
      : h("p", { class: "muted" }, "Add something to lock first."),
    h(
      "button",
      {
        type: "button",
        disabled: !state.outName,
        onclick: async (e: Event) => {
          await busy(e.currentTarget as HTMLButtonElement, out, async () => {
            const p = await api.pickSaveFile("Save the locked file as", state.outDir, state.outName);
            if (!p) return;
            state.outDir = p.slice(0, p.length - baseName(p).length).replace(/[\\/]$/, "");
            state.outName = withCompression(baseName(p), compression);
            state.outChosen = true;
            rerender?.();
          });
        },
      },
      "Change…",
    ),
  );

  // --- Go
  const lockButton = h("button", { type: "button", class: "primary big-button", disabled: state.items.length === 0 }, "Lock");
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
      out.append(notice("error", "Choose at least one person who can open the file, or use a passphrase."));
      return;
    }
    const panel = progressPanel("Locking…", () => void api.cancelJob());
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

  root.append(h("h1", {}, "Lock files"), what, who, compCard, where, out, h("div", { class: "actions" }, lockButton));
  if (state.items.length && !state.outName) {
    void suggest(compression).then(() => rerender?.(), (e) => out.append(errorNotice(e)));
  }
}

function showDone(root: HTMLElement, ctx: Ctx, r: LockResult): void {
  state.items = [];
  state.outName = "";
  state.outChosen = false;
  state.recipients = null;
  root.replaceChildren(
    h("h1", {}, "Done"),
    notice(
      "ok",
      `Locked ${plural(r.files, "file")} into ${baseName(r.output)}.`,
      `${formatBytes(r.bytesIn)} → ${formatBytes(r.bytesOut)}. Your original files were not changed.`,
    ),
    h(
      "div",
      { class: "actions" },
      h("button", { type: "button", onclick: () => void api.openPath(r.output.slice(0, r.output.length - baseName(r.output).length)) }, "Show in folder"),
      h("button", { type: "button", class: "primary", onclick: () => ctx.go("home") }, "Finish"),
    ),
  );
}
