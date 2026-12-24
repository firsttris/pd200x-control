import type { Level } from "@/lib/bindings";
import { formatNumber } from "@/lib/format";
import { cn, num } from "@/lib/utils";
import { m } from "@/paraglide/messages";

export const FLOOR = -60;
const SEGMENTS = 40;

/** dB of each segment, loudest first. */
function segments(count: number): number[] {
  return Array.from({ length: count }, (_, i) => -(i * -FLOOR) / count);
}

/** Where speech peaks belong. */
export const TARGET_MIN_DB = -12;
export const TARGET_MAX_DB = -6;

export const inTarget = (peakDb: number) => peakDb >= TARGET_MIN_DB && peakDb <= TARGET_MAX_DB;

/** Quiet, in the target zone, loud, about to clip. */
function color(db: number): string {
  if (db > -3) return "bg-danger";
  if (db > TARGET_MAX_DB) return "bg-warning";
  if (db > TARGET_MIN_DB) return "bg-success";
  return "bg-accent";
}

/**
 * A segment meter in dBFS with the peak as a lit segment. Vertical (loud at the
 * top) or horizontal (loud at the right).
 */
export function LevelMeter({
  level,
  orientation = "vertical",
  count = SEGMENTS,
  className,
  label = m.basics_level(),
}: {
  level: Level;
  orientation?: "vertical" | "horizontal";
  count?: number;
  className?: string;
  label?: string;
}) {
  const current = num(level.currentDb, FLOOR);
  const peak = num(level.peakDb, FLOOR);
  const step = -FLOOR / count;
  const list = segments(count);
  const ordered = orientation === "vertical" ? list : [...list].reverse();
  return (
    // biome-ignore lint/a11y/useSemanticElements: <meter> cannot draw segments with a separate peak
    <div
      role="meter"
      aria-label={label}
      aria-valuemin={FLOOR}
      aria-valuemax={0}
      aria-valuenow={Math.round(current)}
      aria-valuetext={`${Math.round(current)} dB`}
      className={cn("flex gap-[2px]", orientation === "vertical" ? "flex-col" : "flex-row", className)}
    >
      {ordered.map((db) => {
        const lit = db <= current || (peak > FLOOR && Math.abs(db - peak) < step / 2 + 0.01);
        return (
          <div
            key={db}
            className={cn("flex-1 rounded-[2px] transition-opacity duration-75", color(db), !lit && "opacity-15")}
          />
        );
      })}
    </div>
  );
}

const SCALE = [0, -6, -12, -18, -24, -36, -48, -60];

/** How far `db` is from 0 dB on the meter, as a CSS percentage. */
export const fromTop = (db: number) => `${(db / FLOOR) * 100}%`;

/** The numbers beside the meter, each where the meter reaches that level, and the target zone. */
export function MeterScale({ orientation = "vertical" }: { orientation?: "vertical" | "horizontal" }) {
  const vertical = orientation === "vertical";
  const zone = fromTop(TARGET_MIN_DB - TARGET_MAX_DB);
  return (
    <div className={cn("relative font-mono text-[11px] text-muted-foreground", vertical ? "my-[5px] w-10" : "h-7")}>
      <div
        data-testid="target-zone"
        className="absolute rounded-full bg-success"
        style={
          vertical
            ? { top: fromTop(TARGET_MAX_DB), height: zone, right: 0, width: 3 }
            : { right: fromTop(TARGET_MAX_DB), width: zone, top: 0, height: 3 }
        }
      />
      {SCALE.map((db) => (
        <span
          key={db}
          className={cn(
            "absolute",
            vertical ? "right-2 -translate-y-1/2" : "top-1.5",
            !vertical && db !== 0 && db !== FLOOR && "translate-x-1/2",
          )}
          style={vertical ? { top: fromTop(db) } : db === FLOOR ? { left: 0 } : { right: fromTop(db) }}
        >
          {formatNumber(db)}
        </span>
      ))}
    </div>
  );
}
