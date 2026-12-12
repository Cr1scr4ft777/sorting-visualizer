use rand::{Rng, RngExt};

pub fn arreglo_ordenado_ascendente(n:usize)-> Vec<i128> {
    (1..=n as i128).collect()
}

pub fn arreglo_ordenado_descendente(n:usize)-> Vec<i128>{
    (1..=n as i128).rev().collect()
}

pub fn arreglo_aleatorio(n:usize, xd:&mut impl Rng) -> Vec<i128> {
    let mut x = arreglo_ordenado_ascendente(n);
    
    for i in (1..n).rev() {
        let j = xd.random_range(0..=i);
        x.swap(i, j);
    }

    x
}