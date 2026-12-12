# Variables y mutabilidad.

Una variables es un nombre que le das a un dato para poder recuperarlo y usarlo después.

En Rust se declaran con "let", y tienen la particularidad de que por defecto no se pueden modificar.

## Declarar variables con let.

```Rust
fn main(){
    let nombre = "Ferris";
    let edad = 7;

    println!("{nombre} tiene {edad} años");
}
```

En Rust no hace falta indicar el tipo de variable, ya que lo infiere a partir del valor que almacena.

> [!WARNING]
> El nombre de las variables se tienen que escribir en formato snake_case.

## Inmutables por defecto.

Al intentar cambiar el valor de una variable normal el compilador se negara y dara un error.

```Rust
fn main(){
    let puntos = 10;
    println!("Puntos: {puntos}");
    puntos = 20;
    println!("Puntos: {puntos}");
}
```

> error[E0384]: cannot assign twice to immutable variable `puntos`

>  --> src/main.rs:4:5

>   |

> 2 |     let puntos = 10;

>   |         ------ first assignment to `puntos`

> 3 |     println!("Puntos: {puntos}");

> 4 |     puntos = 20;

>   |     ^^^^^^^^^^^ cannot assign twice to immutable variable

>   |

> help: consider making this binding mutable

>   |

> 2 |     let mut puntos = 10;

>   |         +++

## Variables mutables con mut.

Al añadir "mut" delante del nombre de la variable ya se podra cambiar el valor.

```Rust
fn main(){
    let mut puntos = 10;
    println!("Puntos: {puntos}");

    puntos = 20;
    println!("Puntos: {puntos}");

    puntos += 5;
    println!("Puntos: {puntos}");
}
```
> "puntos += 5" es la forma corta de escribir "puntos = puntos + 5".

Hay que tener en cuenta dos cosas:
- mut: permite cambiar el valor pero no el tipo de la variable.
- Si marcas una variable como mut y nunca la modificas, el compilador te avisara con un warning.

## Constantes.
Para valores fijos que no cambian nunca usamos "const".

```Rust
const SEGUNDOS_POR_HORA: u32 = 60*60;
const MAX_VIDAS: u32 = 3;

fn main(){
    println!("Una hora tiene {SEGUNDOS_POR_HORA} segundos");
    println!("Empiezas con {MAX_VIDAS} vidas");
}
```

¿En que se diferencia una constante de una variable? Se diferencia en:
- Siempre son inmutables.
- El tipo de variable es obligatorio.
- Se escriben en mayusculas y barras bajas.
- Se pueden declarar fuera de las funciones.
- Su valor se tiene que poder calcular al compilar.

> [!TIP]
> Se puede usar _ para separar las cifras de un numero largo como: 1_000_000 en vez de 1000000 para mejorar la legibilidad.

## Shadowing

Se puede declarar una variable nueva con el mismo nombre que otra anterior. La nueva oculta a la anterior.

```Rust
fn main(){
    let x = 5;
    let x = x + 1;
    let x = x * 2;

    println!("x vale {x}");
}
```
> En este caso cada let esta creando una variable que usa la anterior.

Una ventaja importante que tiene el shadowing es que la nueva variable puede ser de otro tipo. Es algo util para transformar un valor.

```Rust
fn main(){
    let espacios = "    ";
    let espacios = espacios.len();

    println!("Hay {espacios} espacios");
}
```

> [!TIP]
> .len() devuelve la longitud de un texto.

> [!WARNING]
> En las variables mutables el tipo no puede cambiar.

```Rust
fn main(){
    let mut espacios = "  ";
    espacios = espacios.len();
    println!("Hay {espacios} espacios");
}
```

> error[E0308]: mismatched types

>  --> src/main.rs:3:16

>  |

>2 |     let mut espacios = "    ";

>  |                        ------ expected due to this value

>3 |     espacios = espacios.len();

>  |                ^^^^^^^^^^^^^^ expected `&str`, found `usize`

## Ámbito de bloque.
Una variable solo puede existir dentro del bloque {} en el que se declara. A este tramo se le llama ámbito o Scope;

```Rust
fn main(){
    let x = 5;

    //Scope de la nueva variable x e y.
    {
        let x = x * 10;
        let y = 1;

        // Dentro del scope x = 50 e y = 1
        println!("Dentro: x = {x}, y = {y}");
    }

    // Fuera del scope x = 5 e y deja de existir;
    println!("Fuera: x = {x}");
}
```

> [!TIP]
> Si declaras una variable y no la usas el compilador te avisa. Si es a propósito el nombre de la variable tiene que empezar por _ y el aviso desaparece.

