// Settings page (D-021): one control per preference declared in preferences.ts.

import { errorNotice, h, notice } from "../dom.ts";
import { LANGUAGES, resolveLanguage, t } from "../i18n/index.ts";
import type { MessageKey } from "../i18n/index.ts";
import { getPreference, PREFERENCES, setPreference } from "../preferences.ts";
import type { Preference } from "../preferences.ts";
import type { Ctx } from "./context.ts";

export function renderSettings(root: HTMLElement, ctx: Ctx): void {
  const out = h("div", { class: "messages", "aria-live": "polite" });

  const systemLanguage = LANGUAGES.find((l) => l.code === resolveLanguage("system", navigator.languages))!;
  const language = select(PREFERENCES.language, "settings-language", out, (v) =>
    v === "system" ? t("settings.language.system", { name: systemLanguage.nativeName }) : LANGUAGES.find((l) => l.code === v)!.nativeName,
  );
  const theme = select(PREFERENCES.theme, "settings-theme", out, (v) => t(`settings.theme.${v}`));
  const nav = select(PREFERENCES.navPosition, "settings-nav", out, (v) => t(`settings.nav.${v}`));
  const compression = select(PREFERENCES.compression, "settings-compression", out, (v) => t(`compression.${v}` as MessageKey));
  const compressionHint = h("p", { class: "muted", id: "settings-compression-hint" }, t("settings.compression.hint"));
  compression.setAttribute("aria-describedby", compressionHint.id);

  root.append(
    h("h1", {}, t("settings.title")),
    h(
      "section",
      { class: "card" },
      h("h2", {}, t("settings.appearance")),
      field("settings-language", t("settings.language"), language),
      field("settings-theme", t("settings.theme"), theme),
      ctx.info.platform === "android" ? field("settings-nav", t("settings.nav"), nav) : null,
    ),
    h(
      "section",
      { class: "card" },
      h("h2", {}, t("settings.locking")),
      field("settings-compression", t("settings.compression"), compression),
      compressionHint,
    ),
    out,
    h(
      "section",
      { class: "card" },
      h("h2", {}, t("settings.about")),
      h("p", {}, `Lockbox · ${t("settings.version", { version: ctx.info.version })}`),
      h("p", { class: "muted" }, t("settings.configDir"), h("br", {}), h("code", {}, ctx.info.configDir)),
    ),
  );
}

function field(id: string, label: string, control: HTMLElement): HTMLElement {
  return h("div", { class: "field" }, h("label", { for: id }, label), control);
}

/** A drop-down that saves the preference as soon as it changes. */
function select<T extends string>(p: Preference<T>, id: string, out: HTMLElement, label: (v: T) => string): HTMLSelectElement {
  const current = getPreference(p);
  const el = h("select", { id });
  for (const v of p.values) el.append(h("option", { value: v, selected: v === current }, label(v)));
  el.addEventListener("change", async () => {
    out.replaceChildren();
    try {
      await setPreference(p, el.value as T);
    } catch (e) {
      out.append(errorNotice(e));
      return;
    }
    // A new language redraws the page: report on the new page and keep focus on this control.
    const messages = out.isConnected ? out : document.querySelector<HTMLElement>("#app .messages");
    messages?.append(notice("ok", t("settings.saved")));
    if (!el.isConnected) document.getElementById(id)?.focus();
  });
  return el;
}
