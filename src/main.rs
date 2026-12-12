mod logica;

use bevy::prelude::*;
use logica::generador::*;

// Resource: dato global único, accesible desde cualquier sistema
#[derive(Resource)]
struct Datos {
    valores: Vec<i128>,
    tamano: usize,
}

impl Default for Datos {
    fn default() -> Self {
        let tamano = 50;
        Datos {
            valores: arreglo_aleatorio(tamano, &mut rand::rng()),
            tamano,
        }
    }
}

// Component: etiqueta que se pega a cada entidad "barra"
#[derive(Component)]
struct Barra {
    indice: usize,
}

fn main() {
    if std::env::var_os("WGPU_BACKEND").is_none() {// estableciendo el WGPU_BACKEND en direct x 12
        unsafe {
            std::env::set_var("WGPU_BACKEND", "dx12");
        }
    }

    App::new()
        .add_plugins(DefaultPlugins)      // ventana, render, input, UI...
        .init_resource::<Datos>()         // crea Datos usando Default
        .add_systems(Startup, setup)      // setup corre una sola vez al inicio
        .run();
}

//Función que dibuja las barras que representan los datos del vector
fn setup(mut commands: Commands, datos: Res<Datos>, ventana: Single<&Window>,mut meshes: ResMut<Assets<Mesh>>,mut materials: ResMut<Assets<ColorMaterial>>) {
    // Sin cámara no se ve nada
    commands.spawn(Camera2d);

    let rect = meshes.add(Rectangle::new(1.0, 1.0));
    let material = materials.add(Color::srgb(0.3, 0.6, 0.9));

    let n = datos.valores.len();
    let margen = 20.0;
    let ancho_total = ventana.width() - 2.0 * margen;
    let alto_total = ventana.height() - 2.0 * margen;
    let ancho_barra = ancho_total / n as f32;
    let maximo = n as f32; // los valores van de 1 a n

    for (i, valor) in datos.valores.iter().enumerate() {
        let alto = (*valor as f32 / maximo) * alto_total;

        // El origen (0,0) de la cámara 2D es el centro de la ventana
        let x = -ancho_total / 2.0 + (i as f32 + 0.5) * ancho_barra;
        let y = -ventana.height() / 2.0 + margen + alto / 2.0;

        //if i < 5 { println!("i={i} valor={valor} alto={alto} x={x} y={y}"); } //código de seguimiento
        
        commands.spawn((
            Mesh2d(rect.clone()),
            MeshMaterial2d(material.clone()),
            Transform::from_xyz(x, y, 0.0)
                .with_scale(Vec3::new(ancho_barra * 0.9, alto, 1.0)),
            Barra { indice: i },
        ));
    }
}
