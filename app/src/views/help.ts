import { api } from "../api.ts";
import { errorNotice, h } from "../dom.ts";

/** The user manual (docs/manual.md), converted to HTML at build time (D-011). */
export async function renderHelp(root: HTMLElement): Promise<void> {
  const article = h("article", { class: "manual" }, h("p", { class: "muted" }, "Loading the manual…"));
  root.append(article);
  // Links inside the manual: "#section" scrolls (the app's router owns the URL hash), and web
  // links open in the system browser instead of inside the app.
  article.addEventListener("click", (e) => {
    const link = (e.target as Element).closest("a");
    const href = link?.getAttribute("href");
    if (!href) return;
    e.preventDefault();
    if (href.startsWith("#")) document.getElementById(href.slice(1))?.scrollIntoView({ behavior: "smooth" });
    else if (/^https?:\/\//.test(href)) void api.openPath(href);
  });
  try {
    const res = await fetch("manual.html");
    if (!res.ok) throw new Error(`manual not found (${res.status})`);
    // Trusted content: generated from our own docs/manual.md during the build.
    article.innerHTML = await res.text();
  } catch (e) {
    article.replaceChildren(errorNotice(e));
  }
}
