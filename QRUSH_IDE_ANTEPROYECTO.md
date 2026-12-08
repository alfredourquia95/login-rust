# QRUSH IDE — ANTEPROYECTO (v4)

> Cambios v3 → v4 (sesión de revisión profunda, 8-dic-2026): correcciones
> verificadas contra el código fuente de NSH 0.8.1 y las librerías citadas.
> Cada corrección cita su fuente. Detalle en Anexo A.

## 1. VISIÓN

**QRUSH IDE**: IDE Rust-first que corre en una tablet Android (Helio G99, 8 GB RAM).
Editor con LSP real, terminal con contenedor Linux (Alpine) para compilar y ejecutar
cualquier stack (Rust, Python, Go, Node), Git completo con push, mini-apps (DB
SQLite, Docker/Podman, SQL del proyecto, gestión de artefactos Android). UI nativa
con **NSH 0.8.1 (Rust puro, sin QuickJS)**. Actualización OTA desde GitHub Releases.
Benchmark-first: `nsh new --template` → workspace → feature → benchmark medible.

## 2. RESTRICCIONES DURAS

| Restricción | Impacto |
|---|---|
| 8 GB RAM | LSP ligero; un solo servidor a la vez; priorizar gestión de memoria |
| Helio G99 (2×A76+6×A55, Android 13–15) | Nada de JIT; benchmarks reales en esta tablet |
| Sin root | Contenedor Linux vía uProot (proot fallback), zero-ptrace, sin PTRACE |
| APK externo sin Play Store | Self-signed APK + updater NSH + download intent |
| NSH 0.8.1 puro (Sin QuickJS) | Todo el dominio en Rust; las señales corren en el engine |
| Firma keystore propia | Self-signed release desde el día 1; updater exige misma firma |
| Sin `gitstatus` (GPL-3.0) | Status con `gix-status`; push con git CLI en contenedor |
| Sin Gradle | `nsh package --target android` (aapt2 + d8 + zipalign + apksigner) |

## 3. ARQUITECTURA — HEXAGONAL / CLEAN ARCHITECTURE

> Inspirado en Nushell (crates separados por responsabilidad), Helix
> (dominio de texto en `helix-core` sin UI), Zed (core/engine desacoplado
> de GPUI). NSH aporta la capa de plataforma y componentes; QRUSH añade su
> propia capa de dominio y puertos.

### 3.1. Capas

```
crates/
├─ qrush-core/        # DOMINIO (Rust puro, sin NSH, sin IO, sin Android)
│                     # Entidades, eventos, puertos (traits), value objects.
├─ qrush-infra/       # ADAPTADORES: uProot, pty, fs, notify, git, lsp, store.
│                     # Implementa los puertos de qrush-core. Sí conoce Android/NSH.
├─ qrush-bridge/      # PUENTE dominio ↔ NSH (traduce DomainEvent ↔ señales NSH).
│                     # Suscripciones con lifecycle: se cierran al cerrar componente.
├─ qrush-ui/          # COMPONENTES estilizados + editor ligero (wrapper sobre nsh).
│                     # Theme tokens, status bar, tree, extended keyboard.
└─ qrush-app/         # COMPOSITION ROOT: layout, dock/split, monta componentes.
```

**Regla de dependencias (hacia adentro):**
`qrush-app` → `qrush-ui` → `qrush-bridge` → `qrush-core` ← `qrush-infra`.
`qrush-core` no conoce NSH ni Android. `qrush-infra` nunca es importado por la UI.

