import { describe, expect, it, vi } from "vitest";
import { maonoCfg, maonoEqu } from "@/test/maono";
import { PD300X_FEATURES } from "../features";
import { createMockBackend } from "./backend";
import { propose, uniqueId } from "./rules";

const backend = () => createMockBackend();

describe("mock backend", () => {
  it("refuses what the plugged-in model does not know, like the hub", async () => {
    const b = backend();
    b.state.latency = 0;
    b.state.snapshot.device = { model: "PD300X", features: { ...PD300X_FEATURES } };
    await b.invoke("apply_change", { change: { kind: "gain", value: 50 } });
    await expect(b.invoke("apply_change", { change: { kind: "monitor", value: true } })).rejects.toMatchObject({
      kind: "unsupported",
    });
    await expect(b.invoke("apply_eq", { id: "natural" })).rejects.toMatchObject({ kind: "unsupported" });
    b.state.problem = "notFound";
    expect(((await b.invoke("snapshot", {})) as { device: unknown }).device).toBeNull();
  });

  it("applies changes and reports them in the snapshot", async () => {
    const b = backend();
    b.state.latency = 0;
    await b.invoke("apply_change", { change: { kind: "gain", value: 50 } });
    const s = (await b.invoke("snapshot", {})) as { live: { gain: number } };
    expect(s.live.gain).toBe(50);
  });

  it("presets and own profiles", async () => {
    const b = backend();
    b.state.latency = 0;
    await b.invoke("apply_eq", { id: "natural" });
    expect(b.state.snapshot.settings.tone?.source).toBe("natural");
    const p = (await b.invoke("save_profile", { name: "Podcast" })) as { id: string };
    expect(p.id).toBe("podcast");
    expect(b.state.snapshot.settings.tone?.source).toBe("podcast");
    await b.invoke("rename_profile", { id: "podcast", name: "Talk" });
    expect(b.state.snapshot.settings.profiles?.[0].name).toBe("Talk");
    await b.invoke("delete_profile", { id: "podcast" });
    expect(b.state.snapshot.settings.profiles).toHaveLength(0);
    expect(b.state.snapshot.settings.tone?.source).toBeNull();
    await expect(b.invoke("apply_eq", { id: "nope" })).rejects.toMatchObject({ kind: "invalidValue" });
  });

  it("imports MAONO Link files as own profiles", async () => {
    const b = backend();
    b.state.latency = 0;
    const p = await b.invoke("import_profile", { text: maonoCfg("Podcast"), fallbackName: "file" });
    expect(p).toMatchObject({ id: "podcast", name: "Podcast" });
    const eq = (p as { eq: unknown[] }).eq;
    expect(eq).toHaveLength(7);
    expect(eq[0]).toEqual({ enabled: true, filter: "highShelf", frequency: 120, gainDb: 5, q: 1.2 });
    expect(eq[1]).toMatchObject({ enabled: false });
    expect(eq[5]).toMatchObject({ enabled: true, filter: "highPass", frequency: 56, gainDb: 0 });
    expect(b.state.snapshot.settings.tone).toBeNull();

    const equ = await b.invoke("import_profile", { text: maonoEqu(), fallbackName: "Warm" });
    expect(equ).toMatchObject({ id: "warm", name: "Warm" });
    await expect(b.invoke("import_profile", { text: maonoCfg("X", 6), fallbackName: "" })).rejects.toMatchObject({
      kind: "presetTooManyBands",
    });
    await expect(b.invoke("import_profile", { text: "hello", fallbackName: "" })).rejects.toMatchObject({
      kind: "presetFormat",
    });
    expect(b.state.snapshot.settings.profiles).toHaveLength(2);
  });

  it("without a microphone, device commands fail and the snapshot says why", async () => {
    const b = backend();
    b.state.latency = 0;
    b.state.problem = "permissionDenied";
    await expect(b.invoke("apply_change", { change: { kind: "mute", value: true } })).rejects.toMatchObject({
      kind: "permissionDenied",
    });
    expect(await b.invoke("snapshot", {})).toMatchObject({ live: null, problem: "permissionDenied" });
    expect(await b.invoke("level", {})).toMatchObject({ peakDb: -60 });
  });

  it("boost and calibration", async () => {
    const b = backend();
    b.state.latency = 0;
    await b.invoke("set_boost", { db: 12 });
    expect(b.state.snapshot.settings.boostDb).toBe(12);
    await expect(b.invoke("set_boost", { db: 40 })).rejects.toMatchObject({ kind: "invalidValue" });
    await b.invoke("set_boost", { db: 0 });
    const p = await b.invoke("calibrate", { seconds: 5 });
    expect(p).toMatchObject({ gain: 100, boostDb: 12.5, expectedPeakDb: -9 });
    await b.invoke("apply_calibration", { gain: 90, boostDb: 3 });
    expect(b.state.snapshot.live?.gain).toBe(90);
    b.state.voiceDb = -58;
    await expect(b.invoke("calibrate", { seconds: 5 })).rejects.toMatchObject({ kind: "noVoice" });
  });

  it("unknown commands fail", async () => {
    await expect(backend().invoke("nope", {})).rejects.toMatchObject({ kind: "other" });
  });
});

describe("rules shared with the core", () => {
  it("propose matches calibrate.rs", () => {
    expect(propose(-25, 80, 0)).toMatchObject({ gain: 100, boostDb: 7.6 });
    expect(propose(-12, 100, 10)).toMatchObject({ gain: 100, boostDb: 3 });
    expect(propose(-2, 100, 2)).toMatchObject({ gain: 83, boostDb: 0 });
  });

  it("uniqueId matches hub.rs", () => {
    const p = (id: string) => ({ id, name: id, eq: [] });
    expect(uniqueId("Podcast (eigen)", [])).toBe("podcast-eigen");
    expect(uniqueId("Podcast", [p("podcast")])).toBe("podcast-2");
    expect(uniqueId("Natural", [])).toBe("profile-natural");
  });
});

describe("mock recording", () => {
  it("stops by itself at the time limit and after playback", async () => {
    // A fixed clock: on a slow runner a millisecond passes between the calls.
    vi.useFakeTimers({ now: new Date("2026-06-15T09:42:00Z"), toFake: ["Date"] });
    const b = createMockBackend();
    b.state.latency = 0;
    await expect(b.invoke("play_recording", { slot: "a" })).rejects.toMatchObject({ kind: "invalidValue" });
    await b.invoke("start_recording", { slot: "a" });
    b.state.recording.startedAt -= 31_000;
    expect(await b.invoke("recording_status", {})).toMatchObject({ state: "idle", a: { durationMs: 31_000 } });
    await b.invoke("play_recording", { slot: "a" });
    b.state.recording.startedAt -= 40_000;
    expect(await b.invoke("recording_status", {})).toMatchObject({ state: "idle" });
    vi.useRealTimers();
  });

  it("keeps two to compare; starting one ends the other", async () => {
    const b = backend();
    b.state.latency = 0;
    await b.invoke("start_recording", { slot: "a" });
    await b.invoke("start_recording", { slot: "b" });
    const status = await b.invoke("recording_status", {});
    expect(status).toMatchObject({ state: "recording", slot: "b", a: { durationMs: 300 }, b: null });
    await b.invoke("play_recording", { slot: "b" });
    expect(await b.invoke("recording_status", {})).toMatchObject({ state: "playing", slot: "b" });
  });
});
