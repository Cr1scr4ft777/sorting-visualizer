use bevy::prelude::*;
use crate::estado::Datos;

#[derive(Component)]
struct Barra {
    indice: usize,
}

pub struct BarrasPlugin;

const MARGEN: f32 = 20.0;

impl Plugin for BarrasPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Startup, (setup, crear_barras))
           .add_systems(Update, actualizar_barras);
    }
}

fn crear_barras(
    mut commands: Commands,
    datos: Res<Datos>,
    ventana: Single<&Window>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<ColorMaterial>>,
) {
    let rect = meshes.add(Rectangle::new(1.0, 1.0));
    let material = materials.add(Color::srgb(0.3, 0.6, 0.9));
    let n = datos.valores.len();

    for (i, valor) in datos.valores.iter().enumerate() {
        let (pos, escala) = geometria(i, *valor, n, &ventana);

        commands.spawn((
            Mesh2d(rect.clone()),
            MeshMaterial2d(material.clone()),
            Transform::from_translation(pos).with_scale(escala),
            Barra { indice: i },
        ));
    }
}

fn geometria(i: usize, valor: i128, n: usize, ventana: &Window) -> (Vec3, Vec3) {
    let ancho_total = ventana.width() - 2.0 * MARGEN;
    let alto_total = ventana.height() - 2.0 * MARGEN;
    let ancho_barra = ancho_total / n as f32;
    let alto = (valor as f32 / n as f32) * alto_total; // valores de 1 a n

    let x = -ancho_total / 2.0 + (i as f32 + 0.5) * ancho_barra;
    let y = -ventana.height() / 2.0 + MARGEN + alto / 2.0;

    (Vec3::new(x, y, 0.0), Vec3::new(ancho_barra * 0.9, alto, 1.0))
}

fn actualizar_barras(datos: Res<Datos>, ventana: Single<&Window>,mut barras: Query<(&Barra, &mut Transform)>) {
    let n = datos.valores.len();

    for (barra, mut transform) in &mut barras {
        let (pos, escala) = geometria(barra.indice, datos.valores[barra.indice], n, &ventana);
        transform.translation = pos;
        transform.scale = escala;
    }
}

fn setup(mut commands: Commands) {
    // Sin cámara no se ve nada
    commands.spawn(Camera2d);

}