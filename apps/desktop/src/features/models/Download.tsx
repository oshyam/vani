import { useState } from "react";
import { Button, Field } from "@vani/ui";
import type { CatalogItem } from "@vani/contracts";
import { Icon } from "../../components/Voice";
import { useApp, type DownloadState } from "../../stores/app";

function bytes(value: number) {
  if (value < 1024) return `${value} B`;
  return value < 1048576 ? `${Math.ceil(value / 1024)} KiB` : `${(value / 1048576).toFixed(1)} MiB`;
}

export function DownloadProgress({ download }: { download: DownloadState }) {
  const file = download !== "connecting" && download.type === "modelDownloadProgress" ? download : null;
  const total = file?.total;
  const percent =
    file && total && total > 0 ? Math.min(100, Math.floor((100 * file.downloaded) / total)) : undefined;
  const label = file
    ? file.file
    : download === "connecting"
      ? "Connecting to Hugging Face…"
      : "Verifying model files…";
  return (
    <div className="progress-box">
      <div className="between">
        <strong role="status">{label}</strong>
        <span>{percent === undefined ? "In progress" : `${percent}%`}</span>
      </div>
      <div className="track" role="progressbar" aria-label={label} aria-valuenow={percent}>
        <i style={{ width: percent === undefined ? undefined : `${percent}%` }} />
      </div>
      <small>
        {file
          ? `${bytes(file.downloaded)}${total ? ` of ${bytes(total)}` : " received"} · Current file`
          : "Keep vani open until setup finishes."}
      </small>
    </div>
  );
}

export function Download({ catalog }: { catalog?: CatalogItem[] }) {
  const { settings, download, downloadModel } = useApp();
  const [language, setLanguage] = useState(settings?.language ?? "en");
  const [error, setError] = useState("");

  async function install() {
    setError("");
    try {
      await downloadModel(language);
    } catch (err) {
      setError(String(err));
    }
  }

  return (
    <form
      className="stack"
      onSubmit={(e) => {
        e.preventDefault();
        void install();
      }}
    >
      <Field label="Language pack">
        <input
          list="languages"
          value={language}
          required
          maxLength={32}
          autoCapitalize="none"
          disabled={!!download}
          onChange={(e) => setLanguage(e.target.value)}
        />
      </Field>
      <datalist id="languages">
        {catalog?.length ? (
          catalog.map(({ code }) => <option key={code} value={code} />)
        ) : (
          <>
            <option value="en">English</option>
            <option value="hi">Hindi</option>
            <option value="es">Spanish</option>
            <option value="fr">French</option>
          </>
        )}
      </datalist>
      {download ? (
        <DownloadProgress download={download} />
      ) : (
        <>
          <small>Choose a suggestion or enter a TinyASR language code.</small>
          <Button disabled={!language.trim()}>
            <Icon name="download" />
            {error
              ? "Retry download"
              : settings?.onboardingComplete
                ? "Download & activate"
                : "Download TinyASR"}
          </Button>
        </>
      )}
      {error && (
        <p className="error" role="alert">
          {error}
        </p>
      )}
    </form>
  );
}
