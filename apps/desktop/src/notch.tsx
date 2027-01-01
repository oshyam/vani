import React, { useEffect, useState } from "react";
import ReactDOM from "react-dom/client";
import { getCurrentWindow } from "@tauri-apps/api/window";
import { api, onCoreEvent } from "./lib/api";
import { duration, Icon, Waveform } from "./components/Voice";
import { useApp } from "./stores/app";
import "./styles/app.css";

function Notch() {
  const { phase, liveText, elapsedMs, error, notch, applyEvent } = useApp();
  const [expanded, setExpanded] = useState(false);
  const [hovering, setHovering] = useState(false);
  const [copied, setCopied] = useState(false);
  const [failure, setFailure] = useState("");
  const recording = phase === "recording";
  const done = phase === "completed";
  const failed = phase === "error";
  const label = {
    idle: "Ready",
    starting: "Starting…",
    recording: "Listening",
    processing: "Transcribing…",
    completed: copied ? "Copied" : "Transcribed",
    error: "Dictation failed",
  }[phase];
  const preview = failure || error || liveText || label;

  function run(action: Promise<void>) {
    setFailure("");
    action.catch((err: unknown) => setFailure(String(err)));
  }

  function dismiss() {
    run(getCurrentWindow().hide());
  }

  useEffect(() => {
    api.getSettings().then((settings) => useApp.setState({ notch: settings.notch })).catch(() => {
      // The sessionStarting event still supplies notch settings if this fails.
    });
    const subscription = onCoreEvent((event) => {
      if (event.type === "sessionStarting") {
        setExpanded(false);
        setCopied(false);
        setFailure("");
        setHovering(false);
      }
      if (event.type === "dictationCancelled") dismiss();
      applyEvent(event);
    });
    return () => {
      void subscription.then((fn) => fn());
    };
  }, [applyEvent]);

  useEffect(() => {
    if (!done || !notch?.autoHideMs || expanded || hovering || failure) return;
    const timer = window.setTimeout(dismiss, notch.autoHideMs);
    return () => clearTimeout(timer);
  }, [done, notch, expanded, hovering, failure]);

  // The native window is shown before the session event can arrive, so keep the
  // bar visible instead of rendering an empty transparent window.
  if (notch && !notch.enabled) return null;
  const theme = notch?.theme ?? "system";
  const animation = notch?.animation ?? "subtle";
  const radius = notch?.cornerRadius ?? 18;
  const opacity = notch?.opacity ?? 0.92;

  return (
    <aside
      className="notch"
      data-theme={theme}
      data-motion={animation}
      style={{ borderRadius: radius, "--alpha": opacity } as React.CSSProperties}
      onMouseEnter={() => setHovering(true)}
      onMouseLeave={() => setHovering(false)}
    >
      <div className="notch-bar">
        <button aria-label="Open vani" title="Open vani" onClick={() => run(api.openMain())}>
          <Icon name="logo" />
        </button>
        <span className="sr-only" role="status">
          {label}
        </span>
        {recording ? (
          <>
            <time>{duration(elapsedMs)}</time>
            {failure ? (
              <span className="preview" title={failure}>
                {failure}
              </span>
            ) : (
              <Waveform bars={18} />
            )}
            <button
              className="stop"
              aria-label="Stop dictation"
              title="Stop dictation"
              onClick={() => run(api.stopDictation())}
            >
              <Icon name="stop" />
            </button>
          </>
        ) : (
          <>
            {done ? <Icon name="check" /> : failed ? <strong>!</strong> : <span className="spinner" />}
            <span className="preview" title={preview}>
              {done || failed || failure ? preview : label}
            </span>
            {done && (
              <button
                title="Copy transcript"
                aria-label="Copy transcript"
                onClick={() => run(api.copyText(liveText).then(() => setCopied(true)))}
              >
                <Icon name={copied ? "check" : "copy"} />
              </button>
            )}
            {failed && (
              <button title="Retry" aria-label="Retry" onClick={() => run(api.startDictation())}>
                <Icon name="retry" />
              </button>
            )}
          </>
        )}
        {(recording || done || failed) && (
          <button
            aria-label={recording ? "Cancel dictation" : "Dismiss"}
            title={recording ? "Cancel dictation" : "Dismiss"}
            onClick={() => (recording ? run(api.cancelDictation()) : dismiss())}
          >
            <Icon name="close" />
          </button>
        )}
        <button
          aria-label={expanded ? "Collapse" : "Expand"}
          aria-expanded={expanded}
          onClick={() => run(api.resizeNotch(!expanded).then(() => setExpanded(!expanded)))}
        >
          <Icon name="down" />
        </button>
      </div>
      {expanded && <p className="notch-text">{preview}</p>}
    </aside>
  );
}

ReactDOM.createRoot(document.getElementById("root")!).render(
  <React.StrictMode>
    <Notch />
  </React.StrictMode>,
);
