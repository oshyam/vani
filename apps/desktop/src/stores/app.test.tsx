import { renderToStaticMarkup } from "react-dom/server";
import { afterEach, expect, it } from "vitest";
import { duration } from "../components/Voice";
import { DownloadProgress } from "../features/models/Download";
import { useApp } from "./app";

afterEach(() => useApp.setState(useApp.getInitialState(), true));

it("shows per-file progress without inventing a percentage when size is unknown", () => {
  const { applyEvent } = useApp.getState();
  useApp.setState({ download: "connecting" });
  const event = {
    type: "modelDownloadProgress",
    file: "tiny.gz",
    downloaded: 512,
    total: null,
  } as const;
  applyEvent(event);
  const render = () => renderToStaticMarkup(<DownloadProgress download={useApp.getState().download!} />);
  const unknown = render();
  expect(unknown).toContain('role="progressbar"');
  expect(unknown).not.toContain("aria-valuenow");
  applyEvent({ ...event, total: 2048 });
  expect(render()).toContain('aria-valuenow="25"');
  applyEvent({ type: "modelVerifying" });
  expect(render()).toContain("Verifying model files");
});

it("bounds waveform history and clears recording feedback on cancellation", () => {
  const { applyEvent } = useApp.getState();
  applyEvent({ type: "audioStarted" });
  for (let i = 0; i < 50; i++) {
    applyEvent({ type: "audioLevel", elapsedMs: 72100, level: 0.05 });
  }
  expect(duration(useApp.getState().elapsedMs)).toBe("01:12");
  expect(useApp.getState().levels).toHaveLength(36);
  applyEvent({ type: "transcriptPartial", text: "partial" });
  applyEvent({ type: "dictationCancelled" });
  expect(useApp.getState()).toMatchObject({
    phase: "idle",
    error: null,
    liveText: "",
    levels: [],
    elapsedMs: 0,
  });
});
