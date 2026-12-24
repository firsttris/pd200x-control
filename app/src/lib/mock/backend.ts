/**
 * In-memory implementation of every Tauri command, used when the frontend
 * runs in a plain browser (`bun run dev:mock`), in unit tests and in the
 * Playwright tests. It behaves like src-tauri/src/hub with a simulated
 * microphone, so every screen can be used without hardware.
 */
import {
  type Change,
  type CmdError,
  DEFAULT_TONE,
  type EqBand,
  type Level,
  MAX_BOOST_DB,
  MAX_RECORDING_SECONDS,
  PRESETS,
  type Profile,
  type RecordingStatus,
  type Scene,
  type Slot,
  type Snapshot,
  type Tone,
} from "../bindings";
import { ALL_FEATURES, featureOf } from "../features";
import { toneOf, withChange } from "../snapshot";
import { parseMaonoPreset } from "./maono-preset";
import { activeScene, captureScene, detect, fakeRecording, outOfRange, propose, round1, uniqueId } from "./rules";

type Args = Record<string, unknown>;

export interface MockState {
  snapshot: Snapshot;
  /** `null` = the microphone is plugged in; else the error kind. */
  problem: string | null;
  /** Peak of the simulated voice in dB, before the software boost. */
  voiceDb: number;
  /** Delay of every command in ms. */
  latency: number;
  /** Every command with its arguments, oldest first. */
  calls: { cmd: string; args: Args }[];
  /** The test recordings; `startedAt` is a Date.now() value. */
  recording: Omit<RecordingStatus, "elapsedMs"> & { startedAt: number };
}

function fail(kind: string, message = kind): never {
  throw { kind, message } satisfies CmdError;
}

export function initialState(): MockState {
  return {
    snapshot: {
      live: { mute: false, gain: 100, monitor: true, headphone: 41, noiseCancellation: false, ncStrength: 21 },
      device: { model: "PD200X", features: { ...ALL_FEATURES } },
      problem: null,
      boostDb: 0,
      sourceFailed: false,
      sourceMuted: false,
      protected: false,
      sandboxed: false,
      autostart: false,
      muteCommand: "/usr/bin/pd200x-control --toggle-mute",
      // As a microphone reports it: flat EQ, cyan ring
      tone: { ...(structuredClone(DEFAULT_TONE) as unknown as Tone), source: "flat" },
      lighting: { enabled: true, brightness: 70, color: "cyan", linkage: false },
      scene: null,
      settings: { tone: null, lighting: null, profiles: [], scenes: [], restoreOnConnect: false, boostDb: 10 },
    },
    problem: null,
    voiceDb: -21.5,
    latency: 30,
    calls: [],
    recording: { state: "idle", slot: null, startedAt: 0, a: null, b: null },
  };
}

