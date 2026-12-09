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
  // The counter varies with PTY activity, so assert the mechanism (it
  // moves off zero) rather than an exact value.
  await app.waitUntil(() =>
    app.texts().some((t) => t.startsWith("bridge ") && t !== "bridge 0")
  );
  const counter = app.texts().find((t) => t.startsWith("bridge "));
  expect(counter).toBeDefined();
  expect(counter).not.toBe("bridge 0");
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

test("interactive PTY terminal echoes typed input", async () => {
  const app = await open(".", TABLET);
  // Give the shell a moment to spawn and the session to register.
  await app.wait(1000);
  await app.type("label:Terminal", "echo QRUSH_PTY_UI_OK\n");
  await app.waitFor("text:QRUSH_PTY_UI_OK");
}, 20000);
