import { Link, Outlet, useRouterState } from "@tanstack/react-router";
import { Mic, MicOff } from "lucide-react";
import { useState } from "react";
import { Button } from "@/components/ui/button";
import { Dialog, DialogContent, DialogDescription, DialogTitle } from "@/components/ui/dialog";
import { modelOf } from "@/lib/features";
import { useApply, useSnapshot, useUnmuteSource } from "@/lib/queries";
import { cn } from "@/lib/utils";
import { m } from "@/paraglide/messages";
import { AppMenu } from "./app-menu";
import { ConnectionBanner, SourceFailedBanner, SourceMutedBanner } from "./connection-banner";
import { SceneDialog } from "./scene-dialog";
import { ShortcutDialog } from "./shortcut-dialog";

const TABS = [
  { to: "/", label: () => m.nav_basics() },
  { to: "/sound", label: () => m.nav_sound() },
  { to: "/light", label: () => m.nav_light() },
] as const;

function DeviceChip() {
  const { data } = useSnapshot();
  const connected = !!data?.live;
  return (
    <div className="flex items-center gap-2 rounded-full border bg-card px-3 py-1.5 text-[13px] text-muted-foreground">
      <span className={cn("size-2 rounded-full", connected ? "bg-success" : "bg-danger")} aria-hidden />
      <span className="font-medium text-foreground">{modelOf(data)}</span>
      <span className="max-md:hidden">{connected ? m.device_connected() : m.device_disconnected()}</span>
    </div>
  );
}

/** Mute within reach on the pages without the level panel, which has the large button. */
function HeaderMute() {
  const { data } = useSnapshot();
  const apply = useApply();
  const onBasics = useRouterState({ select: (s) => s.location.pathname === "/" });
  if (onBasics || !data?.live) return null;
  const muted = data.live.mute;
  return (
    <Button
      size="sm"
      variant={muted ? "destructive" : "outline"}
      aria-pressed={muted}
      onClick={() => apply.mutate({ kind: "mute", value: !muted })}
    >
      {muted ? <MicOff aria-hidden /> : <Mic aria-hidden />}
      <span className="max-md:sr-only">{muted ? m.basics_muted() : m.basics_mute()}</span>
    </Button>
  );
}

export function AppShell() {
  const { data } = useSnapshot();
  const unmute = useUnmuteSource();
  const [about, setAbout] = useState(false);
  const [shortcut, setShortcut] = useState(false);
  return (
    <div className="flex h-full flex-col">
      <header className="flex flex-wrap items-center gap-x-4 gap-y-2 border-b px-5 py-2.5">
        <div className="flex items-center gap-2.5">
          <Mic className="size-[22px] text-accent" aria-hidden />
          <span className="text-[15px] font-semibold max-md:sr-only">pd200x-control</span>
        </div>
        <DeviceChip />
        <SceneDialog />
        <HeaderMute />
        <nav
          aria-label={m.nav_label()}
          className="ml-auto flex gap-1 rounded-[10px] border bg-card p-1 max-sm:order-last max-sm:ml-0 max-sm:w-full"
        >
          {TABS.map((t) => (
            <Link
              key={t.to}
              to={t.to}
              className="rounded-[7px] px-4 py-1.5 font-medium text-muted-foreground hover:text-foreground max-sm:flex-1 max-sm:text-center"
              activeProps={{ className: "bg-muted text-foreground", "aria-current": "page" }}
              activeOptions={{ exact: true }}
            >
              {t.label()}
            </Link>
          ))}
        </nav>
        <div className="max-sm:ml-auto">
          <AppMenu onAbout={() => setAbout(true)} onShortcut={() => setShortcut(true)} />
        </div>
      </header>
      {data?.problem && (
        <div className="px-5 pt-4 sm:px-7">
          <ConnectionBanner problem={data.problem} />
        </div>
      )}
      {!data?.problem && data?.sourceFailed && (
        <div className="px-5 pt-4 sm:px-7">
          <SourceFailedBanner />
        </div>
      )}
      {!data?.problem && !data?.sourceFailed && data?.sourceMuted && (
        <div className="px-5 pt-4 sm:px-7">
          <SourceMutedBanner onUnmute={() => unmute.mutate()} />
        </div>
      )}
      <div className="min-h-0 flex-1">
        <Outlet />
      </div>
      <ShortcutDialog command={data?.muteCommand ?? null} open={shortcut} onOpenChange={setShortcut} />
      <Dialog open={about} onOpenChange={setAbout}>
        <DialogContent>
          <DialogTitle>pd200x-control</DialogTitle>
          <p className="text-[13px] text-muted-foreground">{m.about_version({ version: __APP_VERSION__ })}</p>
          <DialogDescription>{m.about_text()}</DialogDescription>
          <p className="text-[13px] text-muted-foreground">
            {m.about_license()}
            <br />
            https://github.com/firsttris/pd200x-control
          </p>
          <p className="text-xs text-muted-foreground">{m.about_trademark()}</p>
        </DialogContent>
      </Dialog>
    </div>
  );
}
