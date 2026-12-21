// Completa contar_aprobados: 
// recorre el array notas con un for y devuelve cuántas notas son 5 o más.

fn contar_aprobados(notas: [u32; 6]) -> u32 {
    // Recorre las notas con un for y cuenta cuántas son 5 o más
    let mut contador = 0;
    
    for nota in notas{
        if nota >= 5{
            contador += 1;
        }
    }

    contador
}

fn main() {
    let notas = [7, 4, 9, 5, 3, 10];
    println!("Aprobados: {}", contar_aprobados(notas));
}