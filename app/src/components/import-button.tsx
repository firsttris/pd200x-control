import { FileDown } from "lucide-react";
import { useRef } from "react";
import { Button } from "@/components/ui/button";
import { useImportProfiles } from "@/lib/queries";
import { m } from "@/paraglide/messages";

/** Adds EQ files of MAONO Link (`.cfg`, `.equ`) to the own profiles. */
export function ImportButton() {
  const input = useRef<HTMLInputElement>(null);
  const importProfiles = useImportProfiles();
  return (
    <>
      <Button
        variant="outline"
        size="sm"
        title={m.sound_import_hint()}
        disabled={importProfiles.isPending}
        onClick={() => input.current?.click()}
      >
        <FileDown aria-hidden />
        {m.sound_import()}
      </Button>
      {/* No `accept`: neither ending has a MIME type, which is all WebKitGTK's file dialog filters by. */}
      <input
        ref={input}
        type="file"
        multiple
        hidden
        aria-label={m.sound_import_files()}
        onChange={(e) => {
          importProfiles.mutate(Array.from(e.target.files ?? []));
          // So that the same file can be picked again
          e.target.value = "";
        }}
      />
    </>
  );
}
