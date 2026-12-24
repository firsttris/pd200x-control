import { maonoCfg } from "../src/test/maono";
import { expect, mockState, test } from "./fixtures";

test("a preset, then dragging an EQ point makes it custom", async ({ app }) => {
  await app.getByRole("link", { name: "Klang" }).click();
  await app.getByRole("button", { name: "Natürlich" }).click();
  await expect(app.getByRole("button", { name: "Natürlich", pressed: true })).toBeVisible();

  const handle = app.getByRole("slider", { name: "Band 3" });
  const box = (await handle.boundingBox())!;
  await app.mouse.move(box.x + box.width / 2, box.y + box.height / 2);
  await app.mouse.down();
  await app.mouse.move(box.x + box.width / 2 + 60, box.y - 30, { steps: 6 });
  await app.mouse.up();

  await expect(app.getByText("Eigene Einstellung")).toBeVisible();
  const band = await mockState<{ frequency: number; gainDb: number }>(app, "snapshot.settings.tone.eq.2");
  expect(band.frequency).toBeGreaterThan(1320);
  expect(band.gainDb).toBeGreaterThan(2.5);
});

test("the wheel on an EQ point changes Q and does not scroll the page", async ({ app }) => {
  await app.setViewportSize({ width: 1000, height: 560 });
  await app.getByRole("link", { name: "Klang" }).click();
  const handle = app.getByRole("slider", { name: "Band 3" });
  await handle.scrollIntoViewIfNeeded();
  // Flat has bands 2, 3 and 4 at 1 kHz: each must be reachable
  await handle.hover();
  const main = app.locator("main");
  const before = await main.evaluate((el) => el.scrollTop);
  await app.mouse.wheel(0, -100);
  await expect.poll(() => mockState<number>(app, "snapshot.tone.eq.2.q")).toBeCloseTo(0.79);
  expect(await main.evaluate((el) => el.scrollTop)).toBe(before);
});

test("an own profile can be saved and picked again", async ({ app }) => {
  await app.getByRole("link", { name: "Klang" }).click();
  await app.getByRole("button", { name: "Tief", exact: true }).click();
  await app.getByRole("button", { name: "Eigenes Profil" }).click();
  await app.getByLabel("Name").fill("Abendstimme");
  await app.getByRole("button", { name: "Speichern" }).click();
  await expect(app.getByRole("button", { name: "Abendstimme", exact: true, pressed: true })).toBeVisible();
  await app.getByRole("button", { name: "Neutral", exact: true }).click();
  await app.getByRole("button", { name: "Abendstimme", exact: true }).click();
  await expect.poll(() => mockState<string>(app, "snapshot.settings.tone.source")).toBe("abendstimme");
});

test("a MAONO Link file is imported and applied with a click", async ({ app }) => {
  await app.getByRole("link", { name: "Klang" }).click();
  const chooser = app.waitForEvent("filechooser");
  await app.getByRole("button", { name: "Importieren" }).click();
  await (await chooser).setFiles({
    name: "Podcast.cfg",
    mimeType: "application/octet-stream",
    buffer: Buffer.from(maonoCfg("Podcast")),
  });
  await app.getByRole("button", { name: "Podcast", exact: true, pressed: false }).click();
  await expect(app.getByRole("button", { name: "Podcast", exact: true, pressed: true })).toBeVisible();
  await expect.poll(() => mockState<string>(app, "snapshot.settings.tone.source")).toBe("podcast");
});
