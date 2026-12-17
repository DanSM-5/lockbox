// Turns backend errors into plain sentences. The backend sends { code, message } (UiError).

export interface UiError {
  code: string;
  message: string;
}

export interface Friendly {
  title: string;
  /** Technical details, shown smaller. */
  detail?: string;
}

const MESSAGES: Record<string, string> = {
  wrongPassphrase: "That passphrase isn't right. Check that Caps Lock is off and try again.",
  wrongKey: "Your key can't open this file. It was locked for someone else.",
  notEncrypted: "This isn't a Lockbox file, so there is nothing to unlock.",
  corrupt: "This file is damaged or was changed after it was locked. Nothing was unlocked.",
  outputExists: "Something with that name is already there. Choose another name.",
  cancelled: "Stopped. Nothing was saved.",
  noKey: "You don't have a key yet. Create or import one on the Keys page first.",
  busy: "Lockbox is still busy with something else. Wait for it to finish.",
  invalidKey: "That key doesn't look right. Copy the whole key and try again.",
  duplicate: "This key is already saved.",
  io: "Lockbox couldn't read or write a file.",
};

export function isUiError(e: unknown): e is UiError {
  return typeof e === "object" && e !== null && typeof (e as UiError).code === "string";
}

export function friendlyError(e: unknown): Friendly {
  if (isUiError(e)) {
    const title = MESSAGES[e.code];
    if (title) return e.code === "io" || e.code === "invalidKey" ? { title, detail: e.message } : { title };
    return { title: capitalise(e.message) };
  }
  if (e instanceof Error) return { title: "Something went wrong.", detail: e.message };
  return { title: "Something went wrong.", detail: String(e) };
}

function capitalise(s: string): string {
  const t = s.trim();
  if (!t) return "Something went wrong.";
  const first = t.charAt(0).toUpperCase() + t.slice(1);
  return /[.!?]$/.test(first) ? first : `${first}.`;
}
