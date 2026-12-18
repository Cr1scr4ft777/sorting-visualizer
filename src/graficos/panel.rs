use bevy::prelude::*;
use crate::graficos::botones::{AccionBoton, Boton};

pub struct PanelPlugin;

impl Plugin for PanelPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Startup, crear_panel);
    }
}

fn crear_panel(mut commands: Commands) {
    commands
        .spawn(Node {
            position_type: PositionType::Absolute,
            top: Val::Px(10.0),
            left: Val::Px(10.0),
            flex_direction: FlexDirection::Row,
            ..default()
        })
        .with_children(|panel| {
            panel.spawn(
                Boton { alto: 40.0, ancho: 140.0, label: "Aleatorio".to_string() }
                    .crear(AccionBoton::Aleatorio),
            );
        });
}