// Completa la función dividir para que devuelva una tupla (cociente, resto). Por ejemplo, dividir(17, 5) devuelve (3, 2) porque el 5 cabe 3 veces en 17 y sobran 2. La coma separa los dos valores de la tupla.

// Debe devolver una tupla (cociente, resto)
fn dividir(dividendo: u32, divisor: u32) -> (u32, u32) {
    let cociente = dividendo / divisor;
    let resto = dividendo % divisor;
    (cociente, resto)
}

fn main() {
    let (cociente, resto) = dividir(17, 5);
    println!("17 entre 5 da {cociente} y sobran {resto}");
}
