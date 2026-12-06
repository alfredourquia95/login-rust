use nsh_core::prelude::*;
use nsh_base::element::*;

rust
#[native_module("login-rust/native")]
fn native(registry: &mut Registry) {
    registry.register::<App>();
}

#[component]
// El componente raíz que tu nsh.json busca como "App"
pub fn App() -> impl Element {
    view()
        // Fondo de pantalla con gradiente
        .class("flex items-center justify-center h-full w-full bg-gradient-to-br from-indigo-500 via-purple-500 to-pink-500 p-6")
        .child(
            // La tarjeta contenedora con efecto Glassmorphism
            view()
                .class("flex flex-col gap-6 p-10 rounded-3xl bg-white/10 border border-white/20 shadow-2xl w-full max-w-[480px] lg:max-w-[540px]")
                // Desenfoque nativo en Rust
                .backdrop_blur(px(24.0))
                .child((
                    // Encabezado
                    view()
                        .class("flex flex-col gap-2 items-center mb-2")
                        .child((
                            text("Bienvenido")
                                .class("text-3xl font-bold text-white text-center"),
                            text("Ingresa tus credenciales para continuar")
                                .class("text-base text-white/70 text-center"),
                        )),

                    // Campo de Email
                    view()
                        .class("flex flex-col gap-2")
                        .child((
                            text("Correo electrónico")
                                .class("text-sm font-medium text-white/90"),
                            input()
                                .placeholder("tu@email.com")
                                .keyboard_type(KeyboardType::EmailAddress)
                                .auto_capitalize(AutoCapitalize::None)
                                .class("p-4 rounded-xl bg-white/10 border border-white/20 text-white placeholder-white/50 focus:ring-2 focus:ring-white/50 outline-none"),
                        )),

                    // Campo de Contraseña
                    view()
                        .class("flex flex-col gap-2")
                        .child((
                            text("Contraseña")
                                .class("text-sm font-medium text-white/90"),
                            input()
                                .placeholder("••••••••")
                                .masked(true)
                                .return_key_type(ReturnKeyType::Go)
                                .class("p-4 rounded-xl bg-white/10 border border-white/20 text-white placeholder-white/50 focus:ring-2 focus:ring-white/50 outline-none"),
                        )),

                    // Botón
                    button()
                        .class("mt-4 p-4 rounded-xl bg-white/20 border border-white/30 active:bg-white/30 hover:bg-white/25 transition-colors")
                        .child(
                            text("Iniciar Sesión")
                                .class("text-white font-semibold")
                        ),
                    
                    // Enlace inferior
                    text("¿Olvidaste tu contraseña?")
                        .class("text-sm text-white/60 text-center mt-2")
                ))
        )
}