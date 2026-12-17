import { h } from "../dom.ts";
import type { Ctx } from "./context.ts";

export function renderHome(root: HTMLElement, ctx: Ctx): void {
  const firstRun = !ctx.info.hasKey
    ? h(
        "div",
        { class: "notice info", role: "status" },
        h("p", {}, "Welcome! Before locking files for yourself, create your key."),
        h("button", { type: "button", class: "primary", onclick: () => ctx.go("keys") }, "Create my key"),
      )
    : null;
  root.append(h("h1", { class: "sr-only" }, "Lockbox"));
  if (firstRun) root.append(firstRun);
  root.append(
    h(
      "div",
      { class: "big-actions" },
      h(
        "button",
        { type: "button", class: "big", onclick: () => ctx.go("lock") },
        h("span", { class: "big-icon", "aria-hidden": "true" }, "🔒"),
        h("span", { class: "big-title" }, "Lock files"),
        h("span", { class: "big-hint" }, "Put files and folders into one locked file"),
      ),
      h(
        "button",
        { type: "button", class: "big", onclick: () => ctx.go("unlock") },
        h("span", { class: "big-icon", "aria-hidden": "true" }, "🔓"),
        h("span", { class: "big-title" }, "Unlock a file"),
        h("span", { class: "big-hint" }, "Get your files back from a locked file"),
      ),
    ),
    h("p", { class: "drop-hint" }, "…or drop files, folders or a locked file anywhere on this window."),
  );
}
