// Sin usar mut, réstale a precio un descuento fijo de 20 (no es un porcentaje) y después duplica el resultado.
//Hazlo en dos pasos, cada uno con su propio shadowing que reutilice el nombre: let precio = precio …. 
//Debe imprimir Precio final: 160.

const DESCUENTO_FIJO: u32 = 20;

fn main() {
    let precio = 100;
    // 1. Con shadowing, resta un descuento fijo de 20 (precio pasa a valer 80)
    // 2. Con shadowing otra vez, duplica el precio
    // No uses mut

    let precio = precio - DESCUENTO_FIJO;
    let precio = precio * 2;

    println!("Precio final: {precio}");
}