import { Copy } from "lucide-react";
import { toast } from "sonner";
import { Button } from "@/components/ui/button";
import { Dialog, DialogContent, DialogDescription, DialogTitle } from "@/components/ui/dialog";
import { m } from "@/paraglide/messages";

/** The desktop owns the keys (on Wayland no app may listen for them), so it runs a command. */
export function ShortcutDialog({
  command,
  open,
  onOpenChange,
}: {
  command: string | null;
  open: boolean;
  onOpenChange: (open: boolean) => void;
}) {
  const copy = async () => {
    try {
      await navigator.clipboard.writeText(command ?? "");
      toast.success(m.shortcut_copied());
    } catch {
      toast.error(m.shortcut_copy_failed());
    }
  };
  return (
    <Dialog open={open} onOpenChange={onOpenChange}>
      <DialogContent>
        <DialogTitle>{m.menu_shortcut()}</DialogTitle>
        <DialogDescription>{m.shortcut_text()}</DialogDescription>
        <div className="flex items-center gap-2">
          <code className="min-w-0 flex-1 rounded-lg bg-card-inset p-3 font-mono text-xs break-all select-all">
            {command ?? "pd200x mute toggle"}
          </code>
          <Button variant="outline" disabled={!command} onClick={copy}>
            <Copy aria-hidden />
            {m.shortcut_copy()}
          </Button>
        </div>
        <ul className="list-disc space-y-1 pl-5 text-[13px] text-muted-foreground">
          <li>{m.shortcut_kde()}</li>
          <li>{m.shortcut_gnome()}</li>
        </ul>
      </DialogContent>
    </Dialog>
  );
}