export function createMockBackend(state: MockState = initialState()) {
  const settings = () => state.snapshot.settings;
  const needDevice = () => {
    if (state.problem) fail(state.problem);
  };

  /** The system volume moves the level, like `Level::with_volume` in the core. */
  const withVolume = (db: number) => {
    const { boostDb, sourceMuted } = state.snapshot;
    return sourceMuted ? -60 : round1(Math.min(0, Math.max(-60, db + (boostDb ?? 0))));
  };

  /** A voice that rises and falls, about −30 dB average with peaks at `voiceDb`. */
  const level = (): Level => {
    if (state.problem || state.snapshot.live?.mute) return { currentDb: -60, peakDb: -60, clipping: false };
    const t = Date.now() / 1000;
    const swing = (Math.sin(t * 5.1) + Math.sin(t * 2.3) * 0.6 + 1.6) / 3.2;
    const current = Math.max(-60, state.voiceDb - 14 + swing * 14);
    const peakDb = withVolume(state.voiceDb);
    return { currentDb: withVolume(current), peakDb, clipping: peakDb >= -1 };
  };

  const knowsEq = (id: string | null | undefined) =>
    PRESETS.some((p) => p.id === id) || !!settings().profiles?.some((p) => p.id === id);

  const handlers: Record<string, (args: Args) => unknown> = {
    snapshot: () => {
      const s = structuredClone(state.snapshot);
      s.scene = s.live && !state.problem ? activeScene(s.settings.scenes, captureScene(s, s.live)) : null;
      return state.problem ? { ...s, live: null, device: null, tone: null, lighting: null, problem: state.problem } : s;
    },
    level,
    apply_change: ({ change }) => {
      needDevice();
      const device = state.snapshot.device;
      if (device && !device.features[featureOf(change as Change)]) fail("unsupported");
      const bad = outOfRange(change as Change);
      if (bad) fail("invalidValue", bad);
      state.snapshot = withChange(state.snapshot, change as Change);
      return null;
    },
    apply_eq: ({ id }) => {
      needDevice();
      if (state.snapshot.device && !state.snapshot.device.features.eq) fail("unsupported");
      const eq: EqBand[] | undefined =
        (PRESETS.find((p) => p.id === id)?.eq as unknown as EqBand[] | undefined) ??
        settings().profiles?.find((p) => p.id === id)?.eq;
      if (!eq) fail("invalidValue", `profile ${id}`);
      const tone = { ...toneOf(state.snapshot), source: id as string, eq: structuredClone(eq) };
      settings().tone = tone;
      state.snapshot.tone = structuredClone(tone);
      return null;
    },
    save_profile: ({ name }) => {
      const trimmed = String(name).trim();
      if (!trimmed) fail("invalidValue", "empty name");
      const profiles = settings().profiles ?? [];
      settings().profiles = profiles;
      const tone = toneOf(state.snapshot);
      const profile: Profile = { id: uniqueId(trimmed, profiles), name: trimmed, eq: tone.eq };
      profiles.push(profile);
      settings().tone = { ...tone, source: profile.id };
      if (state.snapshot.tone) state.snapshot.tone.source = profile.id;
      return profile;
    },
    import_profile: ({ text, fallbackName }) => {
      const preset = parseMaonoPreset(String(text));
      if ("problem" in preset) fail(preset.problem);
      const profiles = settings().profiles ?? [];
      const name = preset.name || String(fallbackName).trim() || "MAONO";
      const profile: Profile = { id: uniqueId(name, profiles), name, eq: preset.eq };
      settings().profiles = [...profiles, profile];
      return profile;
    },
    // As if a place was picked in the dialog.
    export_profile: ({ id }) => {
      if (!settings().profiles?.some((p) => p.id === id)) fail("invalidValue", `profile ${id}`);
      return true;
    },
    rename_profile: ({ id, name }) => {
      const p = settings().profiles?.find((p) => p.id === id);
      if (!p || !String(name).trim()) fail("invalidValue", `profile ${id}`);
      p.name = String(name).trim();
      return null;
    },
    delete_profile: ({ id }) => {
      settings().profiles = (settings().profiles ?? []).filter((p) => p.id !== id);
      for (const tone of [settings().tone, state.snapshot.tone]) {
        if (tone && tone.source === id) tone.source = null;
      }
      if (state.snapshot.tone) state.snapshot.tone.source ??= detect(state.snapshot.tone.eq, settings().profiles);
      return null;
    },
    restore_profile: ({ profile, index }) => {
      const p = structuredClone(profile) as Profile;
      const profiles = settings().profiles ?? [];
      if (profiles.some((q) => q.id === p.id)) fail("invalidValue", `profile ${p.id}`);
      settings().profiles = [...profiles.slice(0, Number(index)), p, ...profiles.slice(Number(index))];
      if (state.snapshot.tone) state.snapshot.tone.source ??= detect(state.snapshot.tone.eq, settings().profiles);
      return null;
    },
    save_scene: ({ name }) => {
      needDevice();
      const trimmed = String(name).trim();
      const live = state.snapshot.live;
      if (!trimmed || !live) fail("invalidValue", "empty name");
      const scenes = settings().scenes ?? [];
      const old = scenes.find((s) => s.name.toLowerCase() === trimmed.toLowerCase());
      const scene: Scene = {
        ...captureScene(state.snapshot, live, trimmed),
        id: old?.id ?? uniqueId(trimmed, scenes),
      };
      settings().scenes = old ? scenes.map((s) => (s === old ? scene : s)) : [...scenes, scene];
      return scene;
    },
    apply_scene: ({ id }) => {
      const scene = settings().scenes?.find((s) => s.id === id);
      if (!scene) fail("invalidValue", `scene ${id}`);
      needDevice();
      const s = state.snapshot;
      const { gain, noiseCancellation, ncStrength, boostDb } = scene;
      if (s.live) Object.assign(s.live, { gain, noiseCancellation, ncStrength });
      if (scene.tone) {
        const known = knowsEq(scene.tone.source);
        const tone = { ...scene.tone, source: known ? scene.tone.source : detect(scene.tone.eq, settings().profiles) };
        s.tone = structuredClone(tone);
        settings().tone = structuredClone(tone);
      }
      if (scene.lighting) {
        s.lighting = { ...scene.lighting };
        settings().lighting = { ...scene.lighting };
      }
      return boostDb != null && s.boostDb !== null ? handlers.set_boost({ db: boostDb }) : null;
    },
    delete_scene: ({ id }) => {
      settings().scenes = (settings().scenes ?? []).filter((s) => s.id !== id);
      return null;
    },
    restore_scene: ({ scene, index }) => {
      const back = structuredClone(scene) as Scene;
      const scenes = settings().scenes ?? [];
      if (scenes.some((s) => s.id === back.id)) fail("invalidValue", `scene ${back.id}`);
      settings().scenes = [...scenes.slice(0, Number(index)), back, ...scenes.slice(Number(index))];
      return null;
    },
    set_boost: ({ db }) => {
      const v = Number(db);
      if (!(v >= -120 && v <= MAX_BOOST_DB)) fail("invalidValue", "boost");
      state.snapshot.boostDb = v;
      if (v > 0) settings().boostDb = v;
      return null;
    },
    set_source_muted: ({ muted }) => {
      state.snapshot.sourceMuted = Boolean(muted);
      return null;
    },
    calibrate: () => {
      needDevice();
      const live = state.snapshot.live;
      if (!live || state.voiceDb < -50) fail("noVoice");
      return propose(state.voiceDb, live.gain, state.snapshot.boostDb ?? 0);
    },
    apply_calibration: ({ gain, boostDb }) => {
      needDevice();
      state.snapshot = withChange(state.snapshot, { kind: "gain", value: Number(gain) });
      state.snapshot.boostDb = Number(boostDb);
      if (Number(boostDb) > 0) settings().boostDb = Number(boostDb);
      return null;
    },
    start_recording: ({ slot }) => {
      needDevice();
      handlers.stop_recording({});
      const r = state.recording;
      state.recording = { ...r, [slot as Slot]: null, state: "recording", slot: slot as Slot, startedAt: Date.now() };
      return null;
    },
    stop_recording: () => {
      const r = state.recording;
      if (r.state === "recording" && r.slot) {
        const ms = Math.max(300, Date.now() - r.startedAt);
        r[r.slot] = fakeRecording(ms, state.voiceDb + (state.snapshot.boostDb ?? 0));
      }
      state.recording = { ...r, state: "idle", slot: null };
      return handlers.recording_status({});
    },
    play_recording: ({ slot }) => {
      handlers.stop_recording({});
      if (!state.recording[slot as Slot]) fail("invalidValue", "no recording");
      state.recording = { ...state.recording, state: "playing", slot: slot as Slot, startedAt: Date.now() };
      return null;
    },
    recording_status: (): RecordingStatus => {
      const { state: now, slot, startedAt } = state.recording;
      const elapsed = Date.now() - startedAt;
      const length =
        now === "recording" ? MAX_RECORDING_SECONDS * 1000 : ((slot && state.recording[slot]?.durationMs) ?? 0);
      if (now !== "idle" && elapsed >= length) handlers.stop_recording({});
      const r = state.recording;
      return { state: r.state, slot: r.slot, elapsedMs: r.state === "idle" ? 0 : elapsed, a: r.a, b: r.b };
    },
    set_protected: ({ on }) => {
      state.snapshot.protected = Boolean(on);
      return null;
    },
    set_autostart: ({ on }) => {
      if (state.snapshot.autostart === null) fail("other", "no autostart from here");
      state.snapshot.autostart = Boolean(on);
      return null;
    },
    set_restore_on_connect: ({ on }) => {
      settings().restoreOnConnect = Boolean(on);
      return null;
    },
  };

  async function invoke(cmd: string, args: Args): Promise<unknown> {
    state.calls.push({ cmd, args });
    const handler = handlers[cmd];
    if (!handler) fail("other", `unknown command ${cmd}`);
    // The calibration listens for its seconds, like the real one.
    const delay = cmd === "calibrate" ? Number(args.seconds) * 1000 : cmd === "level" ? 0 : state.latency;
    if (state.latency > 0 && delay > 0) await new Promise((r) => setTimeout(r, delay));
    return handler(args);
  }

  return { state, invoke };
}

export type MockBackend = ReturnType<typeof createMockBackend>;
