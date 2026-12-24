import { fireEvent, screen, waitFor, within } from "@testing-library/react";
import { describe, expect, it } from "vitest";
import { maonoCfg } from "@/test/maono";
import { asPd300x } from "@/test/pd300x";
import { lastChange, renderApp } from "@/test/render";

describe("Klang", () => {
  it("applies a preset", async () => {
    const { backend, user } = await renderApp("/sound");
    await user.click(await screen.findByRole("button", { name: "Natürlich" }));
    await waitFor(() => expect(backend.state.snapshot.settings.tone?.source).toBe("natural"));
    expect(await screen.findByRole("button", { name: "Natürlich", pressed: true })).toBeInTheDocument();
  });

  it("edits a band with the keyboard and in the fields", async () => {
    const { backend, user } = await renderApp("/sound", (b) => {
      b.state.snapshot.settings.tone = null;
    });
    const handle = await screen.findByRole("slider", { name: "Band 3" });
    handle.focus();
    await user.keyboard("{ArrowUp}");
    await waitFor(() =>
      expect(lastChange(backend)).toMatchObject({
        kind: "eqBand",
        value: { index: 2, band: { gainDb: 0.5, enabled: true } },
      }),
    );
    expect(await screen.findByText("Eigene Einstellung")).toBeInTheDocument();

    const freq = screen.getByLabelText("Frequenz (Hz)");
    await user.clear(freq);
    await user.type(freq, "2500{Enter}");
    await waitFor(() => expect(lastChange(backend)).toMatchObject({ value: { band: { frequency: 2500 } } }));

    const q = screen.getByLabelText("Güte (Q)");
    await user.clear(q);
    await user.type(q, "1,5{Enter}");
    await waitFor(() => expect(lastChange(backend)).toMatchObject({ value: { band: { q: 1.5 } } }));
  });

  it("the mouse wheel changes Q", async () => {
    const { backend } = await renderApp("/sound");
    const handle = await screen.findByRole("slider", { name: "Band 1" });
    // Kept from the page, which would scroll
    expect(fireEvent.wheel(handle, { deltaY: -100 })).toBe(false);
    expect(fireEvent.wheel(screen.getByRole("group", { name: "Equalizer-Kurve" }), { deltaY: -100 })).toBe(true);
    await waitFor(() => expect(lastChange(backend)).toMatchObject({ value: { index: 0 } }));
  });

  it("selects the high-pass, whose level cannot be changed", async () => {
    const { user } = await renderApp("/sound");
    await user.click(await screen.findByRole("tab", { name: /HP/ }));
    expect(screen.getByLabelText("Pegel (dB)")).toBeDisabled();
    expect(screen.getAllByText("Hochpass").length).toBeGreaterThan(0);
  });

  it("saves, renames and deletes an own profile", async () => {
    const { backend, user } = await renderApp("/sound");
    await user.click(await screen.findByRole("button", { name: "Eigenes Profil" }));
    await user.type(screen.getByLabelText("Name"), "Podcast");
    await user.click(screen.getByRole("button", { name: "Speichern" }));
    expect(await screen.findByRole("button", { name: "Podcast", pressed: true })).toBeInTheDocument();

    await user.click(screen.getByRole("button", { name: "Podcast umbenennen" }));
    const dialog = await screen.findByRole("dialog");
    const name = within(dialog).getByLabelText("Name");
    await user.clear(name);
    await user.type(name, "Talk{Enter}");
    await waitFor(() => expect(backend.state.snapshot.settings.profiles?.[0].name).toBe("Talk"));

    await user.click(await screen.findByRole("button", { name: "Profil Talk als Datei speichern" }));
    expect(await screen.findByText("Profil „Talk“ gespeichert")).toBeInTheDocument();

    await user.click(await screen.findByRole("button", { name: "Talk löschen" }));
    await waitFor(() => expect(backend.state.snapshot.settings.profiles).toHaveLength(0));

    await user.click(await screen.findByRole("button", { name: "Rückgängig" }));
    await waitFor(() => expect(backend.state.snapshot.settings.profiles?.[0].name).toBe("Talk"));
    expect(await screen.findByRole("button", { name: "Talk" })).toBeInTheDocument();
  });

  it("imports MAONO Link files and names the ones it cannot read", async () => {
    const { backend, user } = await renderApp("/sound");
    await screen.findByRole("button", { name: "Importieren" });
    await user.upload(screen.getByLabelText("EQ-Dateien"), [
      new File(["no preset"], "notes.txt"),
      new File([maonoCfg("Podcast")], "a.cfg"),
      new File([maonoCfg("Zu viel", 6)], "many.equ"),
    ]);
    expect(await screen.findByRole("button", { name: "Podcast", pressed: false })).toBeInTheDocument();
    expect(await screen.findByText("Importiert: Podcast")).toBeInTheDocument();
    expect(screen.getByText(/^notes.txt: Das ist keine EQ-Datei/)).toBeInTheDocument();
    expect(screen.getByText(/^many.equ: Das Preset nutzt mehr/)).toBeInTheDocument();
    expect(backend.state.snapshot.settings.profiles).toHaveLength(1);
  });

  it("switches the compressor on", async () => {
    const { backend, user } = await renderApp("/sound");
    await user.click(await screen.findByRole("switch", { name: "Kompressor" }));
    expect(lastChange(backend)).toEqual({ kind: "compressor", value: { enabled: true, thresholdDb: -20 } });
  });
});

describe("Klang on a PD300X", () => {
  it("leaves EQ and dynamics alone and says why", async () => {
    await renderApp("/sound", asPd300x);
    expect(await screen.findByRole("note")).toHaveTextContent("Der PD300X speichert diese Einstellungen");
    expect(screen.getByRole("button", { name: "Natürlich" })).toBeDisabled();
    expect(screen.getByRole("switch", { name: "Kompressor" })).toBeDisabled();
  });
});
