// Completa estado_bateria con if, else if y else: 
// imprime Batería baja si nivel es menor que 20, 
// Batería llena si es 100 
// y Batería normal en cualquier otro caso.


fn estado_bateria(nivel: u32) {
    // Menos de 20: "Batería baja"
    // Exactamente 100: "Batería llena"
    // Cualquier otro caso: "Batería normal"
     if nivel < 20 {
        println!("Batería baja");
    } else if nivel == 100{
        println!("Batería llena");
    } else{
        println!("Batería normal");
    }
}

fn main() {
    estado_bateria(15);
    estado_bateria(100);
    estado_bateria(50);
    estado_bateria(20);
}