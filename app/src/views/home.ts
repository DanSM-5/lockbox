import { h } from "../dom.ts";
import { t } from "../i18n/index.ts";
import type { Ctx } from "./context.ts";

export function renderHome(root: HTMLElement, ctx: Ctx): void {
  const firstRun = !ctx.info.hasKey
    ? h(
        "div",
        { class: "notice info", role: "status" },
        h("p", {}, t("home.welcome")),
        h("button", { type: "button", class: "primary", onclick: () => ctx.go("keys") }, t("home.createKey")),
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
        h("span", { class: "big-title" }, t("home.lock")),
        h("span", { class: "big-hint" }, t("home.lock.hint")),
      ),
      h(
        "button",
        { type: "button", class: "big", onclick: () => ctx.go("unlock") },
        h("span", { class: "big-icon", "aria-hidden": "true" }, "🔓"),
        h("span", { class: "big-title" }, t("home.unlock")),
        h("span", { class: "big-hint" }, t("home.unlock.hint")),
      ),
    ),
    // Android has the Share menu instead of drag and drop.
    h("p", { class: "drop-hint" }, t(ctx.info.platform === "android" ? "home.share" : "home.drop")),
  );
}
