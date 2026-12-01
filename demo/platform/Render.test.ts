// Run explicitly with nsh test --target macos.
import { expect, open, test } from "nsh/test";

test("renders fixed searching and breathing poses on graphical host", async () => {
  const app = await open("../App.tsx", { width: 660, height: 635 });
  await app.wait(1100);
  expect(app.texts()).toContain("Shader available");

  expect((await app.screenshot("/tmp/orbs-v02-searching.png")).length).toBeGreaterThan(1000);
  await app.press("Breathing");
  await app.wait(250);
  expect(app.texts()).toContain("Shader available");

  expect((await app.screenshot("/tmp/orbs-v02-breathing.png")).length).toBeGreaterThan(1000);
  await app.press("Size");
  await app.wait(250);
  expect((await app.screenshot("/tmp/orbs-v02-compact.png")).length).toBeGreaterThan(1000);
  await app.press("Canvas");
  await app.press("16 orbs");
  await app.wait(350);
  await app.press("Visibility");
  await app.press("Shader");
  expect(app.texts()).toContain("shader · breathing · 16 orbs");
});
