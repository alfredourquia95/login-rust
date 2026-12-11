# QRUSH IDE — Arquitectura y versionamiento por LEGO

> Objetivo: que cada área del IDE sea una **pieza independiente, reemplazable,
> testeable y versionada**, conectada a un núcleo estable. La **vista es tonta**:
> solo dibuja lo que el núcleo le entrega. Reorganizar la interfaz toca **un
> archivo**, nunca las piezas.

Estado: propuesta aprobada para implementar sobre `main` (F0 cerrada, 4/4 tests).

---

## 1. Principios

1. **Núcleo estable, piezas intercambiables.** `qrush-core` define los contratos
   (puertos, eventos, proyecciones). Nadie lo rompe sin consenso.
2. **La vista es tonta.** Un componente de UI **no** ejecuta procesos, no lee
   disco, no llama git/LSP, no parsea nada. Recibe una **proyección** (datos
   listos para mostrar) y emite **intenciones** (comandos) hacia el núcleo.
3. **Un lego = un crate.** Cada pieza se compila, se testea y se versiona sola.
4. **Composición en un solo lugar.** `qrush-app` solo *ensambla* legos; no
   contiene lógica de negocio ni de panel.
5. **Contratos antes que implementación.** Cambiar un lego no puede cambiar el
   contrato del núcleo; si el contrato cambia, sube la versión del núcleo y se
   revisan todos los legos (matriz de compatibilidad, §6).

---

## 2. Mapa de crates (legos)

```
crates/
├─ qrush-core/              NÚCLEO (estable). Puertos, DomainEvent,
│                           proyecciones (DTOs de vista), PathMapper, errores.
│                           Rust puro: sin NSH, sin IO, sin async runtime.
│
├─ qrush-bridge/            LEGO de transporte. Canal bounded + drenador
│                           engine + proyección DomainEvent -> señales/ViewModel.
│                           `workspace.rs`: presets, límites y DockAreaState
│                           como datos puros, sin vistas ni almacenamiento.
│
├─ qrush-infra-*/           LEGOS de infraestructura (1 puerto = 1 crate):
│   ├─ qrush-infra-store/     StorePort  (rusqlite)        [existe hoy: store.rs]
│   ├─ qrush-infra-container/ ContainerPort (uProot/proot) [F0.5]
│   ├─ qrush-infra-pty/       PtyPort (portable-pty)       [F1]
│   ├─ qrush-infra-fs/        FsPort + WatcherPort (notify)[F2]
│   ├─ qrush-infra-git/       VcsPort (gix lectura + CLI)  [F2]
│   └─ qrush-infra-lsp/       LspPort (async-lsp)          [F3]
│
├─ qrush-ui/                LEGO de diseño. tokens, iconos SVG, chrome
│                           (section_header, icon_button, empty_state), tema.
│                           Sin lógica: solo presentación reutilizable.
│
├─ qrush-feature-*/         LEGOS de funcionalidad/pantalla (vista tonta):
│   ├─ qrush-feature-activitybar/ apertura de paneles por PanelId
│   ├─ qrush-feature-explorer/    árbol del proyecto
│   ├─ qrush-feature-editor/      Editor principal + secundario
│   ├─ qrush-feature-terminal/    terminal PTY + extended keyboard
│   ├─ qrush-feature-search/      búsqueda AST local (demo)
│   ├─ qrush-feature-git/         control de código fuente (demo)
│   ├─ qrush-feature-assistant/   QRUSH IA (demo, sin backend)
│   ├─ qrush-feature-ubuntu/      Ubuntu Files (demo, sin rootfs)
│   ├─ qrush-feature-appearance/  Glass Studio y fondo
│   ├─ qrush-feature-settings/    preferencias del workspace
│   ├─ qrush-feature-debug/       spike uProot + log
│   ├─ qrush-feature-palette/     comandos del workspace
│   └─ qrush-feature-statusbar/   barra de estado
│
└─ qrush-app/               COMPOSICIÓN ROOT. Registro de legos, wiring,
                            `shell.rs`, `chrome.rs`, `workspace.rs` (DockArea,
                            comandos y Storage), `native_module`.
```

