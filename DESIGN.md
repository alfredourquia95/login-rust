# QRUSH IDE — Motion Inventory

Inventario de movimiento por pantalla, tal como exige la skill `nsh`:
*"Before writing a screen's code, write its motion inventory in the app's DESIGN.md;
before finishing, verify every line in the running app."*

## Reglas globales (aplican a toda la app)

- **Reduced motion**: si el sistema solicita reduced motion, se omiten transiciones y springs; los estados de hover/press/focus se mantienen como cambio inmediato de color (no se elimina el feedback).
- **Touch target mínimo**: 48dp en todos los botones interactivos (Android). En touch mode la activity bar pasa a 56dp.
- **Focus visible**: anillo de 2px color `primary` en todo control enfocado por teclado.
- **Disabled**: opacidad 0.4, sin hover ni press, `disabled_style` gana sobre todo.
- **Hover**: fondo `accent()` (o `accent/30` en editor).
- **Press / active**: fondo `accent()` con `opacity(0.78)` o `0.75`.
- **Selected**: fondo `accent()` + borde `primary()`.
- **Todos los controles usan `qrush_ui::controls` o `qrush_ui::chrome`; ninguno importa `nsh/base` directamente.**

---

## 1. Title bar (`crates/qrush-app/src/chrome.rs`)

**Estado base**: barra fija de 56px, `sidebar()` con blur y alpha, borde inferior `border()`.

| Estado | Cambio | Tool / Token |
|---|---|---|
| Botón preset 1/2/3 | Hover: `bg → accent()`; Press: `bg → accent()/0.78`; Selected (preset activo): `bg → accent()`, borde `primary()` | `hover` / `active` / `selected_style` |
| Botón "Split" | Hover: `bg → accent()`; Press: `bg → accent()/0.78` | `hover` / `active` |
| Botón "Compilar" | Disabled (sin PTY): `opacity(0.5)`, sin hover; Habilitado: hover `bg → primary()/0.9` | `disabled` / `hover` |
| Icono command palette | Hover: `bg → accent()` | `hover` (vía `icon_button` de `qrush-ui::chrome`) |
| Fondo de barra | Cambia con `glass_alpha` y `glass_blur` (ajustes de apariencia) | `bg(move || ...)` + `backdrop_blur(px(...))` |

---

## 2. Activity bar (`crates/qrush-feature-activitybar/src/lib.rs`)

**Estado base**: barra vertical, 48dp (Auto) o 56dp (Touch), `sidebar()`, borde derecho `sidebar_border()`.

| Estado | Cambio | Tool / Token |
|---|---|---|
| Icon button (cada sección) | Hover: `bg → accent()`; Press: `bg → accent()/0.78`; Selected (sección activa): `bg → accent()`, icono `primary()` | `hover` / `active` / `selected_style` |
| Cambio de sección | Instantáneo (no hay transición de superficie; el cambio de panel se maneja en el dock) | — |
| Toque en mobile | 56dp target, mismo estado de hover/press | `size_12()` + `w(px(56.0))` |

---

## 3. Explorer (`crates/qrush-feature-explorer/src/lib.rs`)

**Estado base**: `tree()` de `qrush_ui::controls`, fondo `sidebar()`, items con `list_class("p-1")` e `item_class`.

| Estado | Cambio | Tool / Token |
|---|---|---|
| Tree item | Hover: `bg-sidebar-accent`; Selected: `selected:bg-sidebar-accent`; Focus visible: outline 2px `ring` | Clases de item (estáticas) |
| Expandir / colapsar carpeta | Instantáneo (el árbol NSH lo maneja nativamente) | `default_expanded` |
| Seleccionar archivo | `selected` vinculado a `active_file`; el editor correspondiente se monta | Señal de estado |
| Empty state | "No files open" centrado, `muted_foreground()` | `empty()` |

---

## 4. Editor (`crates/qrush-feature-editor/src/lib.rs`)

**Estado base**: pestañas de archivo, breadcrumbs, `editor()` de `qrush_ui::controls`.

