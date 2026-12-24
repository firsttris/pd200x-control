/** What the core computes, again for the mock backend. Pure. */
import {
  type Change,
  type Dynamics,
  type EqBand,
  type LiveState,
  MAX_BOOST_DB,
  PRESETS,
  type Profile,
  type Proposal,
  type RecordingInfo,
  type Scene,
  type Snapshot,
  TARGET_PEAK_DB,
} from "../bindings";

export const round1 = (v: number) => Math.round(v * 10) / 10;
const EQ_BANDS = 7;
const DB_PER_GAIN_STEP = 0.42;

/** Same rules as `calibrate::propose` in the core. */
export function propose(peak: number, gain: number, volumeDb: number): Proposal {
  const boostDb = Math.max(0, volumeDb);
  let needed = TARGET_PEAK_DB - (peak + boostDb);
  let newGain = gain;
  let newBoost = boostDb;
  if (needed > 0) {
    const fromGain = Math.min(needed, (100 - newGain) * DB_PER_GAIN_STEP);
    newGain += fromGain / DB_PER_GAIN_STEP;
    needed -= fromGain;
    newBoost += needed;
  } else {
    const fromBoost = Math.min(-needed, newBoost);
    newBoost -= fromBoost;
    needed += fromBoost;
    newGain += needed / DB_PER_GAIN_STEP;
  }
  newGain = Math.round(Math.min(100, Math.max(0, newGain)));
  newBoost = round1(Math.min(MAX_BOOST_DB, Math.max(0, newBoost)));
  return {
    measuredPeakDb: round1(peak),
    gain: newGain,
    boostDb: newBoost,
    expectedPeakDb: round1(peak + (newGain - gain) * DB_PER_GAIN_STEP + newBoost),
  };
}

/** `podcast`, `podcast-2`, … like `presets::unique_id` in the core. */
export function uniqueId(name: string, others: { id: string }[]): string {
  let base = name
    .toLowerCase()
    .replace(/[^a-z0-9]+/g, "-")
    .replace(/^-+|-+$/g, "");
  if (!base || PRESETS.some((p) => p.id === base)) base = `profile-${base}`;
  const taken = (id: string) => others.some((o) => o.id === id);
  if (!taken(base)) return base;
  let n = 2;
  while (taken(`${base}-${n}`)) n++;
  return `${base}-${n}`;
}

/** Which own profile or preset sounds like this, `saved` first, like `presets::detect` in the core. */
export function detect(eq: EqBand[], profiles: Profile[] = [], saved?: string | null): string | null {
  const presets = PRESETS as unknown as { id: string; eq: EqBand[] }[];
  const matching = [...profiles, ...presets].filter((p) => sameEq(p.eq, eq));
  return (matching.find((p) => p.id === saved) ?? matching[0])?.id ?? null;
}

/** Like `presets::same_eq` in the core. */
function sameEq(x: EqBand[], y: EqBand[]): boolean {
  const same = (a: EqBand, b: EqBand) =>
    a.enabled === b.enabled &&
    (!a.enabled ||
      (a.filter === b.filter &&
        a.frequency === b.frequency &&
        Math.abs((a.gainDb ?? 0) - (b.gainDb ?? 0)) < 0.05 &&
        Math.abs((a.q ?? 1) - (b.q ?? 1)) < 0.011));
  return x.every((band, i) => same(band, y[i]));
}

/** The range a change leaves, if any, like `changes::validate` in the core. */
export function outOfRange(change: Change): string | null {
  switch (change.kind) {
    case "gain":
    case "headphone":
    case "rgbBrightness":
      return change.value > 100 ? "0–100" : null;
    case "ncStrength":
      return change.value > 40 ? "noise cancellation strength 0–40" : null;
    case "eqBand":
      return change.value.index >= EQ_BANDS ? "EQ band 0–6" : null;
    default:
      return null;
  }
}

/** What is set now as a scene, like `scenes::capture` in the core. */
export function captureScene(snapshot: Snapshot, live: LiveState, name = ""): Scene {
  const { tone, lighting } = structuredClone(snapshot);
  const boostDb = snapshot.boostDb == null ? null : Math.min(MAX_BOOST_DB, snapshot.boostDb);
  const { gain, noiseCancellation, ncStrength } = live;
  return { id: "", name, gain, noiseCancellation, ncStrength, boostDb, tone, lighting };
}

/** Like `scenes::active` in the core. */
export function activeScene(scenes: Scene[] = [], now: Scene): string | null {
  const dynamics = (a: Dynamics, b: Dynamics) =>
    a.enabled === b.enabled && (!a.enabled || a.thresholdDb === b.thresholdDb);
  const same = (a: Scene, b: Scene) =>
    a.gain === b.gain &&
    a.noiseCancellation === b.noiseCancellation &&
    (!a.noiseCancellation || a.ncStrength === b.ncStrength) &&
    (a.boostDb == null || b.boostDb == null || Math.abs(a.boostDb - b.boostDb) < 0.2) &&
    (!a.tone ||
      !b.tone ||
      (sameEq(a.tone.eq, b.tone.eq) &&
        dynamics(a.tone.compressor, b.tone.compressor) &&
        dynamics(a.tone.limiter, b.tone.limiter))) &&
    (!a.lighting ||
      !b.lighting ||
      (!a.lighting.enabled && !b.lighting.enabled) ||
      (a.lighting.enabled === b.lighting.enabled &&
        a.lighting.brightness === b.lighting.brightness &&
        a.lighting.color === b.lighting.color &&
        a.lighting.linkage === b.lighting.linkage));
  return scenes.find((s) => same(s, now))?.id ?? null;
}

/** A recording of the simulated voice: peaks at `voiceDb` plus the boost. */
export function fakeRecording(durationMs: number, peakDb: number): RecordingInfo {
  const scale = 10 ** (peakDb / 20);
  const waveform = Array.from({ length: 120 }, (_, i) => {
    const speech = Math.abs(Math.sin(i * 0.37) * Math.sin(i * 0.11));
    return Math.round(Math.min(1, scale * (0.15 + speech * 0.85)) * 1000) / 1000;
  });
  return { durationMs: Math.round(durationMs), peakDb: round1(peakDb), meanDb: round1(peakDb - 16), waveform };
}
