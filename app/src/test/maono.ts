/** EQ files in the format of MAONO Link, for the import. */
const point = (frequence: number, Gain: number, type: number) =>
  JSON.stringify({ Gain, Q: 1.2, blnBypass: false, frequence, type });

const curve = (bands: number) =>
  JSON.stringify({
    HPF: point(56.23, -1, 4),
    LPF: point(10919.7, -1, 3),
    blnBypass: false,
    map_points: Array.from({ length: bands }, () => point(120, 5, 2)),
  });

export const maonoCfg = (name: string, bands = 1) =>
  JSON.stringify({ InfoName: name, curve_contains: curve(bands), device_name: "PD200XW" });

export function maonoEqu(): string {
  const key = "Leventure233";
  return btoa(
    Array.from(curve(1), (c, i) => String.fromCharCode(c.charCodeAt(0) ^ key.charCodeAt(i % key.length))).join(""),
  );
}