| Estado | Cambio | Tool / Token |
|---|---|---|
| Tab de archivo | Hover: `bg → sidebar()`; Selected (archivo activo): `bg → editor_bg()`, texto `foreground()` | `bg(move || ...)` + `text_color(move || ...)` |
| Cerrar tab (X) | Hover: `bg → accent()`; Press: `bg → accent()/0.78` | `hover` / `active` (vía `icon_button`) |
| Split editor | Segundo panel se añade a la derecha; tab bar muestra ambos | `DockArea` split (en `workspace.rs`) |
| Breadcrumbs | Cambio de texto al cambiar archivo activo | `dynamic()` sobre señal |
| Empty editor | "QRUSH WORKSPACE" + "Select a file…" centrado, `muted_foreground()` | Vista estática |
| Editor content | Cambia al cambiar archivo; cursor parpadea (NSH terminal) | `editor()` con `value(move || ...)` |

---

## 5. Terminal (`crates/qrush-feature-terminal/src/lib.rs`)

**Estado base**: `terminal()` de `qrush_ui::controls`, fondo `editor_bg()`, scrollback 5000.

| Estado | Cambio | Tool / Token |
|---|---|---|
| Mostrar / ocultar panel | Aparece/desaparece instantáneamente; al mostrar, foco al terminal y resize (SIGWINCH) | `effect` + `after_answer` + `api.focus()` / `api.resize()` |
| Shell muerto | Banner rojo `accent()` con botón "Reiniciar"; `shell_restart` incrementa | `dynamic()` sobre señal |
| Teclado extendido (barra superior) | Tecla presionada: `bg → accent()`; Sticky Ctrl/Alt seleccionado: `border_color → primary()`, `bg → accent()` | `hover` / `active` / `selected_style` |
| Escribir carácter | Input inmediato al PTY; sticky modifier se consume tras una letra | `on_data` callback |
| Resize | `on_resize` guarda `terminal_size` y aplica al PTY | `spawn(async { pty.resize(...) })` |

---

## 6. Command palette (`crates/qrush-feature-palette/src/lib.rs`)

**Estado base**: overlay oculto (`None`) cuando `palette_open` es false; `absolute()`, `z_index(50)`, centrado.

| Estado | Cambio | Tool / Token |
|---|---|---|
| Abrir paleta | Crece desde centro (popup growing from trigger); `dynamic()` renderiza `Some(...)` | `dynamic(move || if palette_open.get() { Some(...) } else { None })` |
| Escribir filtro | Lista de comandos se filtra en tiempo real sin motion | `dynamic()` sobre señal de query |
| Seleccionar comando | Ejecuta acción, cierra paleta (`palette_open.set(false)`) | `on_press` |
| Cerrar paleta (X) | Se oculta inmediatamente | `palette_open.set(false)` |
| Item de comando | Hover: `bg → accent()`; Press: `bg → accent()/0.75` | `hover` / `active` |

---

## 7. Appearance / Glass Studio (`crates/qrush-feature-appearance/src/lib.rs`)

**Estado base**: scroll, `sidebar()`, opciones en filas.

| Estado | Cambio | Tool / Token |
|---|---|---|
| Opción blur / opacidad / mesh | Selected: `bg → accent()`, borde `primary()`; No seleccionado: `bg → sidebar()`, borde `border()` | `bg(move || ...)` / `border_color(move || ...)` |
| Cambio de preset mesh | Orbs de fondo aparecen/disaparecen inmediatamente (Puro: none; Mono: 2 orbs; Bruma: 4 orbs) | `ambient_background()` en `chrome.rs` |
| Guardar apariencia | Al cambiar blur/alpha/mesh/touch/terminal se persiste en `Storage` | `effect` en `workspace.rs` |

---

## 8. Git (`crates/qrush-feature-git/src/lib.rs`)

**Estado base**: solo lectura, todas las acciones deshabilitadas.

