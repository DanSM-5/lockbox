import { api } from "../api.ts";
import type { Contact } from "../api.ts";
import { askPassphrase, busy, clear, confirmDialog, errorNotice, h, notice, passwordField } from "../dom.ts";
import { checkNewPassphrase } from "../passphrase.ts";
import { setBackupSheet } from "./backup.ts";
import type { Ctx } from "./context.ts";

export function renderKeys(root: HTMLElement, ctx: Ctx): void {
  root.append(h("h1", {}, "Keys"));
  root.append(ctx.info.hasKey ? myKeyCard(ctx) : createKeyCard(ctx));
  root.append(contactsCard(ctx));
  if (!ctx.info.hasKey) root.append(importCard(ctx, false));
}

/** First run: create a key protected by a passphrase, then go straight to the backup sheet. */
function createKeyCard(ctx: Ctx): HTMLElement {
  const out = h("div", { class: "messages" });
  const p1 = passwordField("Choose a passphrase", "new-pass", "new-password");
  const p2 = passwordField("Type it again", "new-pass2", "new-password");
  const create = h("button", { type: "button", class: "primary" }, "Create my key");
  create.addEventListener("click", () =>
    busy(create, out, async () => {
      const problem = checkNewPassphrase(p1.input.value, p2.input.value);
      if (problem) {
        out.append(notice("error", problem));
        return;
      }
      await api.createKey(p1.input.value);
      setBackupSheet(await api.backupSheet(p1.input.value));
      await ctx.refresh();
      ctx.go("backup");
    }),
  );
  return h(
    "section",
    { class: "card" },
    h("h2", {}, "Create your key"),
    h(
      "p",
      {},
      "Your key lets you open files locked for you. It stays on this computer, protected by a passphrase only you know. ",
      "Next you'll get a backup page to print.",
    ),
    p1.field,
    p2.field,
    out,
    h("div", { class: "actions" }, create),
  );
}

function myKeyCard(ctx: Ctx): HTMLElement {
  const out = h("div", { class: "messages" });
  const key = ctx.info.myPublicKey ?? "";
  const keyBox = h("textarea", { readonly: true, rows: "3", class: "key", "aria-label": "Your public key" });
  keyBox.value = key;

  const copy = h("button", { type: "button" }, "Copy");
  copy.addEventListener("click", () =>
    busy(copy, out, async () => {
      try {
        await navigator.clipboard.writeText(key);
      } catch {
        keyBox.select();
        document.execCommand("copy");
      }
      out.append(notice("ok", "Copied. Send it to anyone who should be able to lock files for you."));
    }),
  );

  const backup = h("button", { type: "button" }, "Make a backup…");
  backup.addEventListener("click", () =>
    busy(backup, out, async () => {
      const p = await askPassphrase("Make a backup", "Type your passphrase to show your key backup.");
      if (!p) return;
      setBackupSheet(await api.backupSheet(p));
      ctx.go("backup");
    }),
  );

  const exportBtn = h("button", { type: "button" }, "Save protected copy…");
  exportBtn.addEventListener("click", () =>
    busy(exportBtn, out, async () => {
      const where = await api.exportProtectedKey();
      if (where) out.append(notice("ok", "Saved a copy of your protected key.", `${where} — it still needs your passphrase to be used.`));
    }),
  );

  const change = h("button", { type: "button" }, "Change passphrase…");
  change.addEventListener("click", () =>
    busy(change, out, async () => {
      const old = await askPassphrase("Change passphrase", "Type your current passphrase.", "Current passphrase");
      if (!old) return;
      const next = await askPassphrase("Change passphrase", "Type the new passphrase.", "New passphrase");
      if (!next) return;
      const again = await askPassphrase("Change passphrase", "Type the new passphrase again.", "New passphrase");
      const problem = checkNewPassphrase(next, again ?? "");
      if (problem) {
        out.append(notice("error", problem));
        return;
      }
      await api.changePassphrase(old, next);
      out.append(notice("ok", "Passphrase changed."));
    }),
  );

  return h(
    "section",
    { class: "card" },
    h("h2", {}, "Your key"),
    h("p", { class: "muted" }, "This is your public key. It's safe to share: it lets others lock files that only you can open."),
    keyBox,
    h("div", { class: "row" }, copy, backup, exportBtn, change),
    out,
    h("details", {}, h("summary", {}, "Replace my key"), importCard(ctx, true)),
  );
}

