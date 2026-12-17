// Small DOM helpers: element creation, a progress panel, passphrase prompts and notices.

import { friendlyError } from "./errors.ts";
import { formatBytes, percent } from "./format.ts";
import { t } from "./i18n/index.ts";
import type { ProgressMsg } from "./api.ts";

type Child = Node | string | null | undefined | false;
type Attrs = Record<string, string | boolean | ((e: Event) => void) | undefined>;

/** h("button", { class: "primary", onclick: fn }, "Lock") */
export function h<K extends keyof HTMLElementTagNameMap>(tag: K, attrs: Attrs = {}, ...children: Child[]): HTMLElementTagNameMap[K] {
  const el = document.createElement(tag);
  for (const [name, value] of Object.entries(attrs)) {
    if (value === undefined || value === false) continue;
    if (typeof value === "function") el.addEventListener(name.replace(/^on/, ""), value);
    else if (value === true) el.setAttribute(name, "");
    else el.setAttribute(name, value);
  }
  for (const c of children) {
    if (c !== null && c !== undefined && c !== false) el.append(c);
  }
  return el;
}

export function clear(el: HTMLElement): void {
  el.replaceChildren();
}

/** A notice block for errors or success, announced to screen readers. */
export function notice(kind: "error" | "ok" | "info", title: string, detail?: string): HTMLElement {
  return h(
    "div",
    { class: `notice ${kind}`, role: kind === "error" ? "alert" : "status" },
    h("p", {}, title),
    detail ? h("p", { class: "detail" }, detail) : null,
  );
}

export function errorNotice(e: unknown): HTMLElement {
  const f = friendlyError(e);
  return notice("error", f.title, f.detail);
}

/** A labelled password field. */
export function passwordField(label: string, id: string, autocomplete = "current-password"): { field: HTMLElement; input: HTMLInputElement } {
  const input = h("input", { type: "password", id, autocomplete, spellcheck: "false" });
  const show = h("button", { type: "button", class: "link", "aria-controls": id }, t("common.show"));
  show.addEventListener("click", () => {
    const hidden = input.type === "password";
    input.type = hidden ? "text" : "password";
    show.textContent = hidden ? t("common.hide") : t("common.show");
  });
  return { field: h("div", { class: "field" }, h("label", { for: id }, label), h("div", { class: "row" }, input, show)), input };
}

/** A progress bar with a Cancel button. */
export function progressPanel(title: string, onCancel: () => void): { el: HTMLElement; update: (p: ProgressMsg) => void } {
  const bar = h("progress", { max: "100", value: "0" });
  const status = h("p", { class: "muted", "aria-live": "polite" }, t("progress.starting"));
  const cancel = h("button", { type: "button" }, t("common.cancel"));
  cancel.addEventListener("click", () => {
    cancel.disabled = true;
    cancel.textContent = t("progress.stopping");
    onCancel();
  });
  const el = h("section", { class: "card progress" }, h("h2", {}, title), bar, status, cancel);
  return {
    el,
    update(p) {
      const pct = percent(p.done, p.total);
      bar.value = pct;
      const text = t("progress.status", { percent: pct, done: formatBytes(p.done), total: formatBytes(p.total) });
      status.textContent = p.current ? `${text} · ${p.current}` : text;
    },
  };
}

/** Asks for a passphrase in a modal dialog. Resolves to null if cancelled. */
export function askPassphrase(title: string, message: string, label = t("common.passphrase")): Promise<string | null> {
  return new Promise((resolve) => {
    const { field, input } = passwordField(label, "ask-passphrase");
    const ok = h("button", { type: "submit", class: "primary" }, t("common.ok"));
    const cancel = h("button", { type: "button" }, t("common.cancel"));
    const form = h("form", { method: "dialog" }, h("h2", {}, title), h("p", {}, message), field, h("div", { class: "actions" }, cancel, ok));
    const dialog = h("dialog", { class: "modal" }, form);
    let result: string | null = null;
    form.addEventListener("submit", () => {
      result = input.value;
    });
    cancel.addEventListener("click", () => dialog.close());
    dialog.addEventListener("close", () => {
      dialog.remove();
      resolve(result && result.length > 0 ? result : null);
    });
    document.body.append(dialog);
    dialog.showModal();
    input.focus();
  });
}

/** Runs an async action with the button disabled, showing errors in `out`. */
export async function busy(button: HTMLButtonElement, out: HTMLElement, action: () => Promise<void>): Promise<void> {
  button.disabled = true;
  clear(out);
  try {
    await action();
  } catch (e) {
    out.append(errorNotice(e));
  } finally {
    button.disabled = false;
  }
}

/** Asks a yes/no question in a modal dialog (window.confirm is unreliable in webviews). */
export function confirmDialog(title: string, message: string, okLabel: string): Promise<boolean> {
  return new Promise((resolve) => {
    const ok = h("button", { type: "submit", class: "danger" }, okLabel);
    const cancel = h("button", { type: "button" }, t("common.cancel"));
    const form = h("form", { method: "dialog" }, h("h2", {}, title), h("p", {}, message), h("div", { class: "actions" }, cancel, ok));
    const dialog = h("dialog", { class: "modal" }, form);
    let result = false;
    form.addEventListener("submit", () => {
      result = true;
    });
    cancel.addEventListener("click", () => dialog.close());
    dialog.addEventListener("close", () => {
      dialog.remove();
      resolve(result);
    });
    document.body.append(dialog);
    dialog.showModal();
    cancel.focus();
  });
}
