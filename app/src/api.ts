// One typed function per backend command (app/src-tauri/src/lib.rs).

import type { Compression } from "./compression.ts";
import type { Item } from "./selection.ts";
import { tauri } from "./tauri.ts";

export interface Contact {
  label: string;
  key: string;
  always: boolean;
  kind: "post-quantum" | "classic" | "ssh" | "invalid";
  fingerprint: string;
}

/** What a scanned QR code holds (D-034). */
export type ScanView =
  | { kind: "publicKey"; recipient: string; keyKind: string; own: boolean }
  | { kind: "transfer" }
  | { kind: "secretKey" }
  | { kind: "unknown" };

/** A QR code: `width` × `width` modules, row by row, "1" for dark (D-034). */
export interface QrView {
  width: number;
  modules: string;
}

export interface AppInfo {
  version: string;
  /** Android gets its own file flow (D-025) and layout (D-028). */
  platform: "android" | "desktop";
  configDir: string;
  hasKey: boolean;
  myPublicKey: string | null;
  contacts: Contact[];
  /** Stored preferences; read them through preferences.ts. */
  preferences: Record<string, unknown>;
}

export interface ProgressMsg {
  done: number;
  total: number;
  current: string;
}

export interface LockRequest {
  inputs: string[];
  output: string;
  compression: Compression;
  recipients: string[];
  passphrase: string | null;
}

export interface LockResult {
  output: string;
  files: number;
  bytesIn: number;
  bytesOut: number;
}

export interface FileInfo {
  name: string;
  dir: string;
  needs: "key" | "passphrase";
  size: number;
}

export interface OpenRequest {
  path: string;
  passphrase: string | null;
  keyPassphrase: string | null;
}

export type WarningKind = "unsafePath" | "renamed" | "linkOutside" | "linkUnsupported" | "unsupported";

/** Something in the archive that was skipped or renamed while unlocking. */
export interface UnlockWarning {
  kind: WarningKind;
  path: string;
  /** The new name, for "renamed". */
  to: string | null;
}

export interface UnlockResult {
  output: string;
  files: number;
  warnings: UnlockWarning[];
}

export interface ListEntry {
  path: string;
  isDir: boolean;
  size: number;
}

function call<T>(command: string, args?: Record<string, unknown>): Promise<T> {
  return tauri().core.invoke<T>(command, args);
}

function withProgress<T>(command: string, args: Record<string, unknown>, onProgress: (p: ProgressMsg) => void): Promise<T> {
  const channel = new (tauri().core.Channel)<ProgressMsg>();
  channel.onmessage = onProgress;
  return call<T>(command, { ...args, onProgress: channel });
}