/** Imports a key from a backup (plain key text, or a protected key file's contents). */
function importCard(ctx: Ctx, replace: boolean): HTMLElement {
  const out = h("div", { class: "messages" });
  const text = h("textarea", { rows: "4", id: "import-text", class: "key", spellcheck: "false", placeholder: "AGE-SECRET-KEY-PQ-1…" });
  const p1 = passwordField("New passphrase for this computer", `imp-pass-${replace}`, "new-password");
  const p2 = passwordField("Type it again", `imp-pass2-${replace}`, "new-password");
  const go = h("button", { type: "button", class: replace ? "danger" : "" }, replace ? "Replace my key" : "Import key");
  go.addEventListener("click", () =>
    busy(go, out, async () => {
      const problem = checkNewPassphrase(p1.input.value, p2.input.value);
      if (problem) {
        out.append(notice("error", problem));
        return;
      }
      let current: string | null = null;
      if (text.value.includes("BEGIN AGE ENCRYPTED FILE")) {
        current = await askPassphrase("Protected key", "This key is protected. Type the passphrase it was saved with.");
        if (!current) return;
      }
      if (
        replace &&
        !(await confirmDialog(
          "Replace your key?",
          "Files locked only for your current key can't be opened without it. Make a backup first.",
          "Replace",
        ))
      ) {
        return;
      }
      await api.importKey(text.value, current, p1.input.value, replace);
      await ctx.refresh();
      ctx.go("keys");
    }),
  );
  return h(
    replace ? "div" : "section",
    { class: replace ? "" : "card" },
    replace ? null : h("h2", {}, "I already have a key"),
    h("p", { class: "muted" }, "Paste the secret key from your backup page, or the contents of a protected key file."),
    h("label", { for: "import-text" }, "Secret key"),
    text,
    p1.field,
    p2.field,
    out,
    h("div", { class: "actions" }, go),
  );
}

function contactsCard(ctx: Ctx): HTMLElement {
  const out = h("div", { class: "messages" });
  const list = h("ul", { class: "contacts" });
  const fill = (contacts: Contact[]) => {
    clear(list);
    if (contacts.length === 0) list.append(h("li", { class: "empty" }, "No saved keys yet."));
    for (const c of contacts) {
      const id = `always-${c.fingerprint}`;
      const always = h("input", { type: "checkbox", id, checked: c.always });
      always.addEventListener("change", () =>
        void api.setContactAlways(c.key, always.checked).then(async (cs) => {
          fill(cs);
          await ctx.refresh();
        }, (e) => out.replaceChildren(errorNotice(e))),
      );
      const remove = h("button", { type: "button", class: "icon", "aria-label": `Remove ${c.label}` }, "✕");
      remove.addEventListener("click", async () => {
        if (!(await confirmDialog("Remove key?", `Remove the key "${c.label}"? Files already locked are not affected.`, "Remove"))) return;
        try {
          fill(await api.removeContact(c.key));
          await ctx.refresh();
        } catch (e) {
          out.replaceChildren(errorNotice(e));
        }
      });
      list.append(
        h(
          "li",
          {},
          h("div", { class: "grow" }, h("strong", {}, c.label), " ", h("span", { class: "badge" }, c.kind), h("br", {}), h("code", { class: "muted" }, c.fingerprint)),
          h("div", { class: "choice" }, always, h("label", { for: id }, "Use for every new file")),
          remove,
        ),
      );
    }
  };
  fill(ctx.info.contacts);

  const label = h("input", { type: "text", id: "contact-label", placeholder: "Family recovery" });
  const key = h("textarea", { rows: "3", id: "contact-key", class: "key", spellcheck: "false", placeholder: "age1pq1…" });
  const always = h("input", { type: "checkbox", id: "contact-always", checked: true });
  const add = h("button", { type: "button" }, "Save key");
  add.addEventListener("click", () =>
    busy(add, out, async () => {
      fill(await api.addContact(label.value, key.value, always.checked));
      label.value = "";
      key.value = "";
      await ctx.refresh();
    }),
  );

  return h(
    "section",
    { class: "card" },
    h("h2", {}, "Saved keys"),
    h(
      "p",
      { class: "muted" },
      "Public keys of other people who can open files you lock. Add the family recovery key here and keep ",
      h("em", {}, "Use for every new file"),
      " ticked, so a lost key never means lost files.",
    ),
    list,
    h(
      "details",
      { open: ctx.info.contacts.length === 0 },
      h("summary", {}, "Add a key"),
      h("div", { class: "field" }, h("label", { for: "contact-label" }, "Name"), label),
      h("div", { class: "field" }, h("label", { for: "contact-key" }, "Public key"), key),
      h("div", { class: "choice" }, always, h("label", { for: "contact-always" }, "Use for every new file")),
      h("div", { class: "actions" }, add),
    ),
    out,
  );
}
