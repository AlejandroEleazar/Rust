// Escribe la función celsius_a_fahrenheit: recibe los grados Celsius como f64 y devuelve los Fahrenheit como f64. La fórmula es c * 9.0 / 5.0 + 32.0.

// Escribe aquí la función celsius_a_fahrenheit:
// recibe los grados Celsius (f64) y devuelve los Fahrenheit (f64)
fn celsius_a_fahrenheit(c: f64) -> (f64){
    c * 9.0 / 5.0 + 32.0
}
fn main() {
    println!("100 °C son {} °F", celsius_a_fahrenheit(100.0));
}
