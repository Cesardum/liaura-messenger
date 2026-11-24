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
  display_name?: string | null;
  personal_message?: string | null;
  status?: string | null;
  avatar_data_url?: string | null;
  addresses: string[];
  source: string;
  last_seen_epoch: number;
}

export interface StoredMessage {
  message_id: string;
  peer_id: string;
  direction: "in" | "out";
  content: string;
  timestamp_ms: number;
  delivered: boolean;
  read_at_ms?: number | null;
}

export interface WireAck {
  message_id: string;
  accepted: boolean;
  received_at_ms: number;
  reason: string | null;
}

export interface LocalAccountSummary {
  account_id: string;
  username: string;
  display_name: string;
  avatar_data_url?: string | null;
  created_at_ms: number;
}

export interface ContactRecord {
  peer_id: string;
  display_name: string;
  personal_message: string;
  avatar_data_url?: string | null;
  group_name: string;
  relationship_status: string;
  fingerprint_verified: boolean;
  last_seen_ms: number;
}
export interface LocalProfile {
  display_name: string;
  personal_message: string;
  status: string;
  avatar_data_url?: string | null;
  email?: string | null;
  email_verified?: boolean;
  updated_at_ms: number;
}

export interface UiPreferences {
  theme_mode: "dark" | "light";
  accent_variant: "royal_purple" | "imperial_gold" | "obsidian_violet";
  glass_intensity: "subtle" | "medium" | "solid";
  compact_mode: boolean;
  animations_enabled: boolean;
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

export async function sendP2pMessage(
  targetPeerId: string,
  content: string
): Promise<WireAck> {
  return invoke<WireAck>("send_p2p_message", { targetPeerId, content });
}

export async function sendP2pNudge(targetPeerId: string): Promise<WireAck> {
  return invoke<WireAck>("send_p2p_nudge", { targetPeerId });
}

export async function subscribeNudgeReceived(
  callback: (peerId: string) => void
): Promise<UnlistenFn> {
  return listen<string>("p2p://nudge-received", (event) => {
    callback(event.payload);
  });
}

export async function fetchP2pMessages(peerId: string): Promise<StoredMessage[]> {
  return invoke<StoredMessage[]>("get_p2p_messages", { peerId });
}

export async function markMessagesRead(peerId: string): Promise<void> {
  return invoke<void>("mark_messages_read", { peerId });
}

export async function subscribeMessageReceived(
  callback: (msg: StoredMessage) => void
): Promise<UnlistenFn> {
  return listen<StoredMessage>("p2p://message-received", (event) => {
    callback(event.payload);
  });
}

export async function subscribeMessageDelivered(
  callback: (ack: WireAck) => void
): Promise<UnlistenFn> {
  return listen<WireAck>("p2p://message-delivered", (event) => {
    callback(event.payload);
  });
}

export async function fetchLocalProfile(): Promise<LocalProfile> {
  return invoke<LocalProfile>("get_local_profile");
}

export async function saveLocalProfile(
  displayName: string,
  personalMessage: string,
  status: string,
  avatarDataUrl: string | null = null,
  email: string | null = null
): Promise<LocalProfile> {
  return invoke<LocalProfile>("update_local_profile", {
    displayName,
    personalMessage,
    status,
    avatarDataUrl,
    email,
  });
}

export async function fetchInviteCode(): Promise<string> {
  return invoke<string>("get_invite_code");
}

export async function sendFriendRequest(
  peerId: string,
  displayName: string
): Promise<void> {
  return invoke<void>("send_friend_request", { peerId, displayName });
}

export async function listLocalAccounts(): Promise<LocalAccountSummary[]> {
  return invoke<LocalAccountSummary[]>("list_local_accounts");
}

export async function registerLocalAccount(
  username: string,
  displayName: string,
  password: string
): Promise<LocalAccountSummary> {
  return invoke<LocalAccountSummary>("register_local_account", {
    username,
    displayName,
    password,
  });
}

export async function loginLocalAccount(
  username: string,
  password: string
): Promise<LocalAccountSummary> {
  return invoke<LocalAccountSummary>("login_local_account", { username, password });
}

export async function logoutLocalAccount(): Promise<void> {
  return invoke<void>("logout_local_account");
}

export async function listContacts(): Promise<ContactRecord[]> {
  return invoke<ContactRecord[]>("list_contacts");
}

export async function respondFriendRequest(
  peerId: string,
  accept: boolean
): Promise<void> {
  return invoke<void>("respond_friend_request", { peerId, accept });
}

export async function subscribeContactsUpdated(
  callback: (peerId: string) => void
): Promise<UnlistenFn> {
  return listen<string>("contacts://updated", (event) => {
    callback(event.payload);
  });
}

export async function fetchUiPreferences(): Promise<UiPreferences> {
  return invoke<UiPreferences>("get_ui_preferences");
}

export async function saveUiPreferences(
  preferences: UiPreferences
): Promise<UiPreferences> {
  return invoke<UiPreferences>("update_ui_preferences", { preferences });
}

export async function subscribeUiPreferencesUpdated(
  callback: (prefs: UiPreferences) => void
): Promise<UnlistenFn> {
  return listen<UiPreferences>("ui://preferences-updated", (event) => {
    callback(event.payload);
  });
}

export interface FileTransferProgress {
  transfer_id: string;
  peer_id: string;
  file_name: string;
  file_size: number;
  progress_percent: number;
  status: "sending" | "receiving" | "completed" | "error";
  file_path?: string | null;
}

export async function clearConversationHistory(peerId: string): Promise<number> {
  return invoke<number>("clear_conversation_history", { peerId });
}

export async function clearAllHistory(): Promise<number> {
  return invoke<number>("clear_all_history");
}

export async function sendP2pFilePath(peerId: string, filePath: string): Promise<string> {
  return invoke<string>("send_p2p_file_path", { peerId, filePath });
}

export async function openDownloadedFile(filePath: string): Promise<void> {
  return invoke<void>("open_downloaded_file", { filePath });
}

export async function pickFileDialog(): Promise<string | null> {
  return invoke<string | null>("pick_file_dialog");
}

export async function subscribeFileTransferProgress(
  callback: (progress: FileTransferProgress) => void
): Promise<UnlistenFn> {
  return listen<FileTransferProgress>("file-transfer-progress", (event) => {
    callback(event.payload);
  });
}