### 3.2. Estructura visual (VS Code)
```
ActivityBar 48dp │ SideBar 240–360dp resizable │ EditorPane (tabs + breadcrumbs)
StatusBar 24dp: branch · LSP · errores/warnings · Ln/Col · lenguaje
PanelTerminal inferior con drag handle
Command palette centrado ~560dp, fuzzy search
```
- Tema Dark+ por defecto, `theme.json` con tokens (`git-modified` #E2C08D, etc.).
- Fuente JetBrains Mono embarcada (offline).
- **Touch**: transiciones 150–200 ms, targets 48 dp, editor 14–16 sp.
- **Command palette**: fuzzy + grupos + atajos.
- **Accesibilidad**: focus visible y reduced motion (soporta touch + teclado USB/BT).

### 3.3. Dominio (en `qrush-core`)

```
Session/Workspace/Tab/Document/Diagnostic/TerminalSession/MiniAppInstance/GitRepo
DomainEvent: ContainerReady, PtyOutput, FsChanged, GitStatusUpdated,
             LspDiagnostics, LspCompletion, BuildProgress, ToastRequested
```

### 3.4. Puertos (traits en `qrush-core`, implementados en `qrush-infra`)

```
ContainerPort  # uProot exec, bootstrap, estado
PtyPort        # portable-pty: spawn shell, write, resize
FsPort         # std::fs: read/write/mkdir/delete
WatcherPort    # notify + debouncer (host-side, no /sdcard)
VcsPort        # gix-status (read) + git CLI via ContainerPort (write)
LspPort        # async-lsp: didOpen/change/completion/diagnostics
StorePort      # sesión y cache en rusqlite (WAL, busy_timeout)
```

## 4. FLUJO DE DATOS (engine thread light)

```
Usuario → comando (signal) → puerto → adaptador (background thread)
                                      │
                                      ▼
                              DomainEvent → canal → proyección a señales NSH
                                                        │
                                                        ▼
                                              UI actualiza (reactive)
```
- Un solo canal de eventos (`bounded 256`) + drenador coalesced (anti-jank).
- Background threads: tokio current_thread para LSP; threads para git/pty/fs.
- El drenador coalesca eventos antes de actualizar señales → sin jank.
- Spike F0 (riesgo R1): contador async que cruza puente tokio↔NSH sin bloqueo.

## 5. ESTRATEGIA DE TRABAJO POR FASES

| Fase | Objetivo | Entregable medible |
|---|---|---|
| **0. Cimientos** | Workspace, puertos, tokens, CI verde | `nsh test` pasa, spike F0 funciona, APK en la tablet |
| **1. Terminal + Contenedor** | uProot bootstrap + PTY | bash en la tablet, cargo hello-world dentro del contenedor |
| **2. Archivos + Git** | Tree real, status, commit/push | `git clone` + commit + push desde la tablet |
| **3. Editor + LSP** | LSP con diagnostics/completion | rust-analyzer responde <1s en archivo de 500 líneas |
| **4. Miniapps** | DB SQLite + limpieza `target/` | Explorar SQLite, borrar target y liberar espacio |
| **5. Robustez Android** | FGS, wake lock, install intent | Container sigue vivo al background; APK se actualiza OTA |
| **6. CI/CD** | Ciclo completo CI→updater | Editar en tablet → push → CI → OTA en la misma tablet |

## 6. RIESGOS Y MITIGACIONES

| Riesgo | Prob | Impacto | Mitigación | Spike |
|---|---|---|---|---|
| R1: Puente tokio↔NSH no existe o bloquea engine | Media | Alto | `spawn` NSH + canal bounded; spike F0 con contador | F0 |
| R2: Editor NSH sin API para LSP/multi-cursor | Media | Alto | Auditar `nsh-base` Editor; si falta, `input()` multiline | F3 |
| R3: uProot no funciona en APK NSH sin Gradle | Alta | **Crítico** | `libuproot.so` en `jniLibs` (W^X); fallback proot | F0.5 |
| R4: rust-analyzer descarga no funciona | Baja | Medio | Descargar binario en bootstrap; verificar `--version` | F3 |
| R5: LSP consume toda la RAM (8 GB) | Media | Alto | Un solo LSP; limitar workers RA; medir RSS | F3 |
| R6: API de NSH cambia entre versiones | Media | Medio | Pinear `=0.8.1`; `cargo update` deliberado | Siempre |
| R7: Container muere al background (FGS) | Alta | Alto | FGS tipo `specialUse`/`dataSync` vía jni | F5 |
| R8: Phantom process killer mata procesos | Media | Alto | Límite de hijos; monitorear con `ps` | F5 |
| R9: Bootstrap descarga lenta (3 MB rootfs) | Baja | Bajo | Progreso visible; reintento; espejos | F1 |
| R10: APK sin firmar no se actualiza | Alta | Alto | Keystore release desde F0; secrets en CI | F0 |

## 7. ROLES DE AGENTES

- **Kimi K3.1 Pro** (implementador): arquitectura, código, tests, CI.
- **Alfredo** (diseñador visual): tokens, temas, layout, UX touch.
- **Revisor independiente**: audita fuentes, detecta alucinaciones de API, riesgos.
- **NSH skill**: referencia de componentes y comandos `nsh`.

## 8. CRITERIOS DE ACEPTACIÓN GLOBALES

- Arranque en frío < 2s en Helio G99.
- Typing en editor < 30 ms (sin jank perceptible).
- `git push` funciona con PAT y SSH.
- `cargo build` hello-world dentro del contenedor < 60s.
- APK se actualiza OTA desde GitHub Releases con la misma firma.
- `nsh test` verde en CI en cada push a `main`.

## ANEXO A — Correcciones verificadas (fuentes)

- `gix-status` no tiene push: push vía git CLI en contenedor (PAT/SSH).
- `gitstatus` (romkatv) es GPL-3.0: no usar; status con `gix-status`.
- El runner de `nsh test` usa perfil `runner`: tunear con `CARGO_PROFILE_RUNNER_*`.
- `par-term` no depende de libpython del sistema: PTY sin Python.
- `notify` watcher corre host-side (no en `/sdcard`).
- NSH editor soporta syntect con ~50 lenguajes; API de Editor auditada en F3.
