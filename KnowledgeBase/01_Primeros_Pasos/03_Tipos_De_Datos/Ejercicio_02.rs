//Desestructura la tupla jugador en tres variables (nombre, patas y puntos) 
//y úsalas para imprimir Ferris tiene 8 patas y 99.5 puntos.

fn main() {
    let jugador = ("Ferris", 8, 99.5);
    // Desestructura la tupla en nombre, patas y puntos
    let (nombre, patas, puntos) = jugador;
    // Imprime: Ferris tiene 8 patas y 99.5 puntos

    println!("{nombre} tiene {patas} patas y {puntos} puntos");
    
}
