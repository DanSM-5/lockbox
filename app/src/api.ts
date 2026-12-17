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

export interface AppInfo {
  version: string;
  configDir: string;
  hasKey: boolean;
  myPublicKey: string | null;
  contacts: Contact[];
  compression: Compression;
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

export interface UnlockResult {
  output: string;
  files: number;
  warnings: string[];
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
  changePassphrase: (old: string, newPassphrase: string) => call<void>("change_passphrase", { old, new: newPassphrase }),
  backupSheet: (passphrase: string) => call<string>("backup_sheet", { passphrase }),
  exportProtectedKey: () => call<string | null>("export_protected_key"),
  addContact: (label: string, key: string, always: boolean) => call<Contact[]>("add_contact", { label, key, always }),
  removeContact: (key: string) => call<Contact[]>("remove_contact", { key }),
  setContactAlways: (key: string, always: boolean) => call<Contact[]>("set_contact_always", { key, always }),
  setCompression: (compression: Compression) => call<void>("set_compression", { compression }),

  pickFiles: () => call<string[]>("pick_files"),
  pickFolders: () => call<string[]>("pick_folders"),
  pickLockedFile: () => call<string | null>("pick_locked_file"),
  pickFolder: (title: string, start: string | null) => call<string | null>("pick_folder", { title, start }),
  pickSaveFile: (title: string, dir: string, name: string) => call<string | null>("pick_save_file", { title, dir, name }),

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
