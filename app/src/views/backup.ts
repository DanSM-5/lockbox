import { h } from "../dom.ts";
import type { Ctx } from "./context.ts";

let sheet = "";

/** Sets the backup text shown by the next render (it contains the secret key). */
export function setBackupSheet(text: string): void {
  sheet = text;
}

export function renderBackup(root: HTMLElement, ctx: Ctx): void {
  if (!sheet) {
    ctx.go("keys");
    return;
  }
  const done = (): void => {
    sheet = ""; // don't keep the secret in memory longer than needed
    ctx.go("keys");
  };
  root.append(
    h("h1", {}, "Your key backup"),
    h(
      "p",
      { class: "no-print" },
      "Print this page and keep it somewhere safe, like with your important papers. ",
      h("strong", {}, "Anyone who has it can open your locked files."),
      " With it, your files can be recovered even without this app.",
    ),
    h("pre", { class: "backup-sheet" }, sheet),
    h(
      "div",
      { class: "actions no-print" },
      h("button", { type: "button", onclick: done }, "Done"),
      h("button", { type: "button", class: "primary", onclick: () => window.print() }, "Print"),
    ),
  );
}
