// Builds the UI into dist/: compiles TypeScript with tsc (no bundler), copies static files and
// converts docs/manual.md into dist/manual.html for the in-app Help screen (D-011).
import { cpSync, mkdirSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { spawnSync } from "node:child_process";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";
import { marked } from "marked";

const app = join(dirname(fileURLToPath(import.meta.url)), "..");
const dist = join(app, "dist");

rmSync(dist, { recursive: true, force: true });
mkdirSync(dist, { recursive: true });

const tsc = spawnSync(join(app, "node_modules", ".bin", "tsc"), ["-p", app], { stdio: "inherit", shell: process.platform === "win32" });
if (tsc.status !== 0) process.exit(tsc.status ?? 1);

cpSync(join(app, "static"), dist, { recursive: true });
cpSync(join(app, "..", "assets", "icons", "lockbox-128.png"), join(dist, "icon.png"));

// GitHub-style heading ids, so the manual's own "#section" links work.
export function slug(text) {
  return text.toLowerCase().trim().replace(/<[^>]*>/g, "").replace(/[^\p{L}\p{N}\s-]/gu, "").replace(/\s+/g, "-");
}
marked.use({
  renderer: {
    heading({ tokens, depth }) {
      const text = this.parser.parseInline(tokens);
      return `<h${depth} id="${slug(text)}">${text}</h${depth}>\n`;
    },
  },
});
const manual = readFileSync(join(app, "..", "docs", "manual.md"), "utf8");
writeFileSync(join(dist, "manual.html"), marked.parse(manual, { async: false, gfm: true }));

console.log("built", dist);
