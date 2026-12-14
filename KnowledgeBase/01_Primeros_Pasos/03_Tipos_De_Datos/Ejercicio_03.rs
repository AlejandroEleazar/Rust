// Usa índices y .len() sobre el array temperaturas para imprimir Primera: 18, última: 19, total: 5. 
//No escribas los números a mano.

fn main() {
    let temperaturas = [18, 21, 25, 23, 19];
    // Imprime: Primera: 18, última: 19, total: 5
    // Usa índices para la primera y la última, y .len() para el total
    println!("Primera: {}, última: {}, total: {} ", temperaturas[0], temperaturas[temperaturas.len() -1 ], temperaturas.len() );
}
