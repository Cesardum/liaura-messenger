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

export interface LocalNodeInfo {
  peer_id: string;
  short_peer_id: string;
  listening_addresses: string[];
  listening_port: number | null;
  status: string;
}

export interface DiscoveredPeer {
  peer_id: string;
  short_peer_id: string;
  addresses: string[];
  source: string;
  last_seen_epoch: number;
}

export function getWindowParam(search: string): string | null {
  const params = new URLSearchParams(search);
  return params.get("window");
}

export async function fetchAppStatus(): Promise<AppStatus> {
  return invoke<AppStatus>("get_app_status");
}

export async function fetchLocalNodeInfo(): Promise<LocalNodeInfo> {
  return invoke<LocalNodeInfo>("get_local_node_info");
}

export async function fetchDiscoveredPeers(): Promise<DiscoveredPeer[]> {
  return invoke<DiscoveredPeer[]>("get_discovered_peers");
}

export async function addManualPeer(address: string): Promise<string> {
  return invoke<string>("add_manual_peer", { address });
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

export async function subscribePeerDiscovered(
  callback: (peer: DiscoveredPeer) => void
): Promise<UnlistenFn> {
  return listen<DiscoveredPeer>("lan://peer-discovered", (event) => {
    callback(event.payload);
  });
}

export async function subscribePeerExpired(
  callback: (peerId: string) => void
): Promise<UnlistenFn> {
  return listen<string>("lan://peer-expired", (event) => {
    callback(event.payload);
  });
}
