// Rules for new passphrases. Pure, unit-tested in tests/passphrase.test.ts.

export const MIN_LENGTH = 10;

/** Returns what's wrong with a new passphrase and its confirmation, or null if it's fine. */
export function checkNewPassphrase(passphrase: string, confirmation: string): string | null {
  if (passphrase.trim().length === 0) return "Type a passphrase.";
  if ([...passphrase].length < MIN_LENGTH) {
    return `Use at least ${MIN_LENGTH} characters. A short sentence you'll remember works well.`;
  }
  if (passphrase !== confirmation) return "The two passphrases don't match.";
  return null;
}
