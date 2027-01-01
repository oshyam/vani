export type ActivationMode = "toggle" | "pushToTalk" | "auto";
export type CleanupMode = "raw" | "clean";
export type InsertionMode = "insert" | "clipboard";
export type NotchPosition = "topCenter" | "topLeft" | "topRight";
export type NotchSize = "compact" | "normal" | "expanded";
export type NotchTheme = "dark" | "light" | "system";
export type NotchAnimation = "off" | "subtle" | "fluid";

export interface NotchSettings {
  enabled: boolean;
  position: NotchPosition;
  size: NotchSize;
  theme: NotchTheme;
  animation: NotchAnimation;
  opacity: number;
  cornerRadius: number;
  autoHideMs: number;
  alwaysOnTop: boolean;
}

export interface Settings {
  onboardingComplete: boolean;
  shortcut: string;
  activationMode: ActivationMode;
  microphone: string | null;
  language: string;
  autoDetectLanguage: boolean;
  cleanupMode: CleanupMode;
  fillerWords: string[];
  customVocabulary: string[];
  insertionMode: InsertionMode;
  restoreClipboard: boolean;
  historyEnabled: boolean;
  historyRetentionDays: number | null;
  launchAtLogin: boolean;
  inferenceThreads: number;
  notch: NotchSettings;
}

export interface Transcript {
  id: number;
  createdAt: string;
  rawText: string;
  finalText: string;
  language: string;
  durationMs: number;
}

export interface EngineStatus {
  modelReady: boolean;
  loaded: boolean;
  language: string;
  libraryVersion: number;
  message: string | null;
}

export interface CatalogItem {
  code: string;
  fileName: string;
  version: number;
}

export interface InputDevice {
  name: string;
  isDefault: boolean;
}

export interface InsertResult {
  inserted: boolean;
  copied: boolean;
  clipboardRestored: boolean;
  message: string | null;
}

export interface DictationResult {
  rawText: string;
  finalText: string;
  language: string;
  durationMs: number;
  insert: InsertResult;
}

export type CoreEvent =
  | { type: "sessionStarting"; notch: NotchSettings }
  | { type: "dictationCancelled" }
  | { type: "audioStarted" }
  | { type: "audioLevel"; level: number; elapsedMs: number }
  | { type: "transcriptPartial"; text: string }
  | { type: "engineProcessing" }
  | { type: "transcriptFinal"; text: string }
  | { type: "engineError"; message: string }
  | { type: "modelVerifying" }
  | { type: "modelDownloadProgress"; file: string; downloaded: number; total: number | null };

export interface PermissionHints {
  microphone: string;
  accessibility: string;
}
