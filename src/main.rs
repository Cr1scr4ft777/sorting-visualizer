use bevy::prelude::*;

mod logica;
mod graficos;
mod estado;

fn main() {
    if std::env::var_os("WGPU_BACKEND").is_none() {// estableciendo el WGPU_BACKEND en direct x 12 en la compilación final
        unsafe {
            std::env::set_var("WGPU_BACKEND", "dx12");
        }
    }

    App::new()
        .add_plugins(DefaultPlugins)
        .init_resource::<estado::Datos>()
        .add_plugins(graficos::GraficosPlugin)
        .run();
}