### Regla de dependencias (hacia adentro)

```
qrush-app ──► qrush-feature-* ──► qrush-ui ─┐
     │                                      │
     │            (vista solo lee proyecciones y emite comandos)
     │                                      │
     ├────────────► qrush-bridge ───────────┤
     │                                      ▼
     └────────────► qrush-core ◄──── qrush-infra-*
                          ▲
                     (nunca depende de nadie)
```

**Prohibido:** `qrush-core` → cualquier crate; `qrush-feature-*` → `qrush-infra-*`;
`qrush-feature-*` → `shell.rs`; `qrush-infra-*` → `qrush-ui`.

---

## 3. La vista tonta (contrato de una feature)

Cada feature expone **solo** un `Panel` y su **proyección**. El layout no sabe
nada más.

```rust
// qrush-core/src/view.rs — contratos de vista (estables)
pub trait Panel {
    fn id(&self) -> &'static str;
    fn title(&self) -> &'static str;
    /// Dibuja la proyección actual. No ejecuta nada: solo lee y emite comandos.
    fn render(&self, projection: &Projection, commands: &CommandSink) -> AnyElement;
}

/// Lo que la vista muestra (datos ya calculados por el núcleo/bridge).
pub enum Projection {
    Explorer(ExplorerProjection),
    Editor(EditorProjection),
    Terminal(TerminalProjection),
    // ...
}

/// Lo que la vista puede pedir (intenciones, no efectos).
pub enum Command {
    OpenFile(PathBuf),
    CloseFile(PathBuf),
    RunInTerminal(String),
    GitCommit { message: String },
    // ...
}
```

**Flujo en una sola dirección:**

```
Usuario toca → Command → núcleo/puerto → adaptador ejecuta
                                        │
                                        ▼
                              DomainEvent → bridge → Projection
                                                        │
                                                        ▼
                                              Panel::render (vista tonta)
```

La vista **nunca** llama `std::process`, `fs`, `gix`, `async-lsp` directamente:
eso vive en el lego de infra detrás de su puerto.

---

## 4. Cada lego es testeable y checkeable

| Lego | Chequeo | Test |
|---|---|---|
| `qrush-core` | `cargo check -p qrush-core` | `cargo test -p qrush-core` (puertos con mocks, PathMapper) |
| `qrush-infra-*` | `cargo check -p …` | `cargo test -p …` + **contract tests** del puerto |
| `qrush-bridge` | `cargo check` | test de proyección `DomainEvent → Projection` |
| `qrush-ui` | `cargo check` | snapshot/headless de chrome |
| `qrush-feature-*` | `cargo check` | `nsh test --filter "<feature>"` (headless por panel) |
| `qrush-app` | `nsh check` | `nsh test` (suite de integración) |

**Contract tests:** cada puerto trae en `qrush-core` una suite reusable
(`store_contract!`, `container_contract!`, …) que cualquier adaptador debe pasar
— así un reemplazo (uProot ↔ proot ↔ mock) demuestra que cumple el contrato.

**Regla de CI:** un lego solo se mergea si **su** chequeo y **sus** tests pasan;
la app solo se empaqueta si **toda** la matriz está verde.

---

## 5. Añadir / reemplazar un lego

**Añadir (ej. `qrush-feature-search`):**
1. `cargo new crates/qrush-feature-search --lib` + dependencias (`core`, `ui`).
2. Implementar `Panel` y su `Projection`/`Command` en `core` si no existen.
3. Test headless propio.
4. Registrar en `qrush-app` (una línea en el registro de paneles).

**Reemplazar (ej. uProot → proot):**
1. Nuevo crate `qrush-infra-container-proot` que implemente `ContainerPort`.
2. Pasar los **mismos contract tests**.
3. Cambiar **una línea** en el wiring de `qrush-app`. Nada más se toca.

