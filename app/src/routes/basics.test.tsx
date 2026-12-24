import { screen, waitFor, within } from "@testing-library/react";
import { describe, expect, it } from "vitest";
import { asPd300x } from "@/test/pd300x";
import { lastChange, renderApp } from "@/test/render";

describe("Grundlagen", () => {
  it("shows the live values and warns at maximum gain", async () => {
    await renderApp("/");
    expect(
      await screen.findByText("Hardware am Maximum. Mehr geht nur über die Mikrofon-Lautstärke des Systems."),
    ).toBeInTheDocument();
    expect(screen.getByRole("slider", { name: "Mikrofon-Gain" })).toHaveAttribute("aria-valuenow", "100");
    expect(screen.getByRole("slider", { name: "Lautstärke" })).toHaveAttribute("aria-valuenow", "41");
    expect(screen.getByText("verbunden")).toBeInTheDocument();
  });

  it("mutes and unmutes", async () => {
    const { backend, user } = await renderApp("/");
    await user.click(await screen.findByRole("button", { name: "Stummschalten" }));
    expect(lastChange(backend)).toEqual({ kind: "mute", value: true });
    expect(await screen.findByRole("button", { name: "Stummgeschaltet" })).toHaveAttribute("aria-pressed", "true");
  });

  it("moves the gain with the keyboard", async () => {
    const { backend, user } = await renderApp("/", (b) => {
      b.state.snapshot.live!.gain = 70;
    });
    const gain = await screen.findByRole("slider", { name: "Mikrofon-Gain" });
    await waitFor(() => expect(gain).toHaveAttribute("aria-valuenow", "70"));
    gain.focus();
    await user.keyboard("{ArrowRight}");
    await waitFor(() => expect(lastChange(backend)).toEqual({ kind: "gain", value: 71 }));
  });

  it("switches the system volume boost on with the remembered value", async () => {
    const { backend, user } = await renderApp("/", (b) => {
      b.state.snapshot.settings.boostDb = 14.6;
    });
    await user.click(await screen.findByRole("switch", { name: "Mikrofon-Lautstärke über 100 % an" }));
    await waitFor(() => expect(backend.state.snapshot.boostDb).toBe(14.6));
    expect(await screen.findByText("175 %")).toBeInTheDocument();
    expect(screen.getByText("+14,6 dB")).toBeInTheDocument();
  });

  it("toggles monitoring and noise cancellation", async () => {
    const { backend, user } = await renderApp("/");
    await user.click(await screen.findByRole("switch", { name: "Mithören" }));
    expect(lastChange(backend)).toEqual({ kind: "monitor", value: false });
    await user.click(screen.getByRole("switch", { name: "Rauschunterdrückung" }));
    expect(lastChange(backend)).toEqual({ kind: "noiseCancellation", value: true });
  });

  it("calibrates and applies the proposal", async () => {
    const { backend, user } = await renderApp("/");
    await user.click(await screen.findByRole("button", { name: "Pegel einmessen" }));
    await user.click(screen.getByRole("button", { name: "Los geht's" }));
    const dialog = await screen.findByRole("dialog");
    expect(await within(dialog).findByText("162 %")).toBeInTheDocument();
    expect(within(dialog).getByText("+12,5 dB")).toBeInTheDocument();
    expect(within(dialog).getByText("−9,0 dB")).toBeInTheDocument();
    await user.click(within(dialog).getByRole("button", { name: "Übernehmen" }));
    await waitFor(() => expect(backend.state.snapshot.boostDb).toBe(12.5));
  });

  it("explains a failed calibration", async () => {
    const { user } = await renderApp("/", (b) => {
      b.state.voiceDb = -58;
    });
    await user.click(await screen.findByRole("button", { name: "Pegel einmessen" }));
    await user.click(screen.getByRole("button", { name: "Los geht's" }));
    expect(await screen.findByText(/Keine Stimme gehört/)).toBeInTheDocument();
  });
});

