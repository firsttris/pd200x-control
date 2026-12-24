import { useState } from "react";
import { Input } from "@/components/ui/input";
import { Switch } from "@/components/ui/switch";
import type { EqBand, FilterType } from "@/lib/bindings";
import { HPF_INDEX, LPF_INDEX } from "@/lib/eq";
import { formatNumber } from "@/lib/format";
import { clamp, num } from "@/lib/utils";
import { m } from "@/paraglide/messages";

const TYPES: { id: FilterType; label: () => string }[] = [
  { id: "peaking", label: m.eq_type_peaking },
  { id: "lowShelf", label: m.eq_type_lowShelf },
  { id: "highShelf", label: m.eq_type_highShelf },
];

function NumberField({
  id,
  label,
  value,
  step,
  min,
  max,
  disabled,
  onCommit,
}: {
  id: string;
  label: string;
  value: number;
  step: number;
  min: number;
  max: number;
  disabled?: boolean;
  onCommit: (v: number) => void;
}) {
  const [text, setText] = useState<string | null>(null);
  const commit = () => {
    if (text === null) return;
    const v = Number(text.replace(",", "."));
    if (Number.isFinite(v)) onCommit(clamp(v, min, max));
    setText(null);
  };
  return (
    <div className="flex flex-col gap-1">
      <label htmlFor={id} className="text-xs text-muted-foreground">
        {label}
      </label>
      <Input
        id={id}
        inputMode="decimal"
        disabled={disabled}
        value={text ?? formatNumber(value, step < 1 ? (step < 0.1 ? 2 : 1) : 0)}
        onChange={(e) => setText(e.target.value)}
        onBlur={commit}
        onKeyDown={(e) => e.key === "Enter" && commit()}
        className="font-mono"
      />
    </div>
  );
}

/** The selected band in exact values. */
export function BandEditor({
  index,
  band,
  disabled,
  onChange,
}: {
  index: number;
  band: EqBand;
  disabled: boolean;
  onChange: (band: EqBand) => void;
}) {
  const pass = index === HPF_INDEX || index === LPF_INDEX;
  const name = index === HPF_INDEX ? m.eq_hpf() : index === LPF_INDEX ? m.eq_lpf() : m.eq_band({ band: index + 1 });
  return (
    <div className="grid items-end gap-3 rounded-xl border bg-card-inset p-3 sm:grid-cols-[auto_1fr_1fr_1fr_1fr]">
      <div className="flex items-center gap-2.5 pb-2">
        <Switch
          id="band-on"
          checked={band.enabled}
          disabled={disabled}
          onCheckedChange={(on) => onChange({ ...band, enabled: on })}
        />
        <label htmlFor="band-on" className="font-semibold whitespace-nowrap">
          {name}
        </label>
      </div>
      <div className="flex flex-col gap-1">
        <label htmlFor="band-type" className="text-xs text-muted-foreground">
          {m.eq_type()}
        </label>
        {pass ? (
          <span id="band-type" className="flex h-9 items-center text-muted-foreground">
            {index === HPF_INDEX ? m.eq_type_highPass() : m.eq_type_lowPass()}
          </span>
        ) : (
          <select
            id="band-type"
            disabled={disabled}
            value={band.filter}
            onChange={(e) => onChange({ ...band, filter: e.target.value as FilterType })}
            className="h-9 rounded-lg border border-input bg-card px-2"
          >
            {TYPES.map((t) => (
              <option key={t.id} value={t.id}>
                {t.label()}
              </option>
            ))}
          </select>
        )}
      </div>
      <NumberField
        id="band-freq"
        label={m.eq_frequency()}
        value={band.frequency}
        step={1}
        min={20}
        max={22000}
        disabled={disabled}
        onCommit={(v) => onChange({ ...band, frequency: Math.round(v) })}
      />
      <NumberField
        id="band-gain"
        label={m.eq_gain()}
        value={num(band.gainDb)}
        step={0.5}
        min={-12}
        max={12}
        disabled={disabled || pass}
        onCommit={(v) => onChange({ ...band, gainDb: v })}
      />
      <NumberField
        id="band-q"
        label={m.eq_q()}
        value={num(band.q, 1)}
        step={0.01}
        min={0.1}
        max={10}
        disabled={disabled || pass}
        onCommit={(v) => onChange({ ...band, q: v })}
      />
    </div>
  );
}
