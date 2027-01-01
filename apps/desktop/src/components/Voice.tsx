import { useApp } from "../stores/app";

const paths = {
  logo: "M3 10v4m4.5-8v12M12 3v18m4.5-14v10M21 10v4",
  home: "M9 5a3 3 0 0 1 6 0v7a3 3 0 0 1-6 0zM5 10v2a7 7 0 0 0 14 0v-2M12 19v3",
  history: "M3 4v5h5M3.5 9a9 9 0 1 1 .7 8M12 7v5l3 2",
  models: "m12 2 10 5-10 5L2 7zM2 12l10 5 10-5M2 17l10 5 10-5",
  settings:
    "M3 7h4m5 0h9M3 17h9m5 0h4M7 7a2.5 2.5 0 1 0 5 0 2.5 2.5 0 1 0-5 0M12 17a2.5 2.5 0 1 0 5 0 2.5 2.5 0 1 0-5 0",
  shield: "M12 2 4 5v6q0 7 8 11 8-4 8-11V5zM8.5 12l2.5 2.5 5-5",
  copy: "M9 9h12v12H9zM15 5V3H3v12h2",
  close: "m6 6 12 12M6 18 18 6",
  check: "m4 12 5 5L20 6",
  down: "m6 9 6 6 6-6",
  download: "M12 3v12m-5-5 5 5 5-5M4 16v5h16v-5",
  stop: "M6 6h12v12H6z",
  retry: "M3 4v5h5M3.5 9a9 9 0 1 1 .7 8",
};

export function Icon({ name, size = 18 }: { name: keyof typeof paths; size?: number }) {
  return (
    <svg
      aria-hidden="true"
      width={size}
      height={size}
      viewBox="0 0 24 24"
      fill={name === "stop" ? "currentColor" : "none"}
      stroke="currentColor"
      strokeWidth={name === "logo" ? 2.8 : 1.8}
      strokeLinecap="round"
      strokeLinejoin="round"
    >
      <path d={paths[name]} />
    </svg>
  );
}

export function Brand() {
  return (
    <div className="brand">
      <span>
        <Icon name="logo" size={23} />
      </span>
      vani
    </div>
  );
}

export function duration(ms: number) {
  const seconds = Number.isFinite(ms) ? Math.floor(ms / 1000) : 0;
  return [Math.floor(seconds / 60), seconds % 60].map((n) => String(n).padStart(2, "0")).join(":");
}

export function Waveform({ bars = 36 }: { bars?: number }) {
  const levels = useApp((s) => s.levels);
  const recording = useApp((s) => s.phase === "recording");
  return (
    <div className="wave" aria-hidden="true">
      {Array.from({ length: bars }, (_, i) => {
        const level = levels[levels.length - bars + i] ?? 0;
        const height = recording
          ? Math.min(1, Math.sqrt(level * 6))
          : ((0.45 + 0.35 * Math.cos(i * 1.7)) * (i + 1)) / bars;
        return <i key={i} style={{ height: `${height * 100}%` }} />;
      })}
    </div>
  );
}