describe("protection from apps", () => {
  it("asks first, then switches it on", async () => {
    const { backend, user } = await renderApp("/");
    await user.click(await screen.findByRole("switch", { name: "Vor Apps schützen" }));
    const dialog = await screen.findByRole("dialog");
    expect(within(dialog).getByText(/einmal neu, sonst finden sie das Mikrofon nicht/)).toBeInTheDocument();
    await user.click(within(dialog).getByRole("button", { name: "Abbrechen" }));
    expect(backend.state.snapshot.protected).toBe(false);
    await user.click(screen.getByRole("switch", { name: "Vor Apps schützen" }));
    await user.click(within(await screen.findByRole("dialog")).getByRole("button", { name: "Einschalten" }));
    await waitFor(() => expect(backend.state.snapshot.protected).toBe(true));
    expect(backend.state.calls.some((c) => c.cmd === "set_protected" && c.args.on === true)).toBe(true);
  });

  it("names the restart command in the Flatpak", async () => {
    const { user } = await renderApp("/", (b) => {
      b.state.snapshot.sandboxed = true;
    });
    await user.click(await screen.findByRole("switch", { name: "Vor Apps schützen" }));
    const dialog = await screen.findByRole("dialog");
    expect(within(dialog).getByText("systemctl --user restart pipewire-pulse")).toBeInTheDocument();
    expect(within(dialog).queryByText(/Beim Umschalten setzt der Ton kurz aus/)).not.toBeInTheDocument();
  });
});

describe("PD300X", () => {
  it("keeps gain, mute and headphone volume, and turns off what is not known", async () => {
    const { backend, user } = await renderApp("/", asPd300x);
    expect(await screen.findByText("PD300X")).toBeInTheDocument();
    expect(screen.getByRole("switch", { name: "Mithören" })).toBeDisabled();
    expect(screen.getByRole("switch", { name: "Rauschunterdrückung" })).toBeDisabled();
    expect(screen.getAllByText(/Beim PD300X noch nicht unterstützt/)).toHaveLength(2);
    expect(screen.getByRole("button", { name: "Pegel einmessen" })).toBeEnabled();
    await user.click(screen.getByRole("button", { name: "Stummschalten" }));
    expect(lastChange(backend)).toEqual({ kind: "mute", value: true });
  });
});

describe("source failed", () => {
  it("says that another program holds the microphone", async () => {
    await renderApp("/", (b) => {
      b.state.snapshot.sourceFailed = true;
    });
    expect(await screen.findByText("Ein anderes Programm benutzt das Mikrofon")).toBeInTheDocument();
  });
});

describe("system volume", () => {
  it("shows what an app turned down and sets it back", async () => {
    const { backend, user } = await renderApp("/", (b) => {
      b.state.snapshot.boostDb = -31.4;
    });
    expect(await screen.findByText(/Das System steht auf 30 %/)).toBeInTheDocument();
    expect(screen.getByRole("slider", { name: "Mikrofon-Lautstärke (System)" })).toHaveAttribute("aria-valuenow", "30");
    await user.click(screen.getByRole("button", { name: "Auf 100 % stellen" }));
    await waitFor(() => expect(backend.state.snapshot.boostDb).toBe(0));
    expect(screen.queryByText(/Das System steht auf/)).not.toBeInTheDocument();
  });

  it("goes up to its maximum", async () => {
    const { backend, user } = await renderApp("/");
    const volume = await screen.findByRole("slider", { name: "Mikrofon-Lautstärke (System)" });
    await waitFor(() => expect(volume).not.toHaveAttribute("data-disabled"));
    volume.focus();
    await user.keyboard("{End}");
    await waitFor(() => expect(backend.state.snapshot.boostDb).toBe(18));
    expect(await screen.findByText("200 %", { selector: ".font-mono" })).toBeInTheDocument();
  });

  it("says on every page that the system muted the microphone", async () => {
    const { backend, user } = await renderApp("/light", (b) => {
      b.state.snapshot.sourceMuted = true;
    });
    expect(await screen.findByText("Das Mikrofon ist im System stummgeschaltet")).toBeInTheDocument();
    await user.click(screen.getByRole("button", { name: "Stummschaltung aufheben" }));
    await waitFor(() => expect(backend.state.snapshot.sourceMuted).toBe(false));
  });

  it("is in the live level: the peak is where apps get it", async () => {
    await renderApp("/", (b) => {
      b.state.snapshot.boostDb = 12.5;
    });
    expect(await screen.findByText("−9,0")).toHaveClass("text-success");
  });
});
