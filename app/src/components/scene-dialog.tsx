import { Check, Layers, Save, Trash2 } from "lucide-react";
import { useState } from "react";
import { Button } from "@/components/ui/button";
import { Dialog, DialogContent, DialogDescription, DialogTitle, DialogTrigger } from "@/components/ui/dialog";
import { Input } from "@/components/ui/input";
import { PRESETS, type Scene } from "@/lib/bindings";
import { dbToPercent } from "@/lib/format";
import { useApplyScene, useDeleteScene, useSaveScene, useSnapshot } from "@/lib/queries";
import { cn } from "@/lib/utils";
import { m } from "@/paraglide/messages";
import { presetName } from "./profile-tile";

/** What a scene holds, in one line. */
function useSummary() {
  const { data } = useSnapshot();
  return (scene: Scene) => {
    const source = scene.tone?.source;
    const own = data?.settings.profiles?.find((p) => p.id === source)?.name;
    // The profile the EQ came from may be gone by now.
    const preset = PRESETS.some((p) => p.id === source) && source ? presetName(source) : m.sound_custom();
    return [
      `Gain ${scene.gain}`,
      scene.boostDb != null && `${dbToPercent(scene.boostDb)} %`,
      scene.tone && (own ?? preset),
    ]
      .filter(Boolean)
      .join(" · ");
  };
}

/** The scenes: switch to one, save what is set now, delete. */
export function SceneDialog() {
  const { data } = useSnapshot();
  const [open, setOpen] = useState(false);
  const [name, setName] = useState("");
  const save = useSaveScene();
  const apply = useApplyScene();
  const del = useDeleteScene();
  const summary = useSummary();
  if (!data?.live) return null;
  const scenes = data.settings.scenes ?? [];
  const active = scenes.find((s) => s.id === data.scene);
  const taken = scenes.some((s) => s.name.toLowerCase() === name.trim().toLowerCase());
  return (
    <Dialog open={open} onOpenChange={setOpen}>
      <DialogTrigger asChild>
        <Button size="sm" variant="outline">
          <Layers aria-hidden />
          <span className="max-w-40 truncate max-md:sr-only">{active?.name ?? m.scene_title()}</span>
        </Button>
      </DialogTrigger>
      <DialogContent>
        <DialogTitle>{m.scene_title()}</DialogTitle>
        <DialogDescription>{m.scene_text()}</DialogDescription>
        {scenes.length > 0 && (
          <ul className="flex max-h-72 flex-col gap-1.5 overflow-auto">
            {scenes.map((scene, index) => (
              <li key={scene.id} className="flex items-center gap-1.5">
                <button
                  type="button"
                  aria-pressed={scene === active}
                  aria-label={scene.name}
                  className={cn(
                    "flex min-w-0 flex-1 items-center gap-2.5 rounded-xl border p-2.5 text-left hover:bg-muted",
                    scene === active && "border-accent bg-accent-soft",
                  )}
                  onClick={() => {
                    apply.mutate({ id: scene.id, name: scene.name });
                    setOpen(false);
                  }}
                >
                  <Check className={cn("size-4 shrink-0 text-accent", scene !== active && "invisible")} aria-hidden />
                  <span className="min-w-0">
                    <span className="block truncate font-medium">{scene.name}</span>
                    <span className="block truncate text-xs text-muted-foreground">{summary(scene)}</span>
                  </span>
                </button>
                <Button
                  variant="ghost"
                  size="icon"
                  aria-label={m.scene_delete({ name: scene.name })}
                  onClick={() => del.mutate({ scene, index })}
                >
                  <Trash2 aria-hidden />
                </Button>
              </li>
            ))}
          </ul>
        )}
        <form
          className="flex flex-col gap-1.5"
          onSubmit={(e) => {
            e.preventDefault();
            if (!name.trim()) return;
            save.mutate(name.trim());
            setName("");
          }}
        >
          <label htmlFor="scene-name" className="font-medium">
            {m.scene_save_label()}
          </label>
          <div className="flex gap-2">
            <Input
              id="scene-name"
              value={name}
              placeholder={m.scene_placeholder()}
              onChange={(e) => setName(e.target.value)}
            />
            <Button type="submit" disabled={!name.trim()}>
              <Save aria-hidden />
              {taken ? m.scene_replace() : m.common_save()}
            </Button>
          </div>
        </form>
      </DialogContent>
    </Dialog>
  );
}
