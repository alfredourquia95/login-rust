//! Run & Debug panel: the existing uProot spike and its live event log.

use qrush_ui::controls::button;
use nsh_core::prelude::*;

use qrush_bridge::panel::Panel;
use qrush_bridge::state::Shared;
use qrush_ui::chrome::section_header;
use qrush_ui::tokens;

pub fn debug_panel(state: &Shared) -> impl IntoElement {
    let st = state.clone();
    let spike_log = state.spike_log;

    view()
        .flex_1()
        .flex_col()
        .bg(|| tokens::sidebar())
        .child(section_header("RUN AND DEBUG"))
        .child(
            view().p_2().child(
                button()
                    .on_press(move || (st.run_spike)(&st))
                    .accessibility_label("Run uProot spike")
                    .h(px(48.0))
                    .px_3()
                    .rounded_md()
                    .bg(|| tokens::primary())
                    .child(
                        text("Run uProot spike")
                            .text_sm()
                            .text_color(|| tokens::primary_foreground()),
                    ),
            ),
        )
        .child(scroll().flex_1().child(dynamic(move || {
            let lines = spike_log.get();
            view()
                .flex_col()
                .p_2()
                .gap_1()
                .children(lines.into_iter().map(|line| {
                    text(line)
                        .text_xs()
                        .text_color(|| tokens::foreground())
                        .into_element()
                }))
        })))
}

pub struct DebugPanel;

impl Panel for DebugPanel {
    fn id(&self) -> &'static str {
        "debug:main"
    }
    fn title(&self) -> &'static str {
        "Run & Debug"
    }
    fn render(&self, state: &Shared) -> AnyElement {
        debug_panel(state).into_element()
    }
}
