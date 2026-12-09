# Fase 0.5 — Spike uProot (Riesgo R3, existencial)

**Objetivo:** responder con una medición en la Helio G99 si QRUSH puede ejecutar
un contenedor Linux dentro del APK NSH, **antes** de invertir en F1 (terminal),
F2 (git) y F3 (LSP). Si no ejecuta, el proyecto se replantea aquí, barato.

## Hallazgos de la investigación (2026-12-08)

1. **uProot es un binario CLI, no una librería.** El README de `wahyuzero/uproot`
   documenta `./uproot -r ./rootfs -0 -- /bin/sh`, `uproot-distro`, capas
   `--upper`/`--ephemeral`. **No documenta `libuproot.so`, API C, JNI ni AAR.**
   El anteproyecto asumía una librería enlazable: hay que tratarlo como
   **proceso hijo** (`std::process::Command`), como Termux con proot.
   - ELF estático ~577 KB, `aarch64`, sin dependencias. MPL-2.0 (compatible).
   - Probado Android 6–14 (MediaTek incluido, 4 KB pages); Android 15/16 KB pendiente.
2. **El APK NSH contiene `libnsh.so`** compilado con nuestro crate; se construye
   sin Gradle con las build-tools del SDK. La doc de NSH **no documenta jniLibs
   propios ni assets arbitrarios ni exec** — no dependemos de ello (ver estrategia).
3. **La trampa real es W^X (Android 10+):** ejecutar **código descargado** en
   runtime está bloqueado; ejecutar **código incluido en el APK** está permitido.
   Por eso el binario y el rootfs deben ir **dentro del APK**, no descargarse.

## Estrategia (independiente de NSH)

`include_bytes!()` del binario `uproot` (y del tar de Alpine) dentro de
`libnsh.so`. En el primer arranque se escriben a `filesDir`, se les da permiso
y se ejecutan con `std::process::Command`. Al ir **firmados dentro del APK**,
no son "código descargado" → esquivamos W^X por diseño.

```
assets/uproot           (binario aarch64, ~577 KB, en el crate)
assets/alpine.tar.gz    (minirootfs aarch64, ~3 MB)
       │ include_bytes!
       ▼
libnsh.so ── primer arranque ──► filesDir/bin/uproot  (chmod 755)
                                 filesDir/rootfs/     (untar Alpine)
                                 filesDir/alpine.tar.gz
```

## Preguntas que el spike responde (medibles)

| # | Pregunta | Éxito |
|---|---|---|
| P1 | ¿`Command` ejecuta un binario incluido en el APK? | `uproot --version` devuelve salida |
| P2 | ¿uProot arranca Alpine y ejecuta dentro del contenedor? | `uproot -r rootfs -0 -- /bin/echo QRUSH_OK` imprime `QRUSH_OK` |
| P3 | ¿targetSdk del APK NSH y bloqueo W^X real? | documentado; si P1/P2 fallan, capturar errno exacto |
| P4 | ¿Cuánto tarda el bootstrap (untar) sin bloquear UI? | medido en ms, en hilo background vía bridge |

## Pasos

1. **Conseguir artefactos**: binario `uproot` aarch64 (release oficial o build
   con `clang`/`lld`/`make` cruzado) y `alpine-minirootfs` aarch64 (~3 MB).
   Guardarlos en `crates/qrush-app/assets/` y verificar `file` = ELF aarch64.
2. **`ContainerPort` (primera implementación en `qrush-infra`)**: `UprootContainer`
   con `bootstrap()` (escribe binario + untar rootfs, preservando symlinks) y
   `exec(command)` vía `std::process::Command`. Emite `DomainEvent::ContainerReady`
   y `BuildProgress` con la salida, por el bridge ya validado en F0.
3. **Pantalla de spike en `qrush-app`** (feature/panel debug): botón
   **"Run uProot spike"** que lanza P1→P2 en background y muestra
   stdout/stderr/errno y tiempos en el panel terminal o un log en pantalla.
4. **`nsh test`**: test de unidad del `ContainerPort` con un mock del FS/exec
   (el dominio no ejecuta nada); el test de integración real es en la tablet.
5. **APK firmado vía CI** → instalar en la Helio G99 → pulsar el botón →
   leer resultado (y `logcat` propio si hace falta).
6. **Registrar resultado** en este documento y en memoria (`avance.md`):
   P1/P2/P3/P4 con valores reales y decisión **go / no-go / fallback proot**.

## Resultados (2026-12-08)

### Artefactos conseguidos (verificados con `file`)
- `crates/qrush-infra-container/assets/uproot-aarch64` — ELF aarch64 estático, 590 KB (release `wahyuzero/uproot@latest`).
- `crates/qrush-infra-container/assets/uproot-x86_64` — ELF x86_64 estático, 721 KB.
- `alpine-aarch64.tar.gz` (3.97 MB) y `alpine-x86_64.tar.gz` (3.65 MB) — Alpine minirootfs **3.22.1**.
- **Decisión:** los 4 assets se commitean (~9 MB) para que CI compile `include_bytes!` de forma reproducible sin descargas extra.

