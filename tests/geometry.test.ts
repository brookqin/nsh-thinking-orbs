import assert from "node:assert/strict";
import { test } from "node:test";
import { forEachDot, type OrbVariant } from "../src/geometry.ts";
for (const variant of ["searching", "breathing"] as const) {
  for (const small of [true, false]) {
    test(`${variant} / ${small ? 32 : 64} pt is deterministic and inside the drawing box`, () => {
      const get = (mode: OrbVariant, time: number) => {
        const result: number[][] = [];
        forEachDot(mode, small, time, (...d) => result.push(d));
        return result;
      };
      for (const t of [0, 0.4, 17.3, 1024]) {
        const frame = get(variant, t);
        assert.equal(frame.length, variant === "searching" ? (small ? 96 : 216) : (small ? 24 : 40));
        assert.deepEqual(frame, get(variant, t));
        for (const [x, y, r, alpha] of frame) {
          assert.ok([x, y, r, alpha].every(Number.isFinite));
          assert.ok(r > 0 && Math.max(Math.abs(x), Math.abs(y)) + r < 1);
          assert.ok(alpha >= 0 && alpha <= 1);
        }
      }
      assert.notDeepEqual(get(variant, 0), get(variant, 1));
    });
  }
}
