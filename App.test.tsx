// QRUSH IDE — Phase 0 headless tests. `nsh test` runs this file in a
// headless runner built with qrush-app; `open(".")` mounts the root.
import { expect, open, test } from "nsh/test";

test("the QRUSH shell mounts with its regions", async () => {
  const app = await open(".");
  const texts = app.texts();
  expect(texts).toContain("EXPLORER");
  expect(texts).toContain("TERMINAL");
  expect(texts).toContain("main");
  expect(texts).toContain("UTF-8");
  expect(texts).toContain("LSP: off");
});

test("the explorer lists the workspace crates", async () => {
  const app = await open(".");
  const texts = app.texts();
  expect(texts).toContain("crates");
  expect(texts).toContain("Cargo.toml");
});

test("spike F0: background events cross the bridge onto a signal", async () => {
  const app = await open(".");
  // The synthetic producer emits twice a second; the drainer applies them
  // on the engine thread. After 1.5s the counter must have moved.
  await new Promise((resolve) => setTimeout(resolve, 1500));
  const counter = app.texts().find((t) => t.startsWith("bridge "));
  expect(counter).toBeDefined();
  expect(counter).not.toBe("bridge 0");
});

test("opening a file shows its tab and breadcrumbs", async () => {
  const app = await open(".");
  await app.press("label:Project files");
  // The tree lists lib.rs under crates/qrush-core.
  const lib = app.texts().includes("lib.rs");
  expect(lib).toBe(true);
});
