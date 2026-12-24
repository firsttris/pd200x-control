import { screen } from "@testing-library/react";
import { describe, expect, it } from "vitest";
import { renderApp } from "@/test/render";

describe("calibrate dialog", () => {
  it("forgets the measurement of a cancelled calibration", async () => {
    const { backend, user } = await renderApp("/");
    let answer = (_: unknown) => {};
    const invoke = backend.invoke;
    backend.invoke = (cmd, args) =>
      cmd === "calibrate" ? new Promise((resolve) => (answer = resolve)) : invoke(cmd, args);
    await user.click(await screen.findByRole("button", { name: "Pegel einmessen" }));
    await user.click(screen.getByRole("button", { name: "Los geht's" }));
    await user.keyboard("{Escape}");
    answer(await invoke("calibrate", { seconds: 5 }));
    await user.click(await screen.findByRole("button", { name: "Pegel einmessen" }));
    expect(screen.getByRole("button", { name: "Los geht's" })).toBeInTheDocument();
    expect(screen.queryByRole("button", { name: "Übernehmen" })).not.toBeInTheDocument();
  });
});
