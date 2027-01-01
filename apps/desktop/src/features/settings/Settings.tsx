import { useEffect, useState } from "react";
import { Button, Field } from "@vani/ui";
import type { InputDevice, Settings as SettingsType } from "@vani/contracts";
import { api } from "../../lib/api";
import { useApp } from "../../stores/app";

export function Settings() {
  const { settings, setSettings, setView } = useApp();
  const [draft, setDraft] = useState<SettingsType | null>(settings);
  const [vocabulary, setVocabulary] = useState(settings?.customVocabulary.join(", ") ?? "");
  const [saved, setSaved] = useState(false);
  const [devices, setDevices] = useState<InputDevice[]>([]);
  const [error, setError] = useState<string | null>(null);

  useEffect(() => setDraft(settings), [settings]);
  useEffect(() => {
    api
      .listInputDevices()
      .then(setDevices)
      .catch((err: unknown) => setError(String(err)));
  }, []);

  if (!draft) return null;
  const notch = draft.notch;
  const updateNotch = (patch: Partial<typeof notch>) =>
    setDraft({ ...draft, notch: { ...notch, ...patch } });

  return (
    <section className="stack preferences" onChange={() => setSaved(false)}>
      <h1>Settings</h1>
      <div className="panel form-grid">
        <h2>Dictation</h2>
        <Field label="Shortcut">
          <input
            value={draft.shortcut}
            onChange={(e) => setDraft({ ...draft, shortcut: e.target.value })}
          />
        </Field>
        <Field label="Activation">
          <select
            value={draft.activationMode}
            onChange={(e) =>
              setDraft({ ...draft, activationMode: e.target.value as SettingsType["activationMode"] })
            }
          >
            <option value="toggle">Toggle</option>
            <option value="pushToTalk">Push to talk</option>
            <option value="auto">Auto: stop after a pause</option>
          </select>
        </Field>
        <Field label="Microphone">
          <select
            value={draft.microphone ?? ""}
            onChange={(e) => setDraft({ ...draft, microphone: e.target.value || null })}
          >
            <option value="">System default</option>
            {devices.map((device) => (
              <option key={device.name} value={device.name}>
                {device.name}
              </option>
            ))}
          </select>
        </Field>
        <label className="row">
          <input
            type="checkbox"
            checked={draft.autoDetectLanguage}
            onChange={(e) => setDraft({ ...draft, autoDetectLanguage: e.target.checked })}
          />
          Auto-detect language
        </label>
        {!draft.autoDetectLanguage && (
          <Field label="Language">
            <input
              value={draft.language}
              maxLength={32}
              autoCapitalize="none"
              onChange={(e) => setDraft({ ...draft, language: e.target.value })}
            />
          </Field>
        )}
        <div className="field">
          <span>Models</span>
          <Button tone="ghost" onClick={() => setView("models")}>
            {draft.language.toUpperCase()} · Manage models
          </Button>
        </div>
        <Field label="Cleanup">
          <select
            value={draft.cleanupMode}
            onChange={(e) =>
              setDraft({ ...draft, cleanupMode: e.target.value as SettingsType["cleanupMode"] })
            }
          >
            <option value="raw">Raw</option>
            <option value="clean">Clean</option>
          </select>
        </Field>
        <Field label="Insertion">
          <select
            value={draft.insertionMode}
            onChange={(e) =>
              setDraft({ ...draft, insertionMode: e.target.value as SettingsType["insertionMode"] })
            }
          >
            <option value="insert">Insert into the active app</option>
            <option value="clipboard">Copy to clipboard</option>
          </select>
        </Field>
        <Field label="Custom vocabulary, comma separated">
          <input value={vocabulary} onChange={(e) => setVocabulary(e.target.value)} />
        </Field>
        <label className="row">
          <input
            type="checkbox"
            checked={draft.historyEnabled}
            onChange={(e) => setDraft({ ...draft, historyEnabled: e.target.checked })}
          />
          Keep transcript history
        </label>
        <label className="row">
          <input
            type="checkbox"
            checked={draft.launchAtLogin}
            onChange={(e) => setDraft({ ...draft, launchAtLogin: e.target.checked })}
          />
          Launch at login
        </label>
      </div>
      <div className="panel form-grid">
        <h2>Dynamic Notch</h2>
        <label className="row">
          <input
            type="checkbox"
            checked={draft.notch.enabled}
            onChange={(e) => updateNotch({ enabled: e.target.checked })}
          />
          Show the Dynamic Notch
        </label>
        {notch.enabled && (
          <>
            <label className="row">
              <input
                type="checkbox"
                checked={notch.alwaysOnTop}
                onChange={(e) => updateNotch({ alwaysOnTop: e.target.checked })}
              />
              Always on top
            </label>
            <Field label="Position">
              <select
                value={draft.notch.position}
                onChange={(e) => updateNotch({ position: e.target.value as typeof notch.position })}
              >
                <option value="topCenter">Top centre</option>
                <option value="topLeft">Top left</option>
                <option value="topRight">Top right</option>
              </select>
            </Field>
            <Field label="Size">
              <select
                value={notch.size}
                onChange={(e) => updateNotch({ size: e.target.value as typeof notch.size })}
              >
                <option value="compact">Compact</option>
                <option value="normal">Normal</option>
                <option value="expanded">Expanded</option>
              </select>
            </Field>
            <Field label="Theme">
              <select
                value={notch.theme}
                onChange={(e) => updateNotch({ theme: e.target.value as typeof notch.theme })}
              >
                <option value="system">System</option>
                <option value="dark">Dark</option>
                <option value="light">Light</option>
              </select>
            </Field>
            <Field label="Animation">
              <select
                value={notch.animation}
                onChange={(e) => updateNotch({ animation: e.target.value as typeof notch.animation })}
              >
                <option value="off">Off</option>
                <option value="subtle">Subtle</option>
                <option value="fluid">Fluid</option>
              </select>
            </Field>
            <Field label={`Opacity · ${Math.round(notch.opacity * 100)}%`}>
              <input
                type="range"
                min="0.5"
                max="1"
                step="0.01"
                value={notch.opacity}
                onChange={(e) => updateNotch({ opacity: e.target.valueAsNumber })}
              />
            </Field>
            <Field label={`Corner radius · ${notch.cornerRadius}px`}>
              <input
                type="range"
                min="0"
                max="30"
                value={notch.cornerRadius}
                onChange={(e) => updateNotch({ cornerRadius: e.target.valueAsNumber })}
              />
            </Field>
            <Field
              label={`Hide after completion · ${notch.autoHideMs ? `${notch.autoHideMs / 1000}s` : "Never"}`}
            >
              <input
                type="range"
                min="0"
                max="10000"
                step="100"
                value={notch.autoHideMs}
                onChange={(e) => updateNotch({ autoHideMs: e.target.valueAsNumber })}
              />
            </Field>
          </>
        )}
      </div>
      <footer className="row">
        <Button
          disabled={!draft.shortcut.trim()}
          onClick={() => {
            setError(null);
            api
              .updateSettings({
                ...draft,
                shortcut: draft.shortcut.trim(),
                customVocabulary: vocabulary
                  .split(",")
                  .map((s) => s.trim())
                  .filter(Boolean),
              })
              .then((next) => {
                setSettings(next);
                setSaved(true);
              })
              .catch((err: unknown) => setError(String(err)));
          }}
        >
          Save settings
        </Button>
        {error ? (
          <p className="error" role="alert">
            {error}
          </p>
        ) : (
          saved && <small role="status">Settings saved</small>
        )}
      </footer>
    </section>
  );
}
