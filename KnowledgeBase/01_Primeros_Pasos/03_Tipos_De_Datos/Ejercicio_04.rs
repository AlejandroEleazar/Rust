//La media sale 3 porque goles / partidos es una división entre enteros. 
//Convierte los dos valores a f64 con as para que imprima Media: 3.5.

fn main() {
    let goles: i32 = 7;
    let partidos: i32 = 2;

    // Convierte los dos valores a f64 con as para que la media sea 3.5
    let media = goles as f64 / partidos as f64;
    println!("Media: {media}");
}