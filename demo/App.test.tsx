import { expect, open, test } from "nsh/test";
test("switches modes, uses the right renderer and adjusts the live demo", async () => {
  const app = await open("./App.tsx", { width: 720, height: 860 });
  expect(app.shows("label:Dark canvas preview")).toBe(true);
  const gpu = app.texts().includes("Shader available");
  expect(app.shows("label:Light shader preview")).toBe(gpu);
  for (const mode of ["Working", "Solving", "Listening", "Connecting", "Weaving", "Composing", "Shaping"]) {
    await app.press(mode);
    expect(app.texts()).toContain(`${mode.toLowerCase()} · Rust Canvas on light and dark surfaces`);
    expect(app.shows("label:Light shader preview")).toBe(false);
  }
  await app.press("Play");
  expect(app.shows("label:Still")).toBe(true);
  await app.press("Still");
  await app.press("Canvas");
  await app.press("Breathing");
  await app.press("16 orbs");
  expect(app.texts()).toContain("canvas · breathing · 16 orbs");
  expect(app.count("id:orb-15")).toBe(1);
  expect(app.count("id:orb-16")).toBe(0);
  await app.press("Freeze");
  await app.press("Shader");
  await app.press("64 orbs");
  expect(app.texts()).toContain(`${gpu ? "shader" : "canvas"} · breathing · 64 orbs`);
  expect(app.count("id:orb-63")).toBe(1);
  expect(app.count("id:orb-64")).toBe(0);
  await app.press("Visibility");
  await app.press("Compare");
  expect(app.shows("label:Dark canvas preview")).toBe(true);
});
