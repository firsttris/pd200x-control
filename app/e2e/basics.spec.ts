import { expect, mock, mockState, test } from "./fixtures";

test("the level meter moves and mute stops it", async ({ app }) => {
  const meter = app.getByRole("meter");
  await expect(meter).toBeVisible();
  await expect.poll(async () => Number(await meter.getAttribute("aria-valuenow"))).toBeGreaterThan(-50);
  await app.getByRole("button", { name: "Stummschalten" }).click();
  await expect(app.getByRole("button", { name: "Stummgeschaltet" })).toBeVisible();
  await expect.poll(async () => Number(await meter.getAttribute("aria-valuenow"))).toBe(-60);
});

test("calibration proposes and applies gain and boost", async ({ app }) => {
  await app.getByRole("button", { name: "Pegel einmessen" }).click();
  await app.getByRole("button", { name: "Los geht's" }).click();
  await expect(app.getByText(/Sprich jetzt/)).toBeVisible();
  const dialog = app.getByRole("dialog");
  await expect(dialog.getByText("+12,5 dB")).toBeVisible({ timeout: 10_000 });
  await dialog.getByRole("button", { name: "Übernehmen" }).click();
  await expect(app.getByText("162 %")).toBeVisible();
  expect(await mockState<number>(app, "snapshot.boostDb")).toBe(12.5);
});

test("dragging the gain slider sends the new value", async ({ app }) => {
  const thumb = app.getByRole("slider", { name: "Mikrofon-Gain" });
  const box = (await thumb.boundingBox())!;
  const y = box.y + box.height / 2;
  await app.mouse.move(box.x + box.width / 2, y);
  await app.mouse.down();
  // Half the track to the left (the slider spans most of the card)
  const width = app.viewportSize()!.width;
  await app.mouse.move(box.x - width * 0.3, y, { steps: 8 });
  await app.mouse.up();
  await expect.poll(() => mockState<number>(app, "snapshot.live.gain")).toBeLessThan(60);
});

test("a slider dragged back to where it was still follows the microphone", async ({ app }) => {
  const thumb = app.getByRole("slider", { name: "Mikrofon-Gain" });
  await expect(thumb).toHaveAttribute("aria-valuenow", "100");
  const box = (await thumb.boundingBox())!;
  const [x, y] = [box.x + box.width / 2, box.y + box.height / 2];
  await app.mouse.move(x, y);
  await app.mouse.down();
  await app.mouse.move(x - 200, y, { steps: 4 });
  await expect(thumb).not.toHaveAttribute("aria-valuenow", "100");
  await app.mouse.move(x + 100, y, { steps: 4 });
  await expect(thumb).toHaveAttribute("aria-valuenow", "100");
  await app.mouse.up();
  await expect.poll(() => mockState<number>(app, "snapshot.live.gain")).toBe(100);
  // Someone turns the knob; again when the slider's last value, still on its way, undid that.
  await expect(async () => {
    await mock(app, "state.snapshot.live.gain = 40");
    await expect(thumb).toHaveAttribute("aria-valuenow", "40", { timeout: 1500 });
  }).toPass({ timeout: 10_000 });
});

test("a PD300X shows its name and only the controls it is known to have", async ({ app }) => {
  await mock(
    app,
    `state.snapshot.device = { model: "PD300X", features: { mute: true, gain: true, monitor: false, headphone: true,
      noiseCancellation: false, eq: false, dynamics: false, lighting: false } }`,
  );
  await expect(app.getByText("PD300X", { exact: true })).toBeVisible();
  await expect(app.getByRole("switch", { name: "Mithören" })).toBeDisabled();
  await expect(app.getByRole("slider", { name: "Mikrofon-Gain" })).not.toHaveAttribute("data-disabled");
  await app.getByRole("link", { name: "Klang" }).click();
  await expect(app.getByRole("button", { name: "Natürlich" })).toBeDisabled();
});
