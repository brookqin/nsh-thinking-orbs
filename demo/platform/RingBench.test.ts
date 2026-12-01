import { expect, open, test } from "nsh/test";

// Fixed scenes and no TSX animation. The host reports its native FPS samples.
for (const backend of ["Shader", "Canvas"] as const) {
  for (const [variant, n] of [["Ring", 1], ["Ring", 16], ["Mono", 16]] as const) {
    const key = `${variant} ${backend} ${n}`;
    test(key, async () => {
      const app = await open(`./fixtures/Voice${backend}${variant}${n}.tsx`, { width: 600, height: 650 });
      for (let i = 0; i < n; i++) expect(app.shows(`id:voice-ring-${i}`)).toBe(true);
      expect(app.count(`id:voice-ring-${n}`)).toBe(0);
      if (backend === "Shader") expect(app.texts()).toContain("Shader available");
      await app.wait(1000);
      console.log(`RING_BENCH_ACTIVE ${key}`);
      // A saturated v0.5.0 Spectrum Canvas scene emits fewer host samples.
      await app.wait(key === "Ring Canvas 16" ? 12000 : 6300);
      await app.press("Pause rings");
      expect(app.texts()).toContain("Paused");
      console.log(`RING_BENCH_PAUSED ${key}`);
      await app.wait(2000);
    }, 40000);
  }
}
