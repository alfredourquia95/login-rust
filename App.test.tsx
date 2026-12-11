/** QRUSH IDE shell + reorganizable workspace tests. */
import { Boot, test } from "nsh";

test("App mounts the QRUSH native dock workspace", async () => {
  const app = await Boot.android();
  app.find("QRUSH IDE");
  app.find("EXPLORER");
  app.find("Terminal");
  app.dispose();
});

test("Explorer opens a real document in the primary editor", async () => {
  const app = await Boot.android();
  app.tap("Cargo.toml");
  app.find("toml");
  app.dispose();
});

test("Workspace presets 1 and 3 hide and restore Explorer", async () => {
  const app = await Boot.android();
  app.find("EXPLORER");
  app.tap("id:workspace-preset-1");
  app.isNotPresent("EXPLORER");
  app.tap("id:workspace-preset-3");
  app.find("EXPLORER");
  app.dispose();
});

test("Split editor mounts the secondary editor panel", async () => {
  const app = await Boot.android();
  app.tap("id:toggle-split-editor");
  app.find("Editor 2");
  app.dispose();
});

test("Activity bar opens QRUSH IA as an independent demo panel", async () => {
  const app = await Boot.android();
  app.tap("id:QRUSH IA");
  app.find("SESIÓN DE DISEÑO");
  app.find("Datos de ejemplo");
  app.dispose();
});
