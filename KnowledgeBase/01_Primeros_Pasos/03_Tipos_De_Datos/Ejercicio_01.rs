//Este programa no compila porque algunos valores no caben en su tipo. 
//Cambia solo las anotaciones de tipo (sin quitarlas) para que imprima 30 -5 48000000.

fn main() {
    // Algún valor no cabe en su tipo: cambia solo los tipos
    let edad: u8 = 30;
    let temperatura: i8 = -5;
    let poblacion: u32 = 48_000_000;

    println!("{edad} {temperatura} {poblacion}");
}
