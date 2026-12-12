//Este programa no compila porque vidas es inmutable. 
//Arréglalo sin tocar la línea vidas -= 1; para que imprima Vidas: 3 y después Vidas: 2.

fn main() {
    let mut vidas = 3;
    println!("Vidas: {vidas}");

    // Has perdido una vida, pero esta línea no compila. Arréglalo sin tocarla
    vidas -= 1;
    println!("Vidas: {vidas}");
}