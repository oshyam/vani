import { useEffect, useState } from "react";
import { Button } from "@vani/ui";
import { duration, Icon } from "../../components/Voice";
import { api } from "../../lib/api";
import { useApp } from "../../stores/app";

export function History() {
  const { history, setHistory, lastResult } = useApp();
  const [query, setQuery] = useState("");
  const [confirm, setConfirm] = useState(false);
  const [edit, setEdit] = useState<{ id: number; text: string } | null>(null);
  const [copied, setCopied] = useState<number | null>(null);
  const [error, setError] = useState("");

  async function change(action: Promise<void>) {
    setError("");
    try {
      await action;
      setConfirm(false);
      setEdit(null);
      setHistory(await api.getHistory(query));
    } catch (err) {
      setError(String(err));
    }
  }

  useEffect(() => {
    let active = true;
    api
      .getHistory(query)
      .then((items) => {
        if (active) setHistory(items);
      })
      .catch((err: unknown) => {
        if (active) setError(String(err));
      });
    return () => {
      active = false;
    };
  }, [query, lastResult, setHistory]);

  return (
    <section className="stack">
      <h1>History</h1>
      <div className="row">
        <input
          className="search"
          type="search"
          aria-label="Search transcripts"
          value={query}
          placeholder="Search transcripts"
          onChange={(e) => setQuery(e.target.value)}
        />
        {!query &&
          history.length > 0 &&
          (confirm ? (
            <>
              <Button tone="ghost" onClick={() => setConfirm(false)}>
                Cancel
              </Button>
              <Button tone="danger" onClick={() => change(api.deleteAllTranscripts())}>
                Permanently delete all
              </Button>
            </>
          ) : (
            <Button tone="ghost" onClick={() => setConfirm(true)}>
              Delete all
            </Button>
          ))}
      </div>
      {error && (
        <p className="error" role="alert">
          {error}
        </p>
      )}
      {history.length === 0 && (
        <div className="panel empty">
          <Icon name="history" size={28} />
          <h2>{query ? "No matching transcripts" : "No transcripts yet"}</h2>
          <p className="muted">
            {query
              ? "Try a different search."
              : "Turn on history in Settings to keep completed dictations here."}
          </p>
        </div>
      )}
      {history.map((item) => (
        <article className="panel stack" key={item.id}>
          <small>
            {new Date(item.createdAt).toLocaleString()} · {item.language.toUpperCase()} ·{" "}
            {duration(item.durationMs)}
          </small>
          {edit?.id === item.id ? (
            <>
              <textarea
                aria-label="Edit transcript"
                value={edit.text}
                onChange={(e) => setEdit({ ...edit, text: e.target.value })}
              />
              <div className="row">
                <Button
                  disabled={!edit.text.trim()}
                  onClick={() => change(api.updateTranscript(item.id, edit.text))}
                >
                  Save
                </Button>
                <Button tone="ghost" onClick={() => setEdit(null)}>
                  Cancel
                </Button>
              </div>
            </>
          ) : (
            <>
              <p className="words">{item.finalText}</p>
              <div className="row">
                <Button
                  tone="ghost"
                  onClick={() =>
                    api
                      .copyText(item.finalText)
                      .then(() => setCopied(item.id))
                      .catch((err: unknown) => setError(String(err)))
                  }
                >
                  <Icon name="copy" size={15} />
                  {copied === item.id ? "Copied" : "Copy"}
                </Button>
                <Button tone="ghost" onClick={() => setEdit({ id: item.id, text: item.finalText })}>
                  Edit
                </Button>
                <Button tone="danger" onClick={() => change(api.deleteTranscript(item.id))}>
                  Delete
                </Button>
              </div>
            </>
          )}
        </article>
      ))}
    </section>
  );
}