### En host (Linux x86_64 de desarrollo)
- **Bootstrap: OK** — el crate escribe el binario (chmod 755) y extrae el rootfs preservando symlinks (busybox presente). 4/4 tests unitarios.
- **Exec: SIGILL** — el binario precompilado x86_64 muere con "Illegal instruction" en ESTA máquina (CPU del host sin las instrucciones con que se compiló). **No aplica al binario aarch64 de la tablet.** Por eso el test de integración real es en el dispositivo, no en host.

### En la Helio G99 (resultado de Alfredo, 2026-12-09)
- [x] P3: work dir `/data/data/com.alfredourquia.qrush/uproot` **escribible** ✓
- [x] Bootstrap: **OK** (binario + rootfs extraídos) ✓
- [ ] P1: exec del binario incluido en el APK → **FALLÓ: `Permission denied (os error 13)`**
- [ ] P2: `QRUSH_OK` en pantalla → pendiente tras el fix
- [ ] P4: tiempo de bootstrap → pendiente

**Diagnóstico (confirmado en dispositivo):** Android 10+ (targetSdk 29+) bloquea
`execve()` desde el home de la app (`/data/data/<pkg>`) con `EACCES` — la
restricción W^X. El bootstrap funcionaba; lo bloqueado era *dónde* se ejecutaba.

### ✅ RESULTADO FINAL (2026-12-09, Helio G99, commit fdff511): **GO**

Tras el fix de `nativeLibraryDir`, el log del spike en la tablet fue:

```
work dir: /data/data/com.alfredourquia.qrush/uproot
bootstrap: OK
exec: /bin/echo QRUSH_OK inside the container...
exit code: Some(0)
stdout: QRUSH_OK
container ready: alpine
```

**P1 ✓ exec del binario incluido en el APK · P2 ✓ `QRUSH_OK` · P3 ✓ work dir
escribible.** El contenedor Linux (uProot + Alpine 3.22.1) **ejecuta dentro del
APK NSH en Android, sin root y sin Gradle**. El riesgo existencial R3 queda
**RESUELTO**. Se avanza a Fase 1 (PTY real con `portable-pty`) y se añade Ubuntu
como segunda distro.
- `uproot` viaja como **`lib/arm64-v8a/libuproot.so`** dentro del APK y se ejecuta
  desde **`nativeLibraryDir`** (el único directorio app-data ejecutable en
  targetSdk 29+), resuelto leyendo `/proc/self/maps` (directorio de `libnsh.so`).
- El **rootfs sigue en filesDir**: uProot carga los binarios invitados en
  user-space (virtualización de syscalls), así que la restricción solo aplicaba al
  `execve(uproot)` inicial.
- CI inyecta `libuproot.so` en el APK (`zip`) + `zipalign` + `apksigner` con el
  keystore de release. Sin Gradle.

### Nota de implementación
- El spike vive en `qrush-app/src/spike.rs` (wiring); la UI es la sección Run & Debug del sidebar (`qrush-feature-explorer`), que solo invoca `state.run_spike` y muestra el log proyectado por el bridge. `Rc<UiState>` no es `Send`, así que el thread del spike usa solo el canal de eventos.
- NSH no expone `filesDir` público; el spike usa `/data/data/<pkg>` (producción: JNI).

## Criterios de aceptación

- **Go:** `QRUSH_OK` visible en la app en la tablet (P2) y bootstrap < ~10s.
- **Fallback:** si P1 funciona pero P2 no, probar **proot** por el mismo
  `ContainerPort` (mismo mecanismo de binario incluido) y comparar.
- **No-go (documentado):** si ni uProot ni proot ejecutan por W^X/targetSdk,
  investigar ajustar `targetSdkVersion` en `nsh.json` o la vía `libuproot.so`
  compilada desde fuente (más costosa) antes de seguir con F1.

## Archivos a tocar

- `crates/qrush-infra/src/container.rs` (nuevo) + `lib.rs` (export).
- `crates/qrush-app/src/features/` panel de spike + `shell.rs` (entrada debug).
- `crates/qrush-app/assets/` (binario + rootfs, **no se commitean binarios
  grandes sin decidir**: evaluar `include_bytes!` vs descarga firmada del release).
- `docs/FASE-0.5-UPROOT.md` (resultados).

## Notas / riesgos

- **Tamaño APK:** +~4 MB por binario+rootfs comprimidos — aceptable.
- **No commitear el binario/rootfs al repo** si se opta por descargarlos en CI;
  en ese caso `include_bytes!` los lee de un path generado por el build.
- **Phantom process killer (R8)** y **FGS (R7)** no se prueban aquí; son F5.
  El spike es solo "¿exec funciona en el dispositivo?".
