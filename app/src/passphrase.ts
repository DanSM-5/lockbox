// Rules for new passphrases. Unit-tested in tests/passphrase.test.ts.

import { t } from "./i18n/index.ts";

export const MIN_LENGTH = 10;

/** Returns what's wrong with a new passphrase and its confirmation, or null if it's fine. */
export function checkNewPassphrase(passphrase: string, confirmation: string): string | null {
  if (passphrase.trim().length === 0) return t("passphrase.empty");
  if ([...passphrase].length < MIN_LENGTH) return t("passphrase.tooShort", { min: MIN_LENGTH });
  if (passphrase !== confirmation) return t("passphrase.mismatch");
  return null;
}
