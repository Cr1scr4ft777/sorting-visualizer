use bevy::{
    picking::hover::Hovered,
    prelude::*,
    ui::Pressed,
    ui_widgets::{observe, Activate, Button},
};
use crate::estado::Datos;
use crate::logica::generador::*;

const NORMAL: Color = Color::srgb(0.2, 0.2, 0.25);
const HOVER: Color = Color::srgb(0.3, 0.3, 0.4);
const PRESIONADO: Color = Color::srgb(0.2, 0.6, 0.3);

#[derive(Clone, Copy)]
pub enum AccionBoton {
    Aleatorio = 0,
    Ordenado_ascendente = 1,
}

pub struct Boton {
    pub alto: f32,
    pub ancho: f32,
    pub label: String,
}

impl Boton {
    pub fn crear(self, accion: AccionBoton) -> impl Bundle {
        (
            Button,                  // el botón "sin estilo" de ui_widgets
            Hovered::default(),      // para que el picking sepa si el ratón está encima
            Node {
                width: Val::Px(self.ancho),
                height: Val::Px(self.alto),
                justify_content: JustifyContent::Center,
                align_items: AlignItems::Center,
                margin: UiRect::all(Val::Px(5.0)),
                ..default()
            },
            BackgroundColor(NORMAL),
            // Se ejecuta cuando se completa un clic sobre este botón
            observe(move |_activate: On<Activate>, mut datos: ResMut<Datos>| {
                match accion {
                    AccionBoton::Aleatorio => {
                        let n = datos.tamano;
                        datos.valores = arreglo_aleatorio(n, &mut rand::rng());
                    }
                    AccionBoton::Ordenado_ascendente => {}
                }
            }),
            children![(
                Text::new(self.label),
                TextFont { font_size: FontSize::Px(20.0), ..default() },
                TextColor(Color::WHITE),
            )],
        )
    }
}

pub struct BotonPlugin;

impl Plugin for BotonPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Update, colorear_botones);
    }
}

fn colorear_botones(
    mut botones: Query<(&Hovered, Has<Pressed>, &mut BackgroundColor), With<Button>>,
) {
    for (hovered, presionado, mut fondo) in &mut botones {
        *fondo = BackgroundColor(match (hovered.get(), presionado) {
            (_, true) => PRESIONADO,
            (true, false) => HOVER,
            (false, false) => NORMAL,
        });
    }
}