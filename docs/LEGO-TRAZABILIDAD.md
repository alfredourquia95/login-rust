# QRUSH IDE — Guía de trazabilidad por LEGO

> Para revisar y editar: cada región de pantalla, cada evento y cada archivo
> se puede seguir de punta a punta. Si tocas un lego, aquí ves qué más se
> entera (respuesta: solo su contrato).

Relacionado: [`LEGO-ARQUITECTURA.md`](./LEGO-ARQUITECTURA.md) (contratos y versiones).

---

## 1. Diagrama de dependencias (quién conoce a quién)

```mermaid
graph TD
    subgraph Núcleo estable
        CORE[qrush-core<br/>puertos · DomainEvent · Projection · PathMapper]
    end

    APP[qrush-app<br/>composición · shell.rs]
    BRIDGE[qrush-bridge<br/>canal + drenador + proyección]
    UI[qrush-ui<br/>tokens · iconos · chrome]

    subgraph Features vista tonta
        FEXP[qrush-feature-explorer]
        FED[qrush-feature-editor]
        FTERM[qrush-feature-terminal]
        FSB[qrush-feature-statusbar]
    end

    subgraph Infra intercambiable
        STORE[qrush-infra-store]
        CONT[qrush-infra-container]
        PTY[qrush-infra-pty]
        FS[qrush-infra-fs]
        GIT[qrush-infra-git]
        LSP[qrush-infra-lsp]
    end

    APP --> FEXP & FED & FTERM & FSB
    APP --> BRIDGE
    APP --> STORE & CONT & PTY & FS & GIT & LSP
    FEXP & FED & FTERM & FSB --> UI
    FEXP & FED & FTERM & FSB --> CORE
    BRIDGE --> CORE
    UI --> CORE
    STORE & CONT & PTY & FS & GIT & LSP --> CORE

    style CORE fill:#007acc,color:#fff
```

**Lectura:** todas las flechas apuntan al núcleo. El núcleo no apunta a nadie.
Un lego de infra y uno de feature con el mismo nombre (ej. git) **no se conocen**:
se comunican por `ContainerPort`/`VcsPort` + `DomainEvent`.

---

## 2. Diagrama de comportamiento (un comando, de punta a punta)

Ejemplo real: tocar un archivo en el explorador.

```mermaid
sequenceDiagram
    actor U as Usuario (tablet)
    participant V as feature-explorer (vista tonta)
    participant C as qrush-core (Command)
    participant P as FsPort / adaptador
    participant E as DomainEvent
    participant B as qrush-bridge
    participant Pr as Projection
    participant ED as feature-editor

    U->>V: tap en "lib.rs"
    V->>C: Command::OpenFile(path)
    C->>P: read_file(path) [en background]
    P-->>E: DomainEvent::FsChanged / contenido
    E->>B: canal bounded (try_send)
    B->>B: drenador set_interval(16ms) coalesca
    B->>Pr: actualiza EditorProjection { tabs, activo, texto }
    Pr-->>ED: render(projection)
    ED-->>U: tab "lib.rs" + breadcrumbs + código
```

**Regla de oro visible en el diagrama:** la vista (izquierda) nunca habla con el
adaptador (derecha); solo con `Command` y `Projection`.

---

## 3. Mapa visual: región de pantalla → lego → archivo → test

```
┌───────────────────────────────────────────────────────────────┐
│ A │ S (SideBar)        │ E (EditorPane: tabs + breadcrumbs)   │
│ c │  EXPLORER / SEARCH │  lib.rs · main.rs                    │
│ t │  ▾ crates          │  ────────────────────────────────    │
│ i │    qrush-core      │  crates > qrush-core > src > lib.rs  │
│ v │    qrush-app       │  [ código con highlight ]            │
│ i │                    │                                      │
│ t │                    ├───────────────────────────────────────┤
│ y │                    │ T (Terminal)                         │
│   │                    │  TERMINAL                       [x]  │
├───┴────────────────────┴───────────────────────────────────────┤
│ B (StatusBar): main · 0 · 0 · LSP:off · bridge N · rust        │
└───────────────────────────────────────────────────────────────┘
```

| Región | Lego (crate) | Archivo principal | Proyección | Test headless |
|---|---|---|---|---|
| **A** ActivityBar | `qrush-feature-activitybar` | `src/lib.rs` | `activity`, `focused_panel`, `terminal_visible` | abre paneles por ID |
| **S** Explorer | `qrush-feature-explorer` | `src/lib.rs` | `files`, `active_file` | abrir `Cargo.toml` |
| **E** Editor principal | `qrush-feature-editor` | `src/lib.rs` | `open_files`, `active_file`, `documents` | documento y breadcrumbs |
| **E2** Editor secundario | `qrush-feature-editor` | `src/lib.rs` | `secondary_file`, `focused_editor` | split monta `Editor 2` |
| **T** Terminal | `qrush-feature-terminal` | `src/lib.rs` | `terminal_visible`, `terminal_layout`, PTY | toggle y layouts |
| Search | `qrush-feature-search` | `src/lib.rs` | query/filtro local + datos demo | filtro combina texto/tipo |
| Git | `qrush-feature-git` | `src/lib.rs` | datos demo; acciones disabled | no ejecuta Git |
| QRUSH IA | `qrush-feature-assistant` | `src/lib.rs` | modo/borrador local + datos demo | abre desde ActivityBar |
| Ubuntu Files | `qrush-feature-ubuntu` | `src/lib.rs` | path/selección/vista local demo | no toca rootfs |
| Appearance | `qrush-feature-appearance` | `src/lib.rs` | `glass_blur`, `glass_alpha`, `mesh_preset` | cambia preferencias reales |
| Settings | `qrush-feature-settings` | `src/lib.rs` | presets, `touch_mode` | aplica comandos |
| Debug | `qrush-feature-debug` | `src/lib.rs` | `run_spike`, `spike_log` | conserva spike uProot |
| **B** StatusBar | `qrush-feature-statusbar` | `src/lib.rs` | `bridge_ticks`, archivo y panel activo | "bridge N" |
| Overlay palette | `qrush-feature-palette` | `src/lib.rs` | `palette_open`, query | filtra comandos |
| Layout/persistencia | `qrush-app` + `qrush-bridge` | `workspace.rs` | `DockAreaLayout`, `WorkspaceCommand` | presets 1–3 y round-trip JSON |

