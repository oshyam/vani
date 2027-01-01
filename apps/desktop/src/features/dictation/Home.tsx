import { useState } from "react";
import { Button } from "@vani/ui";
import { duration, Icon, Waveform } from "../../components/Voice";
import { api } from "../../lib/api";
import { useApp } from "../../stores/app";

export function Home() {
  const { status, phase, liveText, error, lastResult, settings, elapsedMs, setView, download } =
    useApp();
  const [failure, setFailure] = useState("");
  const [copied, setCopied] = useState("");
  const recording = phase === "recording";
  const busy = phase === "processing" || phase === "starting";
  const ready = status?.modelReady;
  const text = phase === "idle" ? lastResult?.finalText : liveText;
  const shortcut = settings?.shortcut.replace(
    /CommandOrControl|CmdOrCtrl/i,
    /Mac/.test(navigator.platform) ? "⌘" : "Ctrl",
  );
  const label = {
    idle: "Start dictation",
    starting: "Starting microphone…",
    recording: "Stop dictation",
    processing: "Transcribing…",
    completed: "Start dictation",
    error: "Try again",
  }[phase];

  function run(action: () => Promise<void>) {
    setFailure("");
    setCopied("");
    action().catch((err: unknown) => setFailure(String(err)));
  }

  return (
    <section className="stack home">
      <header className="between">
        <h1>Dictation</h1>
        <button className="badge" onClick={() => setView("models")}>
          {ready && <i className="dot" />} {status?.language.toUpperCase()} ·{" "}
          {ready ? "Offline ready" : "Model needed"}
        </button>
      </header>
      <div className={`studio panel ${recording ? "recording" : ""}`}>
        <div className="session" role="status">
          {recording ? (
            <>
              <i className="dot" />
              Listening <time>{duration(elapsedMs)}</time>
            </>
          ) : busy ? (
            label
          ) : download ? (
            "Installing model…"
          ) : ready ? (
            "Ready to dictate"
          ) : (
            "Set up speech recognition"
          )}
        </div>
        <div className="sound">
          <Waveform />
          <button
            className="mic"
            aria-label={label}
            title={label}
            disabled={busy || (!recording && (!ready || !!download))}
            onClick={() => run(recording ? api.stopDictation : api.startDictation)}
          >
            {busy ? <span className="spinner" /> : <Icon name={recording ? "stop" : "home"} size={34} />}
          </button>
          <Waveform />
        </div>
        <div className="row">
          {!ready ? (
            <Button onClick={() => setView("models")}>Go to models</Button>
          ) : recording ? (
            <>
              <Button tone="ghost" onClick={() => run(api.cancelDictation)}>
                Cancel
              </Button>
              <Button onClick={() => run(api.stopDictation)}>Stop & transcribe</Button>
            </>
          ) : busy ? (
            <span className="muted">Working on this device</span>
          ) : (
            <>
              <span>
                {settings?.activationMode === "pushToTalk"
                  ? "Hold"
                  : settings?.activationMode === "auto"
                    ? "Press, speak, then pause"
                    : "Press"}
              </span>
              <span className="keys">
                {shortcut?.split("+").map((key) => (
                  <kbd key={key}>{key}</kbd>
                ))}
              </span>
              <span>in any text field</span>
            </>
          )}
        </div>
      </div>
      {(error || failure) && (
        <p className="error" role="alert">
          {failure || error}
        </p>
      )}
      <article className="panel stack transcript">
        <div className="between">
          <h2>{recording || busy ? "Live transcript" : "Transcript"}</h2>
          {text && (
            <Button
              tone="ghost"
              onClick={() =>
                run(async () => {
                  await api.copyText(text);
                  setCopied(text);
                })
              }
            >
              <Icon name={copied === text ? "check" : "copy"} size={15} />
              {copied === text ? "Copied" : "Copy"}
            </Button>
          )}
        </div>
        <p className={text ? "words" : "muted"}>
          {text ||
            (recording
              ? "Listening for speech…"
              : "Click the microphone or use your shortcut to start.")}
        </p>
        {phase === "completed" && lastResult && lastResult.finalText === text && (
          <small>
            {duration(elapsedMs)} · {lastResult.insert.message || "Transcription complete"}
          </small>
        )}
      </article>
    </section>
  );
}
