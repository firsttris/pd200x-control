/** Reads MAONO Link's `.cfg` and `.equ` files with the same rules as `maono_preset.rs` in the core. */
import type { EqBand, FilterType } from "../bindings";
import { HPF_INDEX } from "../eq";
import { clamp } from "../utils";

const EQU_KEY = "Leventure233";
const FILTERS: FilterType[] = ["peaking", "lowShelf", "highShelf"];
const UNUSED: EqBand = { enabled: false, filter: "peaking", frequency: 1000, gainDb: 0, q: 1 };

export type PresetProblem = { problem: "presetFormat" | "presetTooManyBands" };

interface Point {
  Gain: number;
  Q: number;
  blnBypass: boolean;
  frequence: number;
  type: number;
}

function decodeEqu(text: string): string {
  return Array.from(atob(text), (c, i) =>
    String.fromCharCode(c.charCodeAt(0) ^ EQU_KEY.charCodeAt(i % EQU_KEY.length)),
  ).join("");
}

function band(json: string, pass?: FilterType): EqBand {
  const p = JSON.parse(json) as Point;
  const filter = pass ?? FILTERS[p.type];
  if (!filter) throw new Error(`filter type ${p.type}`);
  return {
    enabled: !p.blnBypass,
    filter,
    frequency: clamp(Math.round(p.frequence), 20, 22000),
    gainDb: pass ? 0 : Math.round(clamp(p.Gain, -12, 12) * 10) / 10,
    q: Math.round(clamp(p.Q, 0.1, 10) * 100) / 100,
  };
}

export function parseMaonoPreset(text: string): { name: string; eq: EqBand[] } | PresetProblem {
  try {
    const body = text.trim();
    const file = JSON.parse(body.startsWith("{") ? body : decodeEqu(body));
    const curve = file.curve_contains ? JSON.parse(file.curve_contains) : file;
    let bands = (curve.map_points as string[]).map((p) => band(p));
    const passes = [band(curve.HPF, "highPass"), band(curve.LPF, "lowPass")];
    if (bands.length > HPF_INDEX) bands = bands.filter((b) => b.enabled && b.gainDb !== 0);
    if (bands.length > HPF_INDEX) return { problem: "presetTooManyBands" };
    while (bands.length < HPF_INDEX) bands.push({ ...UNUSED });
    const eq = [...bands, ...passes].map((b) => ({ ...b, enabled: b.enabled && !curve.blnBypass }));
    return { name: (file.InfoName?.trim() || curve.curve_name || "").trim(), eq };
  } catch {
    return { problem: "presetFormat" };
  }
}
