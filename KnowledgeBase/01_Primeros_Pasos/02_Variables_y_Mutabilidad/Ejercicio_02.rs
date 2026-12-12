//Declara la constante PRECIO_ENTRADA de tipo u32 con valor 12 y úsala para calcular el precio de entradas. 
//Debe imprimir Total: 36 euros, sin escribir el 36 a mano.

// Declara aquí la constante PRECIO_ENTRADA (u32) con valor 12
const PRECIO_ENTRADA: u32 = 12;

fn main() {
    let entradas = 3;
    // Calcula el total con la constante e imprime: Total: 36 euros

    println!("Total: {} euros", PRECIO_ENTRADA * entradas);
}
