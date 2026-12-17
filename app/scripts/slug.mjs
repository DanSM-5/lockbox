// GitHub-style heading ids, so a manual's own "#section" links work in the app as on GitHub.
// Shared by build.mjs and tests/manual.test.ts.
export function slug(text) {
  return text.toLowerCase().trim().replace(/<[^>]*>/g, "").replace(/[^\p{L}\p{N}\s-]/gu, "").replace(/\s+/g, "-");
}
