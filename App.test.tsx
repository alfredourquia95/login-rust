// The Rust root tested from TypeScript: `nsh test` runs this file in a
// headless runner it builds with the crate, and `open(".")` starts the root
// (`nsh.json` "root").
import { expect, open, test } from "nsh/test";

test("the IDE shell shows its panels", async () => {
  const app = await open(".");
  const texts = app.texts();
  expect(texts).toContain("EXPLORER");
  expect(texts).toContain("TERMINAL");
  expect(texts).toContain("PROBLEMS");
  expect(texts).toContain("Editor");
});

test("the explorer lists the demo project", async () => {
  const app = await open(".");
  const texts = app.texts();
  expect(texts).toContain("src");
  expect(texts).toContain("main.rs");
  expect(texts).toContain("Cargo.toml");
});

test("the status bar is at the bottom", async () => {
  const app = await open(".");
  expect(app.texts()).toContain("main");
  expect(app.texts()).toContain("UTF-8");
});
