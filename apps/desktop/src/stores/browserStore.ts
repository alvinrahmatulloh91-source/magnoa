import { create } from "zustand";
import {
  errorMessage,
  ipc,
  onDownloads,
  onPermissionRequested,
  onTabs,
  type Bookmark,
  type DownloadRecord,
  type PermissionRequested,
  type TabInfo,
} from "../lib/ipc";

export type PanelId =
  | "none"
  | "privacy"
  | "history"
  | "bookmarks"
  | "downloads"
  | "settings"
  | "developer";

interface BrowserState {
  tabs: TabInfo[];
  downloads: DownloadRecord[];
  bookmarks: Bookmark[];
  panel: PanelId;
  theme: "dark" | "light";
  error: string | null;
  permissionPrompt: PermissionRequested | null;
  ready: boolean;

  activeTab: () => TabInfo | null;
  init: () => Promise<void>;
  setPanel: (panel: PanelId) => void;
  togglePanel: (panel: PanelId) => void;
  setError: (error: string | null) => void;
  setPermissionPrompt: (req: PermissionRequested | null) => void;
  refreshBookmarks: () => Promise<void>;
  refreshDownloads: () => Promise<void>;
  run: <T>(action: () => Promise<T>) => Promise<T | null>;
}

export const useBrowserStore = create<BrowserState>((set, get) => ({
  tabs: [],
  downloads: [],
  bookmarks: [],
  panel: "none",
  theme: "dark",
  error: null,
  permissionPrompt: null,
  ready: false,

  activeTab: () => get().tabs.find((t) => t.active) ?? get().tabs[0] ?? null,

  init: async () => {
    await onTabs((tabs) => set({ tabs, ready: true }));
    await onDownloads((downloads) => set({ downloads }));
    await onPermissionRequested((req) => set({ permissionPrompt: req }));
    try {
      const [tabs, downloads, bookmarks, settings] = await Promise.all([
        ipc.tabList(),
        ipc.downloadsList(),
        ipc.bookmarkList(),
        ipc.settingsGet(),
      ]);
      const themeEntry = settings.find(([k]) => k === "theme");
      set({
        tabs,
        downloads,
        bookmarks,
        ready: true,
        theme: themeEntry?.[1] === "light" ? "light" : "dark",
      });
    } catch (err) {
      set({ error: errorMessage(err), ready: true });
    }
  },

  setPanel: (panel) => set({ panel }),
  togglePanel: (panel) =>
    set((s) => ({ panel: s.panel === panel ? "none" : panel })),
  setError: (error) => set({ error }),
  setPermissionPrompt: (req) => set({ permissionPrompt: req }),

  refreshBookmarks: async () => {
    try {
      set({ bookmarks: await ipc.bookmarkList() });
    } catch (err) {
      set({ error: errorMessage(err) });
    }
  },

  refreshDownloads: async () => {
    try {
      set({ downloads: await ipc.downloadsList() });
    } catch (err) {
      set({ error: errorMessage(err) });
    }
  },

  run: async (action) => {
    try {
      const result = await action();
      set({ error: null });
      return result;
    } catch (err) {
      set({ error: errorMessage(err) });
      return null;
    }
  },
}));
