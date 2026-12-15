use bevy::prelude::*;
use crate::logica::generador::arreglo_aleatorio;

#[derive(Resource)]
pub struct Datos {
    pub valores: Vec<i128>,
    pub tamano: usize,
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