| Estado | Cambio | Tool / Token |
|---|---|---|
| Botón deshabilitado | `opacity(0.4)`, sin hover ni press | `disabled(true)` + `disabled_style` |
| Cambio de rama | Deshabilitado (pendiente de `VcsPort`) | `disabled(true)` |
| Hover en fila de cambio | `bg → accent()` (solo si no estuviera disabled; actualmente disabled gana) | `hover` / `disabled_style` |

---

## 9. Search (`crates/qrush-feature-search/src/lib.rs`)

**Estado base**: filtro de símbolos sobre datos de muestra.

| Estado | Cambio | Tool / Token |
|---|---|---|
| Botón filtro (Todos/Funciones/Tipos) | Selected: `bg → accent()`, borde `primary()`; No seleccionado: `bg → background()`, borde `border()` | `selected_style` / `border_color(move || ...)` |
| Input de búsqueda | Focus: borde `primary()`, outline 2px; Hover: borde `primary()` | `focus` / `hover` / `focus_visible` |
| Fila de símbolo | Hover: `bg → accent()`; Press: `bg → accent()/0.75` | `hover` / `active` |
| Sin resultados | "Sin símbolos para este filtro" + botón "Limpiar filtro" | `empty_results()` |
| Cambio de filtro | Resultados se reemplazan instantáneamente (sin motion) | `dynamic()` sobre señal |

---

## 10. Ubuntu Files (`crates/qrush-feature-ubuntu/src/lib.rs`)

**Estado base**: vista de diseño, datos de muestra, sin acceso al rootfs.

| Estado | Cambio | Tool / Token |
|---|---|---|
| Botón vista Grid/Lista | Selected: `bg → accent()`, borde `primary()` | `selected_style` |
| Entrada (archivo/carpeta) | Selected: borde `primary()`; Hover: `bg → accent()` | `selected` / `hover` |
| Navegar a carpeta | `path` cambia; lista se reconstruye con hijos de esa ruta | `dynamic()` sobre señal |
| Mostrar ocultos | Entradas ocultas aparecen/desaparecen | `show_hidden` señal |
| Nueva carpeta / Papelera | Deshabilitados (pendiente de backend Ubuntu) | `disabled(true)` |

---

## 11. Status bar (`crates/qrush-feature-statusbar/src/lib.rs`)

*(Pendiente de inspección del archivo; agregar cuando se revise.)*

---

## 12. Workspace dock (`crates/qrush-app/src/workspace.rs`)

**Estado base**: `dock_area()` de `qrush_ui::controls` (vía `nsh_base` directamente en el shell; pendiente de wrapear).

| Estado | Cambio | Tool / Token |
|---|---|---|
| Aplicar preset 1/2/3 | Layout cambia instantáneamente; terminal visible si preset >= 2 | `preset_layout()` + `layout_revision` |
| Abrir / cerrar panel | Panel aparece en su placement (izquierda/centro/derecha) | `api.add_panel` / `api.close_panel` |
| Split editor | Segundo editor aparece a la derecha del primero | `api.split_at` |
| Terminal layout side/half/full | Terminal se reposiciona; `toggle_zoom` para full | `execute_command()` |
| Arrastre de divisoria | Layout se guarda en `Storage` en `on_layout_change` | `on_layout_change` |
| Zoom terminal | Terminal ocupa todo el grupo; `terminal_layout` pasa a Full | `on_zoom_change` |

---

## Verificación pendiente

Cada línea de este inventario debe verificarse en la app corriendo (`nsh run` en desktop y `--target android`) antes de dar la tarea por terminada. Falta:
- [ ] Verificar title bar en desktop y Android
- [ ] Verificar activity bar hover/press/selected
- [ ] Verificar explorer expandir/colapsar/seleccionar
- [ ] Verificar editor tabs, split, breadcrumbs
- [ ] Verificar terminal mostrar/ocultar, teclado extendido, resize
- [ ] Verificar command palette abrir/filtrar/cerrar
- [ ] Verificar appearance opciones y persistencia
- [ ] Verificar search filtro y vacíos
- [ ] Verificar ubuntu grid/lista y navegación
- [ ] Verificar reduced motion
