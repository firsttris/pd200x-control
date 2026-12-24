import { MicOff, PlugZap, ShieldAlert } from "lucide-react";
import { Button } from "@/components/ui/button";
import { m } from "@/paraglide/messages";

const UDEV = `curl -LO https://raw.githubusercontent.com/firsttris/pd200x-control/main/packaging/70-pd200x.rules
sudo cp 70-pd200x.rules /etc/udev/rules.d/
sudo udevadm control --reload-rules && sudo udevadm trigger`;

/** Why the controls are off: no microphone, or no permission to open it. */
export function ConnectionBanner({ problem }: { problem: string }) {
  if (problem === "permissionDenied") {
    return (
      <div role="alert" className="flex gap-3 rounded-2xl border border-warning/40 bg-warning/10 p-4">
        <ShieldAlert className="mt-0.5 size-5 shrink-0 text-warning" aria-hidden />
        <div className="flex min-w-0 flex-col gap-2">
          <p className="font-semibold">{m.banner_permission_title()}</p>
          <p className="text-muted-foreground">{m.banner_permission_text()}</p>
          <pre className="overflow-x-auto rounded-lg bg-card-inset p-3 font-mono text-xs">{UDEV}</pre>
        </div>
      </div>
    );
  }
  return (
    <div role="alert" className="flex items-center gap-3 rounded-2xl border bg-card p-4">
      <PlugZap className="size-5 shrink-0 text-muted-foreground" aria-hidden />
      <div>
        <p className="font-semibold">{m.banner_notFound_title()}</p>
        <p className="text-muted-foreground">{m.banner_notFound_text()}</p>
      </div>
    </div>
  );
}

/** The input is muted in the desktop's sound settings: apps hear nothing, the microphone looks fine. */
export function SourceMutedBanner({ onUnmute }: { onUnmute: () => void }) {
  return (
    <div
      role="alert"
      className="flex flex-wrap items-center gap-3 rounded-2xl border border-warning/40 bg-warning/10 p-4"
    >
      <MicOff className="size-5 shrink-0 text-warning" aria-hidden />
      <div className="min-w-56 flex-1">
        <p className="font-semibold">{m.source_muted_title()}</p>
        <p className="text-muted-foreground">{m.source_muted_text()}</p>
      </div>
      <Button variant="outline" onClick={onUnmute}>
        {m.source_unmute()}
      </Button>
    </div>
  );
}

/** PipeWire's capture node failed: another program holds the microphone (#40). */
export function SourceFailedBanner() {
  return (
    <div role="alert" className="flex gap-3 rounded-2xl border border-warning/40 bg-warning/10 p-4">
      <MicOff className="mt-0.5 size-5 shrink-0 text-warning" aria-hidden />
      <div className="flex min-w-0 flex-col gap-1">
        <p className="font-semibold">{m.source_failed_title()}</p>
        <p className="text-muted-foreground">{m.source_failed_text()}</p>
      </div>
    </div>
  );
}
