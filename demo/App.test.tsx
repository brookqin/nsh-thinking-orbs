import { expect, open, test } from "nsh/test";
test("switches mode, renderer, instance count and pause controls", async () => {
  const app = await open("./App.tsx");
  expect(app.texts()).toContain("Matched pose: left Shader, right Canvas");
  await app.press("Canvas");
  await app.press("Breathing");
  await app.press("16 orbs");
  expect(app.texts()).toContain("canvas · breathing · 16 orbs");
  await app.press("Freeze");
  await app.press("Shader");
  await app.press("64 orbs");
  expect(app.texts()).toContain("shader · breathing · 64 orbs");
  await app.press("Visibility");
  await app.press("Compare");
  expect(app.texts()).toContain("Matched pose: left Shader, right Canvas");
});
