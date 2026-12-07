use nsh_core::prelude::*;
use nsh_base::{input, button};

#[native_module("login-rust/native")]
fn native(registry: &mut Registry) {
    registry.register::<App>();
}

#[component]
pub fn App() -> impl IntoElement {
    view()
        .flex_1()
        .items_center()
        .justify_center()
        .bg_linear(deg(135.0))
        .gradient_from(rgb(0x6366F1))
        .gradient_to(rgb(0xEC4899))
        .child(
            view()
                .flex_col()
                .gap_6()
                .p_10()
                .rounded_3xl()
                .bg(rgba(0xFFFFFF1A))
                .border_1()
                .border_color(rgba(0xFFFFFF33))
                .shadow_2xl()
                .backdrop_blur(px(24.0))
                .w_full()
                .max_w(px(480.0))
                .child(
                    view()
                        .flex_col()
                        .gap_6()
                        .child([
                            // Encabezado
                            view()
                                .flex_col()
                                .gap_2()
                                .items_center()
                                .mb_2()
                                .child([
                                    text("Bienvenido")
                                        .text_3xl()
                                        .font_weight(FontWeight::BOLD)
                                        .text_color(white())
                                        .text_center()
                                        .into_element(),
                                    text("Ingresa tus credenciales para continuar")
                                        .text_base()
                                        .text_color(rgba(0xFFFFFFB3))
                                        .text_center()
                                        .into_element(),
                                ])
                                .into_element(),

                            // Campo de Email
                            view()
                                .flex_col()
                                .gap_2()
                                .child([
                                    text("Correo electrónico")
                                        .text_sm()
                                        .font_weight(FontWeight::MEDIUM)
                                        .text_color(rgba(0xFFFFFFE6))
                                        .into_element(),
                                    input()
                                        .placeholder("tu@email.com")
                                        .keyboard_type(KeyboardType::Email)
                                        .auto_capitalize(AutoCapitalize::None)
                                        .app_class("p-4 rounded-xl bg-white/10 border border-white/20 text-white placeholder-white/50 focus:ring-2 focus:ring-white/50 outline-none")
                                        .into_element(),
                                ])
                                .into_element(),

                            // Campo de Contraseña
                            view()
                                .flex_col()
                                .gap_2()
                                .child([
                                    text("Contraseña")
                                        .text_sm()
                                        .font_weight(FontWeight::MEDIUM)
                                        .text_color(rgba(0xFFFFFFE6))
                                        .into_element(),
                                    input()
                                        .placeholder("••••••••")
                                        .masked(true)
                                        .return_key_type(ReturnKeyType::Go)
                                        .app_class("p-4 rounded-xl bg-white/10 border border-white/20 text-white placeholder-white/50 focus:ring-2 focus:ring-white/50 outline-none")
                                        .into_element(),
                                ])
                                .into_element(),

                            // Botón de Login
                            button()
                                .app_class("mt-4 p-4 rounded-xl bg-white/20 border border-white/30 active:bg-white/30 hover:bg-white/25 transition-colors")
                                .child(
                                    text("Iniciar Sesión")
                                        .text_color(white())
                                        .font_weight(FontWeight::SEMIBOLD)
                                        .into_element(),
                                )
                                .into_element(),

                            // Enlace inferior
                            text("¿Olvidaste tu contraseña?")
                                .text_sm()
                                .text_color(rgba(0xFFFFFF99))
                                .text_center()
                                .mt_2()
                                .into_element(),
                        ])
                )
        )
}