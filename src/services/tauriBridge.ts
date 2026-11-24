import { invoke } from "@tauri-apps/api/core";
import { listen, type UnlistenFn } from "@tauri-apps/api/event";
import { getCurrentWebviewWindow } from "@tauri-apps/api/webviewWindow";

export interface AppStatus {
  app_name: string;
  version: string;
  sqlite_schema_version: string;
  open_windows: string[];
}

export interface WindowOpenResult {
  label: string;
  created: boolean;
}

export function getWindowParam(search: string): string | null {
  const params = new URLSearchParams(search);
  return params.get("window");
}

export async function fetchAppStatus(): Promise<AppStatus> {
  return invoke<AppStatus>("get_app_status");
}

export async function openSecondaryWindow(
  windowId: string,
  title: string
): Promise<WindowOpenResult> {
  return invoke<WindowOpenResult>("open_secondary_window", { windowId, title });
}

export async function fetchOpenWindows(): Promise<string[]> {
  return invoke<string[]>("get_open_windows");
}

export async function closeCurrentWindow(): Promise<void> {
  const win = getCurrentWebviewWindow();
  await win.close();
}

export async function subscribeWindowRegistry(
  callback: (windows: string[]) => void
): Promise<UnlistenFn> {
  return listen<string[]>("window-registry-changed", (event) => {
    callback(event.payload);
  });
}
