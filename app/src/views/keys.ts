import { api } from "../api.ts";
import type { Contact, QrView, ScanView } from "../api.ts";
import { askPassphrase, busy, clear, confirmDialog, errorNotice, h, notice, passwordField } from "../dom.ts";
import { t } from "../i18n/index.ts";
import { checkNewPassphrase } from "../passphrase.ts";
import { shareTextButton, showQr } from "../qr.ts";
import { readQrFromPicture } from "../scan.ts";
import { setBackupKey } from "./backup.ts";
import type { Ctx } from "./context.ts";

// Where a scanned key goes (D-034): the forms register themselves when they're drawn.
let fillContactForm: ((recipient: string) => void) | null = null;
let fillImportForm: ((text: string, transfer: boolean) => void) | null = null;

export function renderKeys(root: HTMLElement, ctx: Ctx): void {
  fillContactForm = null;
  fillImportForm = null;
  root.append(h("h1", {}, t("keys.title")));
  root.append(ctx.info.hasKey ? myKeyCard(ctx) : createKeyCard(ctx));
  root.append(contactsCard(ctx));
  if (!ctx.info.hasKey) root.append(importCard(ctx, false));
}

/** First run: create a key protected by a passphrase, then go straight to the backup sheet. */
function createKeyCard(ctx: Ctx): HTMLElement {
  const out = h("div", { class: "messages" });
  const p1 = passwordField(t("keys.create.passphrase"), "new-pass", "new-password");
  const p2 = passwordField(t("common.typeAgain"), "new-pass2", "new-password");
  const create = h("button", { type: "button", class: "primary" }, t("keys.create.go"));
  create.addEventListener("click", () =>
    busy(create, out, async () => {
      const problem = checkNewPassphrase(p1.input.value, p2.input.value);
      if (problem) {
        out.append(notice("error", problem));
        return;
      }
      await api.createKey(p1.input.value);
      setBackupKey(await api.revealSecretKey(p1.input.value));
      await ctx.refresh();
      ctx.go("backup");
    }),
  );
  return h(
    "section",
    { class: "card" },
    h("h2", {}, t("keys.create.title")),
    h("p", {}, t("keys.create.intro")),
    p1.field,
    p2.field,
    out,
    h("div", { class: "actions" }, create),
  );
}

function myKeyCard(ctx: Ctx): HTMLElement {
  const out = h("div", { class: "messages" });
  const key = ctx.info.myPublicKey ?? "";
  const keyBox = h("textarea", { readonly: true, rows: "3", class: "key", "aria-label": t("keys.mine.label") });
  keyBox.value = key;

  const copy = shareTextButton(key, (copied) => {
    if (copied) out.replaceChildren(notice("ok", t("keys.copied")));
  });

  const qr = h("button", { type: "button" }, t("keys.qr"));
  qr.addEventListener("click", () =>
    busy(qr, out, () => showKeyQr(t("keys.qr.mine.title"), t("keys.qr.mine.subtitle"), key)),
  );

  const transfer = h("button", { type: "button" }, t("keys.transfer"));
  transfer.addEventListener("click", () =>
    busy(transfer, out, async () => {
      if (!(await confirmOwner(t("owner.reason.transfer"), out))) return;
      const p = await askPassphrase(t("keys.transfer"), t("keys.transfer.prompt"));
      if (!p) return;
      showTransfer(await api.startTransfer(p));
    }),
  );

  const backup = h("button", { type: "button" }, t("keys.backup"));
  backup.addEventListener("click", () =>
    busy(backup, out, async () => {
      if (!(await confirmOwner(t("owner.reason.backup"), out))) return;
      const p = await askPassphrase(t("keys.backup.title"), t("keys.backup.prompt"));
      if (!p) return;
      setBackupKey(await api.revealSecretKey(p));
      ctx.go("backup");
    }),
  );

  const exportBtn = h("button", { type: "button" }, t("keys.export"));
  exportBtn.addEventListener("click", () =>
    busy(exportBtn, out, async () => {
      if (!(await confirmOwner(t("owner.reason.export"), out))) return;
      const where = await api.exportProtectedKey(t("dialog.exportKey"));
      if (where) out.append(notice("ok", t("keys.exported"), t("keys.exported.detail", { path: where })));
    }),
  );

  const change = h("button", { type: "button" }, t("keys.change"));
  change.addEventListener("click", () =>
    busy(change, out, async () => {
      if (!(await confirmOwner(t("owner.reason.change"), out))) return;
      const title = t("keys.change.title");
      const old = await askPassphrase(title, t("keys.change.current"), t("keys.change.currentLabel"));
      if (!old) return;
      const next = await askPassphrase(title, t("keys.change.new"), t("keys.change.newLabel"));
      if (!next) return;
      const again = await askPassphrase(title, t("keys.change.newAgain"), t("keys.change.newLabel"));
      const problem = checkNewPassphrase(next, again ?? "");
      if (problem) {
        out.append(notice("error", problem));
        return;
      }
      await api.changePassphrase(old, next);
      out.append(notice("ok", t("keys.changed")));
    }),
  );

  return h(
    "section",
    { class: "card" },
    h("h2", {}, t("keys.mine.title")),
    h("p", { class: "muted" }, t("keys.mine.intro")),
    keyBox,
    h("div", { class: "row" }, qr, copy, transfer, backup, exportBtn, change),
    out,
    h("details", {}, h("summary", {}, t("keys.replace")), importCard(ctx, true)),
  );
}

