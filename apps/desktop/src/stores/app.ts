import { create } from "zustand";
import type {
  CoreEvent,
  DictationResult,
  EngineStatus,
  NotchSettings,
  Settings,
  Transcript,
} from "@vani/contracts";
import { api } from "../lib/api";

type View = "home" | "history" | "models" | "settings";
export type DownloadState =
  | "connecting"
  | Extract<CoreEvent, { type: "modelDownloadProgress" | "modelVerifying" }>;

interface AppState {
  view: View;
  settings: Settings | null;
  status: EngineStatus | null;
  history: Transcript[];
  liveText: string;
  levels: number[];
  notch: NotchSettings | null;
  elapsedMs: number;
  phase: "idle" | "starting" | "recording" | "processing" | "completed" | "error";
  error: string | null;
  lastResult: DictationResult | null;
  download: DownloadState | null;
  downloadModel: (language: string) => Promise<void>;
  setView: (view: View) => void;
  setSettings: (settings: Settings) => void;
  setStatus: (status: EngineStatus) => void;
  setHistory: (history: Transcript[]) => void;
  applyEvent: (event: CoreEvent) => void;
  setResult: (result: DictationResult) => void;
}

export const useApp = create<AppState>((set, get) => ({
  view: "home",
  settings: null,
  status: null,
  history: [],
  liveText: "",
  levels: [],
  notch: null,
  elapsedMs: 0,
  phase: "idle",
  error: null,
  lastResult: null,
  download: null,
  downloadModel: async (language) => {
    if (get().download) return;
    set({ download: "connecting" });
    try {
      await api.downloadModel(language.trim().toLowerCase());
      const [settings, status] = await Promise.all([api.getSettings(), api.getEngineStatus()]);
      set({ settings, status });
    } finally {
      set({ download: null });
    }
  },
  setView: (view) => set({ view }),
  setSettings: (settings) => set({ settings }),
  setStatus: (status) => set({ status }),
  setHistory: (history) => set({ history }),
  setResult: (lastResult) =>
    set({
      lastResult,
      liveText: lastResult.finalText,
      elapsedMs: lastResult.durationMs,
      phase: "completed",
    }),
  applyEvent: (event) =>
    set((state) => {
      switch (event.type) {
        case "sessionStarting":
          return {
            phase: "starting",
            notch: event.notch,
            liveText: "",
            error: null,
            levels: [],
            elapsedMs: 0,
          };
        case "dictationCancelled":
          return { phase: "idle", liveText: "", error: null, elapsedMs: 0, levels: [] };
        case "audioStarted":
          return { phase: "recording", liveText: "", error: null, elapsedMs: 0, levels: [] };
        case "audioLevel":
          return { levels: [...state.levels.slice(-35), event.level], elapsedMs: event.elapsedMs };
        case "transcriptPartial":
          return { liveText: event.text };
        case "engineProcessing":
          return { phase: "processing" };
        case "transcriptFinal":
          return { liveText: event.text, phase: "completed" };
        case "engineError":
          return { phase: "error", error: event.message };
        case "modelDownloadProgress":
        case "modelVerifying":
          return state.download ? { download: event } : state;
        default:
          return state;
      }
    }),
}));
