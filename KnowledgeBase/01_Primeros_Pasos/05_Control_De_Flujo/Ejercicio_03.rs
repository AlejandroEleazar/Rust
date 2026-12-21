// Usa loop para multiplicar potencia por 2 hasta que supere 1000 y haz que el bucle devuelva ese valor con break. 
// Debe imprimir Primera potencia de 2 mayor que 1000: 1024.


fn main() {
    let mut potencia = 1;

    // Usa loop: multiplica potencia por 2 hasta que supere 1000
    // y haz que el bucle devuelva ese valor con break
    
    let resultado = loop{
        if potencia >= 1000{
            break potencia;
        }
        potencia = potencia *2;
    };

    println!("Primera potencia de 2 mayor que 1000: {resultado}");
}
