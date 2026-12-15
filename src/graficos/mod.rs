use bevy::prelude::*;

mod barras;
mod panel;
mod botones;

pub struct GraficosPlugin;

impl Plugin for GraficosPlugin {
    fn build(&self, app: &mut App) {
        app.add_plugins((barras::BarrasPlugin/*, panel::PanelPlugin */));
    }
}
