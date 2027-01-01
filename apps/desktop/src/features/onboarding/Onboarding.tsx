import { useState } from "react";
import { Button, Field } from "@vani/ui";
import { api } from "../../lib/api";
import { useApp } from "../../stores/app";
import { Brand, Icon } from "../../components/Voice";
import { Download } from "../models/Download";

export function Onboarding() {
  const { settings, setSettings, status } = useApp();
  const [shortcut, setShortcut] = useState(settings?.shortcut ?? "");
  const [busy, setBusy] = useState(false);
  const [error, setError] = useState<string | null>(null);
  const ready = status?.modelReady && status.loaded;

  if (!settings) return null;
  const current = settings;

  async function finish() {
    setBusy(true);
    setError(null);
    try {
      const next = await api.updateSettings({
        ...current,
        shortcut: shortcut.trim(),
        onboardingComplete: true,
      });
      setSettings(next);
    } catch (err) {
      setError(err instanceof Error ? err.message : String(err));
    } finally {
      setBusy(false);
    }
  }

  return (
    <main className="setup">
      <section className="panel stack">
        <div className="between">
          <Brand />
          <small>Step {ready ? 2 : 1} of 2</small>
        </div>
        <h1>{ready ? "Set your shortcut" : "Welcome to vani"}</h1>
        {!ready ? (
          <>
            <p className="muted">
              Download TinyASR once from Hugging Face. After setup, you can dictate offline in your
              favourite apps.
            </p>
            <Download />
          </>
        ) : (
          <>
            <Field label="Global shortcut">
              <input value={shortcut} onChange={(e) => setShortcut(e.target.value)} />
            </Field>
            <p className="muted">
              Confirm a shortcut, then grant microphone and Accessibility access when asked. After
              setup, focus Chrome or another text field, use the shortcut, and speak. Toggle starts
              and stops; Auto stops after a pause.
            </p>
            <Button disabled={busy || !shortcut.trim()} onClick={finish}>
              Finish setup
            </Button>
          </>
        )}
        {error && (
          <p className="error" role="alert">
            {error}
          </p>
        )}
        <small className="row">
          <Icon name="shield" />
          Your voice stays on this device.
        </small>
      </section>
    </main>
  );
}
