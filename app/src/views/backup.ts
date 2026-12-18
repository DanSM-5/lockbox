import { api } from "../api.ts";
import { busy, errorNotice, h } from "../dom.ts";
import { t } from "../i18n/index.ts";
import { qrSvg } from "../qr.ts";
import type { Ctx } from "./context.ts";

let secretKey = "";

/** Sets the secret key shown by the next render of the backup page. */
export function setBackupKey(key: string): void {
  secretKey = key;
}

// Commands are the same in every language.
const UNLOCK_COMMAND = "age -d -i key.txt NAME.tar.gz.age | tar -xzf -";
const OTHER_TYPES = [
  ".tar.xz.age   tar -xJf -",
  ".tar.zst.age  tar --zstd -xf -",
  ".tar.bz2.age  tar -xjf -",
  ".tar.age      tar -xf -",
];
const PUBLIC_KEY_COMMAND = "age-keygen -y key.txt";

/** The text of the printed backup, in the UI language. */
export function backupSheet(key: string): string {
  const steps = t("backup.sheet.newComputerSteps", { keys: t("nav.keys"), import: t("keys.import.title") });
  return [
    t("backup.sheet.heading"),
    t("backup.sheet.keepSafe"),
    "",
    t("backup.sheet.secret"),
    key,
    "",
    t("backup.sheet.newComputer"),
    `  ${steps}`,
    "",
    t("backup.sheet.withoutApp"),
    `  ${t("backup.sheet.step1", { file: "key.txt" })}`,
    `  ${t("backup.sheet.step2")}`,
    `     ${UNLOCK_COMMAND}`,
    `     ${t("backup.sheet.otherTypes")}`,
    ...OTHER_TYPES.map((line) => `       ${line}`),
    `  ${t("backup.sheet.publicKey")} ${PUBLIC_KEY_COMMAND}`,
    "",
  ].join("\n");
}

export function renderBackup(root: HTMLElement, ctx: Ctx): void {
  if (!secretKey) {
    ctx.go("keys");
    return;
  }
  const done = (): void => {
    secretKey = ""; // don't keep the secret in memory longer than needed
    ctx.go("keys");
  };
  // Android's WebView can't window.print(); the system print service does it (and offers "Save as PDF").
  const out = h("div", { class: "messages no-print" });
  const printButton = h("button", { type: "button", class: "primary" }, t("backup.print"));
  printButton.addEventListener("click", () => {
    if (ctx.info.platform === "android") void busy(printButton, out, () => api.printPage(t("backup.title")));
    else window.print();
  });
  // The secret key as a QR code too (D-034): a phone restores it by scanning the paper.
  const qrFigure = h("figure", { class: "backup-qr" });
  api.secretQr(secretKey).then(
    (qr) => qrFigure.append(qrSvg(qr, t("backup.qr.label")), h("figcaption", {}, t("backup.qr"))),
    (e) => out.append(errorNotice(e)),
  );
  root.append(
    h("h1", {}, t("backup.title")),
    h("p", { class: "no-print" }, `${t("backup.intro")} `, h("strong", {}, t("backup.warning")), ` ${t("backup.recover")}`),
    h("pre", { class: "backup-sheet" }, backupSheet(secretKey)),
    qrFigure,
    h(
      "div",
      { class: "actions no-print" },
      h("button", { type: "button", onclick: done }, t("common.done")),
      printButton,
    ),
    out,
  );
}
