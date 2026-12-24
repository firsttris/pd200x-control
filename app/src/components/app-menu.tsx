import { Check, Menu } from "lucide-react";
import { DropdownMenu } from "radix-ui";
import type { ReactNode } from "react";
import { LANGS, setLang, storedLang } from "@/lib/i18n";
import { useRestoreOnConnect, useSetAutostart, useSnapshot } from "@/lib/queries";
import { m } from "@/paraglide/messages";

const itemClass =
  "flex cursor-default items-center gap-2 rounded-md px-2.5 py-2 text-[13px] outline-none data-[disabled]:opacity-50 data-[highlighted]:bg-muted";

function CheckItem({
  checked,
  disabled,
  onChange,
  children,
}: {
  checked: boolean;
  disabled?: boolean;
  onChange: (on: boolean) => void;
  children: ReactNode;
}) {
  return (
    <DropdownMenu.CheckboxItem className={itemClass} checked={checked} disabled={disabled} onCheckedChange={onChange}>
      <span className="flex size-4 items-center justify-center">
        <DropdownMenu.ItemIndicator>
          <Check className="size-4" aria-hidden />
        </DropdownMenu.ItemIndicator>
      </span>
      {children}
    </DropdownMenu.CheckboxItem>
  );
}

/** The menu at the top right with the settings of the app itself. */
export function AppMenu({ onAbout, onShortcut }: { onAbout: () => void; onShortcut: () => void }) {
  const { data } = useSnapshot();
  const restore = useRestoreOnConnect();
  const autostart = useSetAutostart();
  const lang = storedLang();
  return (
    <DropdownMenu.Root>
      <DropdownMenu.Trigger asChild>
        <button
          type="button"
          aria-label={m.menu_label()}
          className="flex size-9 items-center justify-center rounded-lg border bg-card text-muted-foreground hover:text-foreground"
        >
          <Menu className="size-[18px]" aria-hidden />
        </button>
      </DropdownMenu.Trigger>
      <DropdownMenu.Portal>
        <DropdownMenu.Content
          align="end"
          sideOffset={6}
          className="z-50 min-w-64 rounded-xl border bg-card p-1.5 shadow-xl"
        >
          <CheckItem checked={data?.settings.restoreOnConnect ?? true} onChange={(on) => restore.mutate(on)}>
            {m.menu_restore()}
          </CheckItem>
          <CheckItem
            checked={data?.autostart ?? false}
            disabled={(data?.autostart ?? null) === null}
            onChange={(on) => autostart.mutate(on)}
          >
            <span>
              {m.menu_autostart()}
              {data?.sandboxed && <span className="block text-xs">{m.menu_autostart_flatpak()}</span>}
            </span>
          </CheckItem>
          <DropdownMenu.Item className={itemClass} onSelect={onShortcut}>
            <span className="size-4" />
            {m.menu_shortcut()}
          </DropdownMenu.Item>
          <DropdownMenu.Separator className="my-1 h-px bg-border" />
          <DropdownMenu.Label className="px-2.5 py-1 text-xs text-muted-foreground">
            {m.menu_language()}
          </DropdownMenu.Label>
          <DropdownMenu.RadioGroup
            value={lang ?? "system"}
            onValueChange={(v) => setLang(v === "system" ? null : (v as "de" | "en"))}
          >
            {[{ id: "system", label: m.menu_language_system() }, ...LANGS].map((l) => (
              <DropdownMenu.RadioItem key={l.id} value={l.id} className={itemClass}>
                <span className="flex size-4 items-center justify-center">
                  <DropdownMenu.ItemIndicator>
                    <Check className="size-4" aria-hidden />
                  </DropdownMenu.ItemIndicator>
                </span>
                {l.label}
              </DropdownMenu.RadioItem>
            ))}
          </DropdownMenu.RadioGroup>
          <DropdownMenu.Separator className="my-1 h-px bg-border" />
          <DropdownMenu.Item className={itemClass} onSelect={onAbout}>
            <span className="size-4" />
            {m.menu_about()}
          </DropdownMenu.Item>
        </DropdownMenu.Content>
      </DropdownMenu.Portal>
    </DropdownMenu.Root>
  );
}