**Reorganizar la interfaz:**
- Solo se edita `qrush-app/src/shell.rs` (o se crea `shell_v2.rs` y se cambia el
  `App` para usarlo). Las features **no se tocan**: el layout solo reubica
  `panel.render(...)`.

---

## 6. Versionamiento por lego

Cada crate tiene **su propia versión semver** y su `CHANGELOG.md`.

- **Núcleo (`qrush-core`)**: su versión = **versión del contrato**.
  - `0.x` → desarrollo; minor = nueva capacidad (puerto/evento/proyección),
    patch = fix sin cambiar contrato.
  - Al romper compatibilidad: subir minor y anotarlo en la matriz.
- **Legos**: versionan independiente (`qrush-infra-container 0.1.0`, …) y declaran
  con qué núcleo son compatibles en su `Cargo.toml` (`qrush-core = "0.1"`).
- **App**: su versión (en `nsh.json`) es la del producto; sube cuando cambia el
  conjunto de legos o el contrato.

### Matriz de compatibilidad (se mantiene aquí)

| Lego | Versión | Compatible con core | Estado |
|---|---|---|---|
| qrush-core | 0.1.0 | — | estable |
| qrush-bridge | 0.1.0 | 0.1 | estable (F0) |
| qrush-infra-store | 0.1.0 | 0.1 | estable (F0) |
| qrush-ui | 0.1.0 | 0.1 | estable (F0) |
| qrush-infra-container | — | 0.1 | F0.5 (spike) |
| qrush-infra-pty | — | 0.1 | F1 |
| qrush-infra-fs / git / lsp | — | 0.1 | F2 / F2 / F3 |
| qrush-feature-* | 0.1.0 | 0.1 | F0 (UI VS Code) |

### Tags y releases

- **Por lego (contrato/cambio grande):** tag `core/v0.2.0`,
  `container/v0.1.0` — disparan solo los tests de ese lego.
- **Por producto:** tag `v0.2.0` → CI completa + APK firmado + `latest.json`
  (updater), como ya funciona hoy.

---

## 7. Trazabilidad

El índice lego↔vista↔eventos↔puertos↔tests y los diagramas de comportamiento
están en **[`LEGO-TRAZABILIDAD.md`](./LEGO-TRAZABILIDAD.md)**. Cada lego tiene una
**ficha** con: propósito, API pública, archivos, eventos que emite/consume,
proyección, tests y versión. Esa ficha es la referencia para revisar y editar.

---

## 8. Estado de la extracción (2026-12-08)

Extracción mecánica ejecutada **sin cambio de comportamiento** (suite 4/4 verde):

- `qrush-ui`, `qrush-bridge`, `qrush-infra-store`, y las 6 features
  (`activitybar`, `explorer`, `editor`, `terminal`, `statusbar`, `palette`) ya son
  **crates independientes** que compilan y se chequean por separado.
- El **ViewModel** (`UiState`/`Shared`, señales NSH) vive en `qrush-bridge`:
  es quien proyecta eventos a señales. Las features (vista tonta) leen ese
  ViewModel y llaman sus métodos-comando (`open_file`, `close_file`, …).
  Dependencia real: `feature → qrush-bridge (ViewModel) + qrush-ui + core`.
- **Pendiente (siguiente iteración):** formalizar el trait `Panel` y los tipos
  `Projection`/`Command` en `qrush-core` (§3), de modo que `shell.rs` componga
  por interfaz y las features dejen de conocer el `UiState` concreto.

El índice lego↔vista↔eventos↔puertos↔tests y los diagramas de comportamiento
están en **[`LEGO-TRAZABILIDAD.md`](./LEGO-TRAZABILIDAD.md)**. Cada lego tiene una
**ficha** con: propósito, API pública, archivos, eventos que emite/consume,
proyección, tests y versión. Esa ficha es la referencia para revisar y editar.