export const api = {
  appInfo: () => call<AppInfo>("app_info"),
  createKey: (passphrase: string) => call<string>("create_key", { passphrase }),
  importKey: (text: string, currentPassphrase: string | null, newPassphrase: string, replace: boolean) =>
    call<string>("import_key", { text, currentPassphrase, newPassphrase, replace }),
  /** The text of a key file the person picks, or null if they closed the picker. */
  recipientQr: (recipient: string) => call<QrView>("recipient_qr", { recipient }),
  secretQr: (text: string) => call<QrView>("secret_qr", { text }),
  /** Asks the OS to confirm it's the device's owner (D-038). */
  confirmOwner: (title: string, reason: string) =>
    call<"confirmed" | "notSetUp" | "cancelled">("confirm_owner", { title, reason }),
  /** A one-time key transfer (D-035): the code to show and the QR code. */
  startTransfer: (passphrase: string) => call<{ code: string; qr: QrView }>("start_transfer", { passphrase }),
  classifyScan: (text: string) => call<ScanView>("classify_scan", { text }),
  /** Desktop: the bytes of a picture the person picks (empty if they closed the picker). */
  pickPicture: (title: string, pictures: string) => call<ArrayBuffer>("pick_picture", { title, pictures }),
  /** Desktop: the text of a QR code in grayscale pixels, or null. */
  decodeQr: (width: number, height: number, pixels: Uint8Array) =>
    tauri().core.invoke<string | null>("decode_qr", pixels, { headers: { "x-width": String(width), "x-height": String(height) } }),
  /** Android: scans a QR code with the camera. */
  scanCamera: (hint: string, cancel: string) =>
    call<{ text: string | null; cancelled: boolean; denied: boolean; noCamera: boolean }>("scan_camera", { hint, cancel }),
  /** Android: picks a picture and reads a QR code in it (text null if there's none). */
  scanPicture: () => call<{ cancelled: boolean; text: string | null }>("scan_picture"),
  readKeyFile: (title: string) => call<string | null>("read_key_file", { title }),
  changePassphrase: (old: string, newPassphrase: string) => call<void>("change_passphrase", { old, new: newPassphrase }),
  revealSecretKey: (passphrase: string) => call<string>("reveal_secret_key", { passphrase }),
  exportProtectedKey: (title: string) => call<string | null>("export_protected_key", { title }),
  addContact: (label: string, key: string, always: boolean) => call<Contact[]>("add_contact", { label, key, always }),
  removeContact: (key: string) => call<Contact[]>("remove_contact", { key }),
  setContactAlways: (key: string, always: boolean) => call<Contact[]>("set_contact_always", { key, always }),
  setPreference: (key: string, value: unknown) => call<void>("set_preference", { key, value }),

  // Dialog titles and filter names are passed in, already translated.
  pickFiles: (title: string) => call<string[]>("pick_files", { title }),
  pickFolders: (title: string) => call<string[]>("pick_folders", { title }),
  pickLockedFile: (title: string, lockedFiles: string, allFiles: string) =>
    call<string | null>("pick_locked_file", { title, lockedFiles, allFiles }),
  pickFolder: (title: string, start: string | null) => call<string | null>("pick_folder", { title, start }),
  pickSaveFile: (title: string, dir: string, name: string) => call<string | null>("pick_save_file", { title, dir, name }),

  // Android only (D-025): results are made in app storage, then saved where the person chooses.
  /** Returns the name it was saved as, or null if the picker was closed. */
  saveFile: (path: string) => call<string | null>("save_file", { path }),
  /** Returns where the folder was saved, or null if the picker was closed. */
  exportFolder: (path: string) => call<string | null>("export_folder", { path }),
  discardTemp: (paths: string[]) => call<void>("discard_temp", { paths }),
  setSystemBars: (dark: boolean) => call<void>("set_system_bars", { dark }),
  printPage: (title: string) => call<void>("print_page", { title }),
  shareText: (text: string, title: string) => call<void>("share_text", { text, title }),
  /** Screen on at full brightness while a QR code shows; `secure` blocks screenshots. */
  qrScreen: (on: boolean, secure: boolean) => call<void>("qr_screen", { on, secure }),

  describe: (paths: string[]) => call<Item[]>("describe", { paths }),
  suggestOutput: (inputs: string[], compression: Compression) =>
    call<{ dir: string; name: string }>("suggest_output", { inputs, compression }),
  lock: (req: LockRequest, onProgress: (p: ProgressMsg) => void) => withProgress<LockResult>("lock", { req }, onProgress),

  inspectFile: (path: string) => call<FileInfo>("inspect_file", { path }),
  unlock: (req: OpenRequest, dest: string, onProgress: (p: ProgressMsg) => void) =>
    withProgress<UnlockResult>("unlock", { req, dest }, onProgress),
  listContents: (req: OpenRequest, onProgress: (p: ProgressMsg) => void) =>
    withProgress<ListEntry[]>("list_contents", { req }, onProgress),
  cancelJob: () => call<void>("cancel_job"),

  openPath: (path: string) => call<void>("open_path", { path }),
  startupFiles: () => call<string[]>("startup_files"),
};
