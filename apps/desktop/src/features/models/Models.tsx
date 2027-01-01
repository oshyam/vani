import { useEffect, useState } from "react";
import { Button } from "@vani/ui";
import { Download } from "./Download";
import type { CatalogItem } from "@vani/contracts";
import { api } from "../../lib/api";
import { useApp } from "../../stores/app";

export function Models() {
  const { download, setStatus, status } = useApp();
  const [catalog, setCatalog] = useState<CatalogItem[]>([]);
  const [installed, setInstalled] = useState<string[]>([]);
  const [error, setError] = useState<string | null>(null);
  const [remove, setRemove] = useState("");

  async function refresh() {
    setInstalled(await api.listInstalledModels());
    setStatus(await api.getEngineStatus());
  }

  useEffect(() => {
    if (!download) refresh().catch((err: unknown) => setError(String(err)));
  }, [download === null]);

  return (
    <section className="stack">
      <h1>Models</h1>
      <div className="panel stack">
        <div className="between">
          <h2>TinyASR</h2>
          {status?.modelReady && <span className="badge">{status.language.toUpperCase()} · Active</span>}
        </div>
        <p className="muted">Language packs download from Hugging Face and stay on this device.</p>
        <Download catalog={catalog} />
        <button
          className="link"
          onClick={() => {
            setError(null);
            api
              .listModels()
              .then(setCatalog)
              .catch((err: unknown) => setError(String(err)));
          }}
        >
          {catalog.length
            ? `${catalog.length} languages available in the list`
            : "Load all available languages"}
        </button>
      </div>
      {error && (
        <p className="error" role="alert">
          {error}
        </p>
      )}
      <div className="panel">
        <h2>Installed files</h2>
        {!installed.length && <p className="muted">No models installed yet.</p>}
        {installed.map((file) => (
          <div className="between file" key={file}>
            <span>{file}</span>
            {remove === file ? (
              <div className="row">
                <Button tone="ghost" onClick={() => setRemove("")}>
                  Cancel
                </Button>
                <Button
                  tone="danger"
                  disabled={!!download}
                  onClick={() =>
                    api
                      .removeModel(file)
                      .then(refresh)
                      .then(() => setRemove(""))
                      .catch((err: unknown) => setError(String(err)))
                  }
                >
                  Confirm removal
                </Button>
              </div>
            ) : (
              <Button tone="ghost" disabled={!!download} onClick={() => setRemove(file)}>
                Remove
              </Button>
            )}
          </div>
        ))}
      </div>
    </section>
  );
}
