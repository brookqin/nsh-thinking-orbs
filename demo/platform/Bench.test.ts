import { expect, open, test } from "nsh/test";

// Run one case at a time with --filter; use platform frame statistics, not JS RAF
// counters (a counter would wake and measure the Shader route on the JS thread).
for (const renderer of ["Shader", "Canvas"] as const) {
  for (const n of [1, 16, 64]) {
    test(`${renderer} ${n} searching`, async () => {
      const app = await open("../App.tsx", { width: 720, height: 860 });
      await app.press(renderer);
      await app.press(`${n} orb${n === 1 ? "" : "s"}`);
      for (let i = 0; i < n; i++) expect(app.shows(`id:orb-${i}`)).toBe(true);
      expect(app.count(`id:orb-${n}`)).toBe(0);
      if (renderer === "Shader") {
        await app.wait(1500);
        expect(app.texts()).toContain("Shader available");
      }
      console.log(`ORB_BENCH_ACTIVE ${renderer} ${n}`);
      await app.wait(8500);
      await app.press("Visibility");
      console.log(`ORB_BENCH_PAUSED ${renderer} ${n}`);
      await app.wait(3000);
    }, 40000);
  }
}
