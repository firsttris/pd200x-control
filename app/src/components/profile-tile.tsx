import { FileUp, Pencil, Trash2 } from "lucide-react";
import { MiniCurve } from "@/components/eq-graph";
import { ProfileDialog } from "@/components/profile-dialog";
import type { EqBand, Profile } from "@/lib/bindings";
import { useApplyEq, useDeleteProfile, useExportProfile } from "@/lib/queries";
import { cn } from "@/lib/utils";
import { m } from "@/paraglide/messages";

export function presetName(id: string): string {
  const names: Record<string, () => string> = {
    flat: m.preset_flat,
    low_cut: m.preset_low_cut,
    mid_boost: m.preset_mid_boost,
    low_cut_mid_boost: m.preset_low_cut_mid_boost,
    bright: m.preset_bright,
    natural: m.preset_natural,
    classic: m.preset_classic,
    deep: m.preset_deep,
  };
  return names[id]?.() ?? id;
}

export function Tile({
  name,
  bands,
  active,
  own,
  disabled,
  onPick,
}: {
  name: string;
  bands: EqBand[];
  active: boolean;
  own?: boolean;
  disabled: boolean;
  onPick: () => void;
}) {
  return (
    <button
      type="button"
      aria-pressed={active}
      disabled={disabled}
      onClick={onPick}
      className={cn(
        "flex w-full flex-col gap-1.5 rounded-xl border p-2 text-left disabled:opacity-60",
        active ? "border-accent bg-accent-soft text-accent" : "bg-card text-muted-foreground hover:text-foreground",
        own && !active && "text-warning",
      )}
    >
      <MiniCurve bands={bands} />
      <span className="truncate text-xs font-medium text-foreground">{name}</span>
    </button>
  );
}

export function ProfileTile({
  profile,
  index,
  active,
  disabled,
}: {
  profile: Profile;
  /** Its place in the list, where taking back a deletion puts it again. */
  index: number;
  active: boolean;
  disabled: boolean;
}) {
  const applyEq = useApplyEq();
  const del = useDeleteProfile();
  const save = useExportProfile();
  return (
    <div className="relative">
      <Tile
        name={profile.name}
        bands={profile.eq}
        active={active}
        own
        disabled={disabled}
        onPick={() => applyEq.mutate(profile.id)}
      />
      <div className="absolute top-1 right-1 flex gap-0.5 text-muted-foreground">
        <button
          type="button"
          aria-label={m.sound_profile_export({ name: profile.name })}
          className="rounded-md bg-card/90 p-1 hover:bg-muted hover:text-foreground"
          onClick={() => save.mutate(profile)}
        >
          <FileUp className="size-3.5" aria-hidden />
        </button>
        <ProfileDialog
          rename={profile}
          trigger={
            <button
              type="button"
              aria-label={m.sound_profile_rename({ name: profile.name })}
              className="rounded-md bg-card/90 p-1 hover:bg-muted hover:text-foreground"
            >
              <Pencil className="size-3.5" aria-hidden />
            </button>
          }
        />
        <button
          type="button"
          aria-label={m.sound_profile_delete({ name: profile.name })}
          className="rounded-md bg-card/90 p-1 hover:bg-muted hover:text-danger"
          onClick={() => del.mutate({ profile, index })}
        >
          <Trash2 className="size-3.5" aria-hidden />
        </button>
      </div>
    </div>
  );
}
