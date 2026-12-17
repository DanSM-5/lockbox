// Builds the UI into dist/: compiles TypeScript with tsc (no bundler), copies static files and
// converts the manuals for the in-app Help screen (D-011, D-020): docs/manual.md becomes
// dist/manual.en.html and docs/manual.<lang>.md becomes dist/manual.<lang>.html.
import { cpSync, mkdirSync, readdirSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { spawnSync } from "node:child_process";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";
import { marked } from "marked";
import { slug } from "./slug.mjs";

const app = join(dirname(fileURLToPath(import.meta.url)), "..");
const dist = join(app, "dist");

rmSync(dist, { recursive: true, force: true });
mkdirSync(dist, { recursive: true });

const tsc = spawnSync(join(app, "node_modules", ".bin", "tsc"), ["-p", app], { stdio: "inherit", shell: process.platform === "win32" });
if (tsc.status !== 0) process.exit(tsc.status ?? 1);

cpSync(join(app, "static"), dist, { recursive: true });
cpSync(join(app, "..", "assets", "icons", "lockbox-128.png"), join(dist, "icon.png"));

marked.use({
  renderer: {
    heading({ tokens, depth }) {
      const text = this.parser.parseInline(tokens);
      return `<h${depth} id="${slug(text)}">${text}</h${depth}>\n`;
    },
  },
});
const docs = join(app, "..", "docs");
for (const file of readdirSync(docs)) {
  const m = /^manual(?:\.([a-z]{2,3}))?\.md$/.exec(file);
  if (!m) continue;
  const lang = m[1] ?? "en";
  const html = marked.parse(readFileSync(join(docs, file), "utf8"), { async: false, gfm: true });
  writeFileSync(join(dist, `manual.${lang}.html`), html);
}

console.log("built", dist);
