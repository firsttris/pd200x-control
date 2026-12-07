import { Info } from "lucide-react";
import { cn } from "@/lib/utils";
import { m } from "@/paraglide/messages";

/** Says that a control is off because the plugged-in model's register for it is not known yet. */
export function UnsupportedNote({ model, className }: { model: string; className?: string }) {
  return (
    <p className={cn("flex items-center gap-1.5 text-xs text-muted-foreground", className)}>
      <Info className="size-3.5 shrink-0" aria-hidden />
      {m.unsupported_note({ model })}
    </p>
  );
}
