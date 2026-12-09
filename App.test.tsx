// QRUSH IDE — Phase 0 headless tests. `nsh test` runs this file in a
// headless runner built with qrush-app; `open(".")` mounts the root.
// The default viewport is phone-sized (390x844pt); the shell tests use a
// tablet viewport, the target device.
import { expect, open, test } from "nsh/test";

const TABLET = { viewport: { width: 1280, height: 800 } };

test("the QRUSH shell mounts with its regions", async () => {
  const app = await open(".", TABLET);
  const texts = app.texts();
  expect(texts).toContain("EXPLORER");
  expect(texts).toContain("TERMINAL");
  expect(texts).toContain("main");
  expect(texts).toContain("LSP: off");
});

test("the explorer lists the workspace crates", async () => {
  const app = await open(".", TABLET);
  const texts = app.texts();
  expect(texts).toContain("crates");
  expect(texts).toContain("Cargo.toml");
});

test("spike F0: background events cross the bridge onto a signal", async () => {
  const app = await open(".", TABLET);
  // Two known events (one emitted on the engine, one from a background
  // thread): "bridge 2" is the stable end state once both are drained,
  // so waitFor pumps frames until both crossed the bridge.
  await app.waitFor("text:bridge 2");
  const counter = app.texts().find((t) => t.startsWith("bridge "));
  expect(counter).toBe("bridge 2");
});

test("opening a file shows its breadcrumbs", async () => {
  const app = await open(".", TABLET);
  await app.press("text:lib.rs");
  await app.waitFor("text:crates  >  qrush-core  >  src  >  lib.rs");
});

test("uProot spike bootstraps and reports through the bridge", async () => {
  const app = await open(".", TABLET);
  // The spike button lives in the Run & Debug section of the sidebar.
  await app.press("label:Run and debug");
  await app.press("label:Run uProot spike");
  // On the host the prebuilt uProot binary SIGILLs on exec, but bootstrap
  // (write binary + extract rootfs) succeeds and is reported on the log.
  await app.waitFor("text:bootstrap: OK");
}, 20000);
