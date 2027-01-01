import { invoke } from "@tauri-apps/api/core";
import { listen, type UnlistenFn } from "@tauri-apps/api/event";
import type {
  CatalogItem,
  CoreEvent,
  DictationResult,
  EngineStatus,
  InputDevice,
  PermissionHints,
  Settings,
  Transcript,
} from "@vani/contracts";

export const api = {
  openMain: () => invoke<void>("open_main"),
  resizeNotch: (expanded: boolean) => invoke<void>("resize_notch", { expanded }),
  getSettings: () => invoke<Settings>("get_settings"),
  updateSettings: (settings: Settings) => invoke<Settings>("update_settings", { settings }),
  getEngineStatus: () => invoke<EngineStatus>("get_engine_status"),
  listInputDevices: () => invoke<InputDevice[]>("list_input_devices"),
  listModels: () => invoke<CatalogItem[]>("list_models"),
  listInstalledModels: () => invoke<string[]>("list_installed_models"),
  downloadModel: (language: string) => invoke<void>("download_model", { language }),
  activateModel: (language: string) => invoke<void>("activate_model", { language }),
  removeModel: (fileName: string) => invoke<void>("remove_model", { fileName }),
  startDictation: () => invoke<void>("start_dictation"),
  stopDictation: () => invoke<void>("stop_dictation"),
  cancelDictation: () => invoke<void>("cancel_dictation"),
  getHistory: (query?: string) => invoke<Transcript[]>("get_transcript_history", { query: query ?? null }),
  updateTranscript: (id: number, text: string) => invoke<void>("update_transcript", { id, text }),
  deleteTranscript: (id: number) => invoke<void>("delete_transcript", { id }),
  deleteAllTranscripts: () => invoke<void>("delete_all_transcripts"),
  copyText: (text: string) => invoke<void>("copy_text", { text }),
  requestMicrophone: () => invoke<void>("request_microphone"),
  requestAccessibility: () => invoke<boolean>("request_accessibility"),
  permissionHints: () => invoke<PermissionHints>("permission_hints"),
};

export function onCoreEvent(handler: (event: CoreEvent) => void): Promise<UnlistenFn> {
  return listen<CoreEvent>("core-event", (event) => handler(event.payload));
}

export function onDictationFinished(handler: (result: DictationResult) => void): Promise<UnlistenFn> {
  return listen<DictationResult>("dictation-finished", (event) => handler(event.payload));
}