**Hoy (extracción ejecutada)** cada feature es un crate real en
`crates/qrush-feature-*/src/lib.rs` y compila por separado. El ViewModel
(`UiState`/`Shared`) está en `qrush-bridge`; las features lo leen (vista tonta)
y emiten sus comandos (`open_file`, `close_file`, toggles).

---

## 4. Fichas de lego (plantilla + las ya activas)

Cada lego tiene una ficha. Al crear uno, copia la plantilla al final.

### qrush-core (NÚCLEO)
- **Propósito:** contratos. Nada de IO ni NSH.
- **API pública:** `ContainerPort`, `PtyPort`, `FsPort`, `WatcherPort`, `VcsPort`,
  `LspPort`, `StorePort`; `DomainEvent`; `Projection`; `Command`; `PathMapper`.
- **Archivos:** `crates/qrush-core/src/{ports,events,path_mapper,error}.rs`.
- **Emite/consume:** define `DomainEvent` (no lo produce ni consume).
- **Tests:** `cargo test -p qrush-core` (5 PathMapper + contract suites).
- **Versión:** 0.1.0 (contrato).

### qrush-bridge
- **Propósito:** mover `DomainEvent` del background al engine y proyectarlo.
- **API:** `event_sender()`, `start(&UiState)`, proyección a señales.
- **Archivo:** `crates/qrush-app/src/bridge.rs` (se extrae a `qrush-bridge`).
- **Eventos:** consume **todos** los `DomainEvent`; produce `Projection`.
- **Tests:** proyección `DomainEvent → Projection` + spike F0 (`bridge 2`).
- **Invariante:** **por engine, sin `Once` global.**

### qrush-infra-store
- **Puerto:** `StorePort`. **Impl:** rusqlite (WAL + busy_timeout).
- **Archivo:** `crates/qrush-infra/src/store.rs` → `qrush-infra-store`.
- **Tests:** `cargo test` (set/get/delete) + `store_contract!`.
- **Versión:** 0.1.0.

### qrush-ui (design system)
- **Propósito:** tokens, iconos SVG, chrome. Sin lógica.
- **API:** `tokens::*`, `icons::*`, `chrome::{section_header, icon_button, empty_state}`.
- **Archivos:** `crates/qrush-app/src/ui/*` → `qrush-ui`.
- **Tests:** headless de chrome; regla: ningún color hex fuera de `theme.json`.

### qrush-feature-explorer / editor / terminal / statusbar
- **Propósito:** vistas tontas de cada región (ver §3).
- **API:** `Panel { id, title, render }` + su `Projection`/`Command`.
- **Eventos que consumen (vía proyección):** explorer `FsChanged`;
  editor `LspDiagnostics`, `FsChanged`; terminal `PtyOutput`;
  statusbar `GitStatusUpdated`, `BuildProgress`.
- **Tests:** uno por región (`nsh test --filter "<feature>"`).

### qrush-infra-container (F0.5, spike)
- **Puerto:** `ContainerPort`. **Impl candidata:** uProot como proceso hijo
  (`include_bytes!` del binario, ver `FASE-0.5-UPROOT.md`).
- **Emite:** `ContainerReady`, `BuildProgress`.
- **Contract test:** `container_contract!` (bootstrap + `exec("echo")`).
- **Decisión pendiente:** uProot ↔ proot ↔ no-go (W^X en Helio G99).

---

### Plantilla de ficha (copiar al crear un lego)

```
### <nombre-del-lego>
- Propósito:
- Puerto/Contrato que implementa:
- API pública:
- Archivos:
- Eventos que emite / consume:
- Proyección (si es feature):
- Tests (comando exacto):
- Versión / compatible con core:
- Dueño del área:
```

---

## 5. Cómo revisar o editar un lego (checklist)

1. Localiza su **ficha** (§4) y su región (§3) si es visual.
2. Edita **solo sus archivos**. Si necesitas tocar el contrato (`qrush-core`),
   para: eso afecta a todos → subir versión del núcleo y revisar la matriz.
3. Corre **su** test (comando en la ficha), no toda la suite.
4. Si es un reemplazo: pasa los **contract tests** del puerto.
5. Antes de push: `nsh test` (integración) + CI verde.
6. Actualiza su ficha (versión, API) y `avance` si cierra una fase.
