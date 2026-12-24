import { screen, waitFor, within } from "@testing-library/react";
import { describe, expect, it } from "vitest";
import { renderApp } from "@/test/render";

describe("Szenen", () => {
  it("saves what is set, switches back to it, deletes and takes that back", async () => {
    const { backend, user } = await renderApp("/sound");
    const state = () => backend.state.snapshot;
    await user.click(await screen.findByRole("button", { name: "Natürlich" }));
    await waitFor(() => expect(state().tone?.source).toBe("natural"));

    await user.click(screen.getByRole("button", { name: "Szenen" }));
    const dialog = await screen.findByRole("dialog");
    await user.type(within(dialog).getByLabelText("Aktuelle Einstellungen speichern als"), "Meeting{Enter}");
    expect(await within(dialog).findByRole("button", { name: "Meeting", pressed: true })).toHaveTextContent(
      "Gain 100 · 100 % · Natürlich",
    );
    await user.keyboard("{Escape}");
    // The button names the scene that is set
    await screen.findByRole("button", { name: "Meeting" });

    await user.click(screen.getByRole("button", { name: "Tief" }));
    await user.click(await screen.findByRole("button", { name: "Szenen" }));
    await user.click(await screen.findByRole("button", { name: "Meeting", pressed: false }));
    await waitFor(() => expect(state().tone?.source).toBe("natural"));

    await user.click(await screen.findByRole("button", { name: "Meeting" }));
    await user.type(await screen.findByLabelText("Aktuelle Einstellungen speichern als"), "meeting");
    expect(screen.getByRole("button", { name: "Ersetzen" })).toBeEnabled();
    await user.click(screen.getByRole("button", { name: "Szene Meeting löschen" }));
    await waitFor(() => expect(state().settings.scenes).toHaveLength(0));
    await user.keyboard("{Escape}");
    await user.click(await screen.findByRole("button", { name: "Rückgängig" }));
    await waitFor(() => expect(state().settings.scenes).toHaveLength(1));
  });
});
