import { expect, open, test } from "nsh/test";

// Use host FPS diagnostics rather than introducing a JS RAF sampler that
// would wake the engine on the Shader path.
for (const variant of ["searching", "breathing"] as const) {
  for (const renderer of ["Shader", "Canvas"] as const) {
    for (const n of [1, 16, 64]) {
      test(`${renderer} ${n} ${variant}`, async () => {
        const suffix = variant === "breathing" ? "Breathing" : "";
        const app = await open(`./fixtures/${renderer}${n}${suffix}.tsx`, { width: 720, height: 800 });
        for (let i = 0; i < n; i++) expect(app.shows(`id:orb-${i}`)).toBe(true);
        expect(app.count(`id:orb-${n}`)).toBe(0);
        await app.wait(1200);
        if (renderer === "Shader") expect(app.texts()).toContain("Shader available");
        const key = `${variant} ${renderer} ${n}`;
        console.log(`ORB_BENCH_ACTIVE ${key}`);
        await app.wait(6500);
        await app.press("Pause orbs");
        expect(app.texts()).toContain("Paused");
        console.log(`ORB_BENCH_PAUSED ${key}`);
        await app.wait(2000);
      }, 40000);
    }
  }
}
