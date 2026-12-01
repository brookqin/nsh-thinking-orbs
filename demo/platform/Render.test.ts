// Run with nsh test --target macos.
import { expect, open, test } from "nsh/test";

const modes = ["Working", "Searching", "Solving", "Listening", "Connecting", "Weaving", "Composing", "Breathing", "Shaping"];

test("renders all nine presets in a custom AppKit container", async () => {
  const app = await open("../App.tsx", { width: 660, height: 640 });
  expect(app.texts()).toContain("Shader available");

  for (const mode of modes) {
    await app.press(mode);
    await app.wait(200);
    expect(app.shows("label:Light canvas preview")).toBe(true);
    expect(app.shows("label:Dark canvas preview")).toBe(true);
    const gpu = mode === "Searching" || mode === "Breathing";
    expect(app.shows("label:Light shader preview")).toBe(gpu);
    expect(app.shows("label:Dark shader preview")).toBe(gpu);
    expect((await app.screenshot(`/tmp/nsh-orbs-${mode.toLowerCase()}-regular.png`)).length).toBeGreaterThan(1000);
    await app.press("Size");
    await app.wait(200);
    expect((await app.screenshot(`/tmp/nsh-orbs-${mode.toLowerCase()}-compact.png`)).length).toBeGreaterThan(1000);
    await app.press("Size");
  }

  await app.press("All effects");
  await app.wait(300);
  for (const mode of modes) expect(app.shows(`label:Open ${mode}`)).toBe(true);
  expect((await app.screenshot("/tmp/nsh-orbs-atlas.png")).length).toBeGreaterThan(1000);
  await app.press("Open Shaping");
  expect(app.shows("label:Light canvas preview")).toBe(true);
  await app.press("Shader");
  expect(app.texts()).toContain("canvas · shaping · 1 orbs");
  await app.press("Breathing");
  expect(app.texts()).toContain("shader · breathing · 1 orbs");
}, 75000);