/** Shows a public key as a QR code, with the key as text and Share/Copy (D-034). */
async function showKeyQr(title: string, subtitle: string, key: string): Promise<void> {
  const view = await api.recipientQr(key);
  const note = h("div", { class: "messages" });
  const text = h("textarea", { readonly: true, rows: "3", class: "key", "aria-label": t("keys.qr.text") });
  text.value = key;
  showQr({
    title,
    subtitle,
    qr: view,
    body: [h("details", {}, h("summary", {}, t("keys.qr.text")), text), note],
    actions: [shareTextButton(key, (copied) => copied && note.replaceChildren(notice("ok", t("keys.copied.short"))))],
  });
}

let notedNoLock = false;

/**
 * Asks the OS to confirm it's the device's owner before the private key is revealed or changed
 * (D-038). False if the person cancelled. Without a screen lock it goes on, noting it once.
 */
async function confirmOwner(reason: string, out: HTMLElement): Promise<boolean> {
  const result = await api.confirmOwner(t("owner.title"), reason);
  if (result === "cancelled") return false;
  if (result === "notSetUp" && !notedNoLock) {
    notedNoLock = true;
    out.append(notice("info", t("owner.notSetUp")));
  }
  return true;
}

/** How long the private key QR code stays on screen (D-035). */
const TRANSFER_SECONDS = 120;

/** Shows the private key transfer: QR code, the one-time code, a countdown and a warning. */
function showTransfer(transfer: { code: string; qr: QrView }): void {
  let left = TRANSFER_SECONDS;
  const countdown = h("p", { class: "muted" }, t("keys.transfer.expires", { seconds: String(left) }));
  const timer = window.setInterval(() => {
    left -= 1;
    countdown.textContent = t("keys.transfer.expires", { seconds: String(left) });
    if (left <= 0) view.close();
  }, 1000);
  const view = showQr({
    title: t("keys.transfer"),
    subtitle: t("keys.transfer.subtitle", { keys: t("nav.keys"), import: t("keys.import.title") }),
    qr: transfer.qr,
    secure: true,
    body: [
      h("p", { class: "transfer-code-label" }, t("scan.code.title")),
      h("p", { class: "transfer-code" }, transfer.code),
      notice("error", t("keys.transfer.warning")),
      countdown,
    ],
    onClose: () => window.clearInterval(timer),
  });
}

