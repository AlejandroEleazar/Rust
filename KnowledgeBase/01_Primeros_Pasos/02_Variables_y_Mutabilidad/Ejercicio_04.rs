//Dentro del bloque, usa shadowing para que dato pase a ser su longitud con .len(). 
//Fuera del bloque, dato debe seguir siendo el texto original. 
//Debe imprimir Dentro: 9 y después Fuera: Rustacean.

fn main() {
    let dato = "Rustacean";

    {
        // Usa shadowing para que dato sea su longitud: dato.len()
        let dato = dato.len();
        println!("Dentro: {dato}");
    }

    // Aquí dato tiene que seguir siendo el texto original
    println!("Fuera: {dato}");
}