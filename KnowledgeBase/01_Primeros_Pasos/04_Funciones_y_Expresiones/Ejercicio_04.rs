// Completa precio_final. Si el cliente no es socio, sal de la función con un return temprano que devuelva el precio tal cual. Si es socio, devuelve el precio con un 10 % de descuento: precio - precio / 10.

fn precio_final(precio: u32, es_socio: bool) -> u32 {
    // 1. Si no es socio, devuelve el precio con un return temprano
    // 2. Si es socio, devuelve precio - precio / 10 como última expresión

    if(!es_socio){
        return precio
    }

    precio - precio / 10
}

fn main() {
    println!("Sin ser socio: {}", precio_final(100, false));
    println!("Siendo socio: {}", precio_final(100, true));
}