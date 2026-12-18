// Turns backend errors into plain sentences in the UI language. The backend sends
// { code, message } (UiError); `message` is technical English, shown only as a detail.

import { t } from "./i18n/index.ts";
import type { MessageKey } from "./i18n/index.ts";
import { NotInApp } from "./tauri.ts";

export interface UiError {
  code: string;
  message: string;
}

export interface Friendly {
  title: string;
  /** Technical details, shown smaller. */
  detail?: string;
}

/** Codes with their own sentence. Those in WITH_DETAIL also show the technical message. */
const KNOWN = new Set([
  "wrongPassphrase",
  "wrongKey",
  "notEncrypted",
  "corrupt",
  "outputExists",
  "cancelled",
  "noKey",
  "noQr",
  "busy",
  "invalidKey",
  "sshOwnKey",
  "mixedKeyKinds",
  "duplicate",
  "missingLabel",
  "io",
  "noSpace",
]);
const WITH_DETAIL = new Set(["io", "invalidKey"]);

export function isUiError(e: unknown): e is UiError {
  return typeof e === "object" && e !== null && typeof (e as UiError).code === "string";
}

export function friendlyError(e: unknown): Friendly {
  if (e instanceof NotInApp) return { title: t("error.notInApp") };
  if (isUiError(e)) {
    if (KNOWN.has(e.code)) {
      const title = t(`error.${e.code}` as MessageKey);
      return WITH_DETAIL.has(e.code) ? { title, detail: e.message } : { title };
    }
    return { title: t("error.generic"), detail: e.message };
  }
  if (e instanceof Error) return { title: t("error.generic"), detail: e.message };
  return { title: t("error.generic"), detail: String(e) };
}
