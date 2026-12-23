import { invoke } from "@tauri-apps/api/core";
import { listen, type UnlistenFn } from "@tauri-apps/api/event";

/**
 * Typed IPC boundary to the Rust core (PRD 10.4).
 * Types mirror the Serde structs in src-tauri. The Rust side is the
 * source of truth; keep these in sync manually until type generation
 * is adopted (decision D-13).
 */
export interface TabInfo {
  id: string;
  url: string;
  title: string;
  status: string; // creating | active | suspended | crashed
  active: boolean;
  pinned: boolean;
  private: boolean;
  groupId: string | null;
  canGoBack: boolean;
  canGoForward: boolean;
}

export interface Bookmark {
  id: number;
  url: string;
  title: string;
  folder: string;
  created_at: number;
}

export interface HistoryEntry {
  id: number;
  url: string;
  title: string;
  visited_at: number;
}

export interface DownloadRecord {
  id: string;
  url: string;
  filename: string;
  path: string;
  status: string; // active | completed | failed | cancelled
  risk: string; // safe | warning | dangerous
  reason: string | null;
  created_at: number;
  updated_at: number;
}

export interface PermissionGrant {
  origin: string;
  kind: string;
  allowed: boolean;
  updated_at: number;
}

export interface PrivacyStats {
  total_blocked: number;
  https_upgrades: number;
  blocked_per_site: Record<string, number>;
  site_policies: [string, string][];
  filter_domains: number;
}

export interface PermissionRequested {
  origin: string;
  kind: string;
  tab_id: string;
}

export interface AppInfo {
  name: string;
  version: string;
  profile_dir: string;
  downloads_dir: string;
  tabs: number;
  uptime_secs: number;
}

export const ipc = {
  tabOpen: (url: string, priv: boolean) =>
    invoke<TabInfo>("tab_open", { args: { url, private: priv } }),
  tabClose: (tabId: string) => invoke<void>("tab_close", { args: { tabId } }),
  tabActivate: (tabId: string) => invoke<void>("tab_activate", { args: { tabId } }),
  tabList: () => invoke<TabInfo[]>("tab_list"),
  tabLayout: (x: number, y: number, width: number, height: number) =>
    invoke<void>("tab_layout", { args: { x, y, width, height } }),
  tabPin: (tabId: string, pinned: boolean) =>
    invoke<void>("tab_pin", { args: { tabId }, pinned }),
  navGo: (tabId: string | null, input: string) =>
    invoke<void>("nav_go", { args: { tabId, input } }),
  navBack: (tabId: string) => invoke<void>("nav_back", { args: { tabId } }),
  navForward: (tabId: string) => invoke<void>("nav_forward", { args: { tabId } }),
  navReload: (tabId: string) => invoke<void>("nav_reload", { args: { tabId } }),
  navStop: (tabId: string) => invoke<void>("nav_stop", { args: { tabId } }),
  bookmarkAdd: (url: string, title: string) =>
    invoke<number>("bookmark_add", { args: { url, title } }),
  bookmarkList: () => invoke<Bookmark[]>("bookmark_list"),
  bookmarkDelete: (id: number) => invoke<boolean>("bookmark_delete", { args: { id } }),
  historyList: (limit: number, query: string | null) =>
    invoke<HistoryEntry[]>("history_list", { args: { limit, query } }),
  historyClear: (beforeUnix: number | null) =>
    invoke<number>("history_clear", { args: { beforeUnix } }),
  downloadsList: () => invoke<DownloadRecord[]>("downloads_list"),
  downloadPause: () => invoke<void>("download_pause"),
  settingsGet: () => invoke<[string, string][]>("settings_get"),
  settingsSet: (key: string, value: string) =>
    invoke<void>("settings_set", { args: { key, value } }),
  privacyStats: () => invoke<PrivacyStats>("privacy_stats"),
  privacySitePolicySet: (origin: string, level: string) =>
    invoke<void>("privacy_site_policy_set", { args: { origin, level } }),
  permissionList: () => invoke<PermissionGrant[]>("permission_list"),
  permissionRespond: (origin: string, kind: string, allow: boolean, remember: boolean) =>
    invoke<void>("permission_respond", { args: { origin, kind, allow, remember } }),
  permissionRevoke: (origin: string, kind: string) =>
    invoke<boolean>("permission_revoke", { args: { origin, kind } }),
  devtoolsOpen: (tabId: string) => invoke<void>("devtools_open", { args: { tabId } }),
  devDnsLookup: (host: string, recordType: string) =>
    invoke<string[]>("dev_dns_lookup", { args: { host, recordType } }),
  devJsonPretty: (body: string) =>
    invoke<string>("dev_json_pretty", { args: { body } }),
  appInfo: () => invoke<AppInfo>("app_info"),
};

export const onTabs = (fn: (tabs: TabInfo[]) => void): Promise<UnlistenFn> =>
  listen<TabInfo[]>("magnoa://tabs", (e) => fn(e.payload));

export const onDownloads = (fn: (items: DownloadRecord[]) => void): Promise<UnlistenFn> =>
  listen<DownloadRecord[]>("magnoa://downloads", (e) => fn(e.payload));

export const onPermissionRequested = (
  fn: (req: PermissionRequested) => void,
): Promise<UnlistenFn> =>
  listen<PermissionRequested>("magnoa://permission-requested", (e) => fn(e.payload));

export function errorMessage(err: unknown): string {
  if (typeof err === "string") return err;
  if (err instanceof Error) return err.message;
  return String(err);
}
