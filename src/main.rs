use bevy::prelude::*;

mod logica;
mod graficos;
mod estado;



// Resource: dato global único, accesible desde cualquier sistema

// Component: etiqueta que se pega a cada entidad "barra"


fn main() {
    if std::env::var_os("WGPU_BACKEND").is_none() {// estableciendo el WGPU_BACKEND en direct x 12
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
