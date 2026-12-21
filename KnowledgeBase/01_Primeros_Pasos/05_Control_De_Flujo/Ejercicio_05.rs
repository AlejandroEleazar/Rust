// El clásico FizzBuzz: recorre los números del 1 al 15 (ambos incluidos) con un for. 
// Imprime FizzBuzz si el número es múltiplo de 3 y de 5, Fizz si solo lo es de 3, Buzz si solo lo es de 5 y, si no, el propio número. 
// Uno por línea.

fn main() {
    // Recorre del 1 al 15 (ambos incluidos) con un for
    // Múltiplo de 3 y de 5: FizzBuzz
    // Solo de 3: Fizz
    // Solo de 5: Buzz
    // En otro caso: el número
    for i in 1..=15{
        if i % 3 == 0 && i % 5 == 0{
            println!("FizzBuzz");
        }else if i % 3 == 0{
            println!("Fizz");
        }else if i % 5 == 0{
            println!("Buzz");
        }else{
            println!("{i}")
        }
        
    }
}