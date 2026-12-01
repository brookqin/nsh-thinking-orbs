import { expect, open, test } from "nsh/test";

test("Voice Dither renders and leaves the caller's input interactive", async () => {
  const app = await open("../App.tsx", { width: 700, height: 700 });
  await app.press("Voice Dither");
  await app.wait(300);
  expect(app.texts()).toContain("WGSL Shader");
  await app.press("High level");
  await app.wait(150);
  expect((await app.screenshot("/tmp/nsh-voice-dither-shader.png")).length).toBeGreaterThan(1000);
  await app.press("Halo on");
  await app.wait(150);
  expect((await app.screenshot("/tmp/nsh-voice-dither-shader-no-halo.png")).length).toBeGreaterThan(1000);
  await app.press("Halo off");
  await app.press("Classic");
  expect(app.texts()).toContain("Classic · regular contour");
  await app.wait(150);
  expect((await app.screenshot("/tmp/nsh-voice-dither-classic.png")).length).toBeGreaterThan(1000);
  await app.press("New pattern");
  expect(app.texts()).toContain("Organic · seed 1");
  await app.wait(150);
  expect((await app.screenshot("/tmp/nsh-voice-dither-seed1.png")).length).toBeGreaterThan(1000);
  await app.type("id:dark-composer", "test");
  await app.press("Send dark message");
  expect(app.texts()).toContain("Sent locally: test");
  await app.press("Canvas");
  expect(app.texts()).toContain("Rust Canvas");
  await app.wait(150);
  expect((await app.screenshot("/tmp/nsh-voice-dither-canvas.png")).length).toBeGreaterThan(1000);
  await app.press("Halo on");
  await app.wait(150);
  expect((await app.screenshot("/tmp/nsh-voice-dither-canvas-no-halo.png")).length).toBeGreaterThan(1000);
  await app.press("Halo off");
  await app.press("Silence");
  await app.wait(1150);
  expect((await app.screenshot("/tmp/nsh-voice-dither-silence.png")).length).toBeGreaterThan(1000);
  await app.press("Shader");
  await app.wait(150);
  expect((await app.screenshot("/tmp/nsh-voice-dither-shader-silence.png")).length).toBeGreaterThan(1000);
  await app.press("Play demo");
  const levels = new Set<string>();
  for (let i = 0; i < 12; i++) {
    await app.wait(160);
    const label = app.texts().find(text => /^Voice level \d+%$/.test(text));
    if (label) levels.add(label);
  }
  expect(levels.size).toBeGreaterThan(2);
  await app.press("Stop demo");
  expect(app.shows("Play demo")).toBe(true);
}, 40000);

test("voice release is exercised with a fixed pattern on both renderers", async () => {
  const app = await open("./fixtures/VoiceTail.tsx", { width: 480, height: 355 });
  await app.wait(200);
  await app.screenshot("/tmp/nsh-voice-tail-high.png");
  await app.press("Fade shortly");
  await app.waitFor("Target is silent");
  await app.wait(120);
  expect((await app.screenshot("/tmp/nsh-voice-tail-fading.png")).length).toBeGreaterThan(1000);
  await app.wait(1100);
  expect((await app.screenshot("/tmp/nsh-voice-tail-clear.png")).length).toBeGreaterThan(1000);
});
