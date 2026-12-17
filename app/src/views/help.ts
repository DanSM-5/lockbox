import { api } from "../api.ts";
import { h, notice } from "../dom.ts";
import { FALLBACK, language, t } from "../i18n/index.ts";

/**
 * The user manual, converted to HTML at build time (D-011): `manual.<language>.html`, or the
 * English one for languages without a translation.
 */
export async function renderHelp(root: HTMLElement): Promise<void> {
  const article = h("article", { class: "manual" }, h("p", { class: "muted" }, t("help.loading")));
  root.append(article);
  // Links inside the manual: "#section" scrolls (the app's router owns the URL hash), and web
  // links open in the system browser instead of inside the app.
  article.addEventListener("click", (e) => {
    const link = (e.target as Element).closest("a");
    const href = link?.getAttribute("href");
    if (!href) return;
    e.preventDefault();
    // Accented headings ("#compresión") arrive percent-encoded from marked.
    if (href.startsWith("#")) document.getElementById(decodeURIComponent(href.slice(1)))?.scrollIntoView({ behavior: "smooth" });
    else if (/^https?:\/\//.test(href)) void api.openPath(href);
  });
  const html = (await fetchManual(language())) ?? (await fetchManual(FALLBACK));
  if (html === null) {
    article.replaceChildren(notice("error", t("help.missing")));
    return;
  }
  // Trusted content: generated from our own docs/manual*.md during the build.
  article.innerHTML = html;
}

async function fetchManual(lang: string): Promise<string | null> {
  try {
    const res = await fetch(`manual.${lang}.html`);
    return res.ok ? await res.text() : null;
  } catch {
    return null;
  }
}