/** Imports a key from a backup (plain key text, or a protected key file's contents). */
function importCard(ctx: Ctx, replace: boolean): HTMLElement {
  const out = h("div", { class: "messages" });
  const text = h("textarea", { rows: "4", id: `import-text-${replace}`, class: "key", spellcheck: "false", placeholder: "AGE-SECRET-KEY-PQ-1…" });
  const p1 = passwordField(t("keys.import.passphrase"), `imp-pass-${replace}`, "new-password");
  const p2 = passwordField(t("common.typeAgain"), `imp-pass2-${replace}`, "new-password");
  let scannedTransfer = false;
  text.addEventListener("input", () => {
    scannedTransfer = false;
  });
  fillImportForm = (scanned, transfer) => {
    text.value = scanned;
    scannedTransfer = transfer;
    text.closest("details")?.setAttribute("open", "");
    const go = replace ? t("keys.replace") : t("keys.import.go");
    out.replaceChildren(notice("ok", transfer ? t("scan.transfer", { go }) : t("scan.secret", { go })));
    p1.input.focus();
    p1.field.scrollIntoView({ block: "center" });
  };
  const fromFile = h("button", { type: "button" }, t("keys.import.file"));
  fromFile.addEventListener("click", () =>
    busy(fromFile, out, async () => {
      const picked = await api.readKeyFile(t("keys.import.fileTitle"));
      if (picked !== null) text.value = picked.trim();
    }),
  );
  const go = h("button", { type: "button", class: replace ? "danger" : "" }, replace ? t("keys.replace") : t("keys.import.go"));
  go.addEventListener("click", () =>
    busy(go, out, async () => {
      const problem = checkNewPassphrase(p1.input.value, p2.input.value);
      if (problem) {
        out.append(notice("error", problem));
        return;
      }
      let current: string | null = null;
      if (text.value.includes("BEGIN AGE ENCRYPTED FILE")) {
        current = scannedTransfer
          ? await askPassphrase(t("scan.code.title"), t("scan.code.prompt"), t("scan.code.title"))
          : await askPassphrase(t("keys.import.protected"), t("keys.import.protectedPrompt"));
        if (!current) return;
      }
      if (
        replace &&
        !(await confirmDialog(t("keys.replace.confirm"), t("keys.replace.warning"), t("keys.replace.go")))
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
    replace ? null : h("h2", {}, t("keys.import.title")),
    h("p", { class: "muted" }, t("keys.import.intro")),
    h("label", { for: `import-text-${replace}` }, t("keys.import.secret")),
    text,
    h("div", { class: "actions" }, fromFile, ...scanButtons(out)),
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
    if (contacts.length === 0) list.append(h("li", { class: "empty" }, t("keys.saved.empty")));
    for (const c of contacts) {
      const id = `always-${c.fingerprint}`;
      const always = h("input", { type: "checkbox", id, checked: c.always });
      always.addEventListener("change", () =>
        void api.setContactAlways(c.key, always.checked).then(async (cs) => {
          fill(cs);
          await ctx.refresh();
        }, (e) => out.replaceChildren(errorNotice(e))),
      );
      const qr = h("button", { type: "button", class: "icon", "aria-label": t("keys.saved.qr", { name: c.label }), title: t("keys.saved.qr", { name: c.label }) }, QR_ICON());
      qr.addEventListener("click", () =>
        showKeyQr(c.label, t("keys.qr.saved.subtitle"), c.key).catch((e) => out.replaceChildren(errorNotice(e))),
      );
      const remove = h("button", { type: "button", class: "icon", "aria-label": t("common.removeNamed", { name: c.label }) }, "✕");
      remove.addEventListener("click", async () => {
        if (!(await confirmDialog(t("keys.saved.removeTitle"), t("keys.saved.removeConfirm", { name: c.label }), t("common.remove")))) return;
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
          h("div", { class: "grow" }, h("strong", {}, c.label), " ", h("span", { class: "badge" }, t(`keys.kind.${c.kind}`)), h("br", {}), h("code", { class: "muted" }, c.fingerprint)),
          // One block, so on a narrow screen it moves under the name as a single row.
          h(
            "div",
            { class: "contact-actions" },
            h("div", { class: "choice" }, always, h("label", { for: id }, t("keys.saved.always"))),
            // QR and remove stay together if the row has to wrap.
            h("div", { class: "contact-buttons" }, ...(c.kind === "invalid" ? [] : [qr]), remove),
          ),
        ),
      );
    }
  };
  fill(ctx.info.contacts);

  const label = h("input", { type: "text", id: "contact-label", placeholder: t("keys.saved.namePlaceholder") });
  const key = h("textarea", { rows: "3", id: "contact-key", class: "key", spellcheck: "false", placeholder: "age1pq1…" });
  const always = h("input", { type: "checkbox", id: "contact-always", checked: true });
  const addForm = h("details", { open: ctx.info.contacts.length === 0 });
  fillContactForm = (recipient) => {
    key.value = recipient;
    addForm.open = true;
    out.replaceChildren(notice("ok", t("scan.publicKey", { save: t("keys.saved.save") })));
    label.focus();
    label.scrollIntoView({ block: "center" });
  };
  const add = h("button", { type: "button" }, t("keys.saved.save"));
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
    h("h2", {}, t("keys.saved.title")),
    h("p", { class: "muted" }, t("keys.saved.intro", { always: t("keys.saved.always") })),
    list,
    (addForm.append(
      h("summary", {}, t("keys.saved.add")),
      h("div", { class: "field" }, h("label", { for: "contact-label" }, t("keys.saved.name")), label),
      h("div", { class: "field" }, h("label", { for: "contact-key" }, t("keys.saved.publicKey")), key),
      h("div", { class: "actions" }, ...scanButtons(out)),
      h("div", { class: "choice" }, always, h("label", { for: "contact-always" }, t("keys.saved.always"))),
      h("div", { class: "actions" }, add),
    ),
    addForm),
    out,
  );
}

/** Scan with the camera (Android) and read from a picture; both send the key to the form that fits. */
function scanButtons(out: HTMLElement): HTMLButtonElement[] {
  return document.documentElement.dataset.platform === "android" ? [scanCameraButton(out), scanPictureButton(out)] : [scanPictureButton(out)];
}

function scanCameraButton(out: HTMLElement): HTMLButtonElement {
  const b = h("button", { type: "button" }, t("scan.camera"));
  b.addEventListener("click", () =>
    busy(b, out, async () => {
      const r = await api.scanCamera(t("scan.camera.hint"), t("common.cancel"));
      if (r.denied) out.append(notice("error", t("scan.camera.denied")));
      else if (r.noCamera) out.append(notice("error", t("scan.camera.none")));
      else if (r.text !== null) await useScanned(r.text, out);
    }),
  );
  return b;
}

/** Reads a QR code from a picture and sends it to the form that fits it. */
function scanPictureButton(out: HTMLElement): HTMLButtonElement {
  const b = h("button", { type: "button" }, t("scan.picture"));
  b.addEventListener("click", () =>
    busy(b, out, async () => {
      const r = await readQrFromPicture();
      if (r.kind === "cancelled") return;
      if (r.kind === "none") {
        out.append(notice("error", t("scan.none")));
        return;
      }
      await useScanned(r.text, out);
    }),
  );
  return b;
}

/** Offers the next step for a scanned QR code (also used by the camera scanner). */
export async function useScanned(text: string, out: HTMLElement): Promise<void> {
  const view = await api.classifyScan(text);
  const step = nextStep(view, { canImport: fillImportForm !== null, canSave: fillContactForm !== null });
  switch (step) {
    case "saveContact":
      if (view.kind === "publicKey") fillContactForm?.(view.recipient);
      return;
    case "importTransfer":
    case "importSecret":
      fillImportForm?.(text, step === "importTransfer");
      return;
    default:
      out.append(notice(step === "own" ? "info" : "error", t(`scan.${step}`)));
  }
}

export type ScanStep = "saveContact" | "importTransfer" | "importSecret" | "own" | "unknown";

/** What to do with a scanned QR code. */
export function nextStep(view: ScanView, forms: { canImport: boolean; canSave: boolean }): ScanStep {
  switch (view.kind) {
    case "publicKey":
      if (view.own) return "own";
      return forms.canSave ? "saveContact" : "unknown";
    case "transfer":
      return forms.canImport ? "importTransfer" : "unknown";
    case "secretKey":
      return forms.canImport ? "importSecret" : "unknown";
    default:
      return "unknown";
  }
}

/** A small QR-code icon for the saved-keys list. */
function QR_ICON(): SVGSVGElement {
  const svg = document.createElementNS("http://www.w3.org/2000/svg", "svg");
  svg.setAttribute("viewBox", "0 0 24 24");
  svg.setAttribute("class", "icon-svg");
  svg.setAttribute("aria-hidden", "true");
  const path = document.createElementNS("http://www.w3.org/2000/svg", "path");
  path.setAttribute("d", "M3 3h8v8H3zM5 5v4h4V5zM13 3h8v8h-8zm2 2v4h4V5zM3 13h8v8H3zm2 2v4h4v-4zM13 13h3v3h-3zM18 13h3v3h-3zM13 18h3v3h-3zM18 18h3v3h-3zM16 16h2v2h-2z");
  path.setAttribute("fill", "currentColor");
  path.setAttribute("fill-rule", "evenodd");
  svg.append(path);
  return svg;
}
