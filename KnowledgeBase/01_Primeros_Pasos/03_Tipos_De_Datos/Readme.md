# Tipos de datos.
En Rust el compilador sabe el tipo de cada valor antes de ejecutar en programa (tipado estatico). 
Gracias a eso Rust es capaz de detectar muchos errores al compilar en vez de descubrilos en producción como pasa con otros leguajes. Esto no significa que haya que especificar los tipos todo el rato, muchas veces Rust los infiere.

## Inferencia y anotaciones de tipos.

```Rust
fn main(){
    let entero = 42; //i32
    let decimal = 3.14; //f64
    let activo = true; //bool
    let puntos : u64 = 1_500; //anotacion explicita

    println!("{entero} {decimal} {activo} {puntos}");
}
```

Si no se especica un número entero es i32 y uno con decimales es f64. Para elegir otro tipo hay que hacer una anotación de tipo depués del nombre o poner un sufijo en el número.

## Enteros.
Los números enteros son aquellos que no tiene parte decimal. SU anotación indica varias cosa:
- ix : admite números negativos.
- ux : no admite números negativos.
- i/uN : indica el número de bits que ocupa.

| Tamaño                  | Con signo | Sin signo |
|-------------------------|-----------|-----------|
| 8 bits                  | `i8`      | `u8`      |
| 16 bits                 | `i16`     | `u16`     |
| 32 bits                 | `i32`     | `u32`     |
| 64 bits                 | `i64`     | `u64`     |
| 128 bits                | `i128`    | `u128`    |
| Según la arquitectura   | `isize`   | `usize`   |

con n bits caben 2ⁿ valores. Un tipo sin signo va de 0 a 2ⁿ - 1 y uno con signo reparte esos valores entre negativos y positivos: de -2ⁿ⁻¹ a 2ⁿ⁻¹ - 1.

```Rust
fn main(){
    println!("i8: {} a {}", i8::MIN, i8::MAX);
    println!("u8: {} a {}", u8::MIN, u8::MAX);
    println!("i32: {} a {}", i32::MIN, i32::MAX);
    println!("u64: {} a {}", u64::MIN, u61::MAX);
}
```

> No hace falta memorizar los limites de cada tipo, tienen constantes que nos lo indican. MIN y MAX.

isize y usize ocupan 64 bits en un ordenador de 64 bits. usize es el tipo que usa para posiciones y tamaños.

> [!TIP]
> Use normalmente i32. Usa usize para posiciones y tamaños, y un tipo sin signo cuando el valor nunca pueda ser negativo.

### Desbordamiento (overflow)
En caso de que un valor salga de rango el compilador no compila. En caso de que ocurra mientras el programa se ejecuta en modo debug, se detiene con un panic.

Al compilar en modo release no se comprueba y el valor da la vuelta, es decir, pasa a ser 0. Si se quiere este comportamiento hay que especificarlo.

```Rust
fn main(){
    let volumen: u8 = 250;
    println!("{}", volumen.wrapping_add(10)); //4 da la vuelta.
    println!("{}", volumen.saturating_add(10)); // 255 se queda en el limite
}
```

## Números con decimales.
Rust tiene dos tipos de coma flotante f64 y f32. Por norma general se usa f64.

```Rust
fn main(){
    let precio = 19.99;
    let ancho: f32 = 2.5;
    println!("{} {}", precio * 2.0, ancho);

   println!("{}", 7 / 2);     // 3: la división entre enteros descarta los decimales
    println!("{}", 7.0 / 2.0); // 3.5
    println!("{}", 7 % 2);     // 1: el resto de la división
}
```

> Rust no mezcla tipos en las operaciones. Tampoco dos enteros de tipos distintos, como i32 e i64.

## Booleanos.
Los boolean solo pueden ser true o false.

 ```Rust
fn main() {
    let edad = 20;
    let es_mayor = edad >= 18;
    let tiene_entrada = false;

    println!("¿Puede entrar? {}", es_mayor && tiene_entrada);
    println!("¿Es menor? {}", !es_mayor);
}
 ```

## Caracteres.
Los char representan un único carácter y se escribe entre comillas simples ''. (Se pueden usar emojis).

```Rust
fn main() {
    let letra = 'ñ';
    let omega = 'Ω';
    let cangrejo = '🦀';

    println!("{letra} {omega} {cangrejo}");
}
```

## Tuplas.
Una tupla nos permite agrupar varios valores que pueden ser de tipos distintos, en un valor.

```Rust
fn main() {
    let jugador: (&str, u32, f64) = ("Ferris", 3, 98.5);

    // Acceso por posición, empezando en 0
    println!("Nombre: {}", jugador.0);
    println!("Nivel: {}", jugador.1);

    // Desestructuración: una variable para cada elemento
    let (nombre, nivel, puntos) = jugador;
    println!("{nombre} está en el nivel {nivel} con {puntos} puntos");
}
```

> A una tupla vacía se le llama Unit.

## Arrays.
Un array guarda varios valores del mismo tipo con una longitud fija.

```Rust
fn main() {
    let dias: [&str; 3] = ["lunes", "martes", "miércoles"];
    let ceros = [0; 5]; // cinco ceros

    println!("El primero es {}", dias[0]);
    println!("Hay {} días", dias.len());
    println!("{:?}", ceros);
}
```

- Se accede a cada elemento con su índice (empieza por 0).
- .len() devuelve cuantos elementos tiene el array.
- {:?} imprime el array completo.

> [!WARNING]
> Si se usa un indice fuera del array da error.

## Conversiones con as

En Rust para hacer conversiones tienes que usar as.

```Rust
fn main() {
    let total = 7;
    let partes = 2;
    let media = total as f64 / partes as f64;
    println!("Media: {media}"); // 3.5

    println!("{}", 3.99 as i32); // 3: se descartan los decimales
    println!("{}", 'A' as u32);  // 65: el código Unicode de la letra

    let grande: i32 = 300;
    println!("{}", grande as u8); // 44: ¡no cabe en un u8!
}
```

> [!WARNING]
> as no avisa si se pierde información.