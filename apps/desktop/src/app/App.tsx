import { useEffect, useState } from "react";
import { Brand, Icon } from "../components/Voice";
import { api, onCoreEvent, onDictationFinished } from "../lib/api";
import { useApp } from "../stores/app";
import { Onboarding } from "../features/onboarding/Onboarding";
import { Home } from "../features/dictation/Home";
import { History } from "../features/history/History";
import { Models } from "../features/models/Models";
import { Settings } from "../features/settings/Settings";

export function App() {
  const view = useApp((s) => s.view);
  const settings = useApp((s) => s.settings);
  const status = useApp((s) => s.status);
  const downloading = useApp((s) => !!s.download);
  const phase = useApp((s) => s.phase);
  const { setView, setSettings, setStatus, applyEvent, setResult } = useApp.getState();
  const [error, setError] = useState("");

  useEffect(() => {
    api
      .getSettings()
      .then(setSettings)
      .catch((err: unknown) => setError(String(err)));
    api
      .getEngineStatus()
      .then(setStatus)
      .catch((err: unknown) => setError(String(err)));
    api.requestMicrophone().catch(() => {
      // The dictation screen shows the microphone hint if access is denied.
    });
    api.requestAccessibility().catch(() => {
      // Insertion falls back to the clipboard if Accessibility is denied.
    });
    const unsubs = [onCoreEvent(applyEvent), onDictationFinished(setResult)];
    return () => {
      unsubs.forEach((p) => p.then((fn) => fn()));
    };
  }, [applyEvent, setResult, setSettings, setStatus]);

  if (!settings || !status) {
    return <main className="setup">{error || "Loading vani…"}</main>;
  }

  if (!settings.onboardingComplete) {
    return <Onboarding />;
  }

  return (
    <div className="app">
      <nav className="nav" aria-label="Main">
        <Brand />
        {(
          [
            ["home", "Dictation"],
            ["history", "History"],
            ["models", "Models"],
            ["settings", "Settings"],
          ] as const
        ).map(([id, label]) => (
          <button key={id} aria-current={view === id ? "page" : undefined} onClick={() => setView(id)}>
            <Icon name={id} />
            {label}
            {id === "models" && downloading && <span className="spinner" />}
            {id === "home" && phase === "recording" && <span className="dot" />}
          </button>
        ))}
        <small className="row">
          <Icon name="shield" size={16} />
          On-device audio
        </small>
      </nav>
      <main className="main" key={view}>
        {view === "home" && <Home />}
        {view === "history" && <History />}
        {view === "models" && <Models />}
        {view === "settings" && <Settings />}
      </main>
    </div>
  );
}
