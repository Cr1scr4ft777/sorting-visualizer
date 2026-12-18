use bevy::prelude::*;

mod barras;
mod botones;
mod panel;

pub struct GraficosPlugin;

impl Plugin for GraficosPlugin {
    fn build(&self, app: &mut App) {
        app.add_plugins((
            barras::BarrasPlugin,
            botones::BotonPlugin,
            panel::PanelPlugin,
        ));
    }
}