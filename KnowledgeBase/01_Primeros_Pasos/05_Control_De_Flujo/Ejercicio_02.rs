// Usa if como expresión para dar valor a precio en la función tarifa: 
// los menores de 4 años pagan 0, los menores de 18 pagan 6 y el resto, 10.

fn tarifa(edad: u32) -> u32 {
    // Usa if como expresión para dar valor a precio:
    // menores de 4 años: 0, menores de 18: 6, el resto: 10
    let  precio = if edad < 4{0} else if  edad < 18 {6} else{10};
    
    precio
}

fn main() {
    println!("Con 10 años pagas {} euros", tarifa(10));
}