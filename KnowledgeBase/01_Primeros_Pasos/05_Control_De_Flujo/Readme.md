# Control de flujo

Con el control de flujo decides que código se ejecuta segun ciertas condiciones y cuantas veces se repite.
En Rust tenemos:
- if: para la toma de decisiones.
- bucles (loop, while, for): permite que un bloque de codigo se repita varias veces.

## if, else if y else

```Rust
fn main(){
    let temperatura = 22;

    if temperatura > 30 {
        println!("Hace calor"); 
    } else if temperatura > 15{
        println!("Se está bien");
    } else{
        println!("Hace frío");
    }
}
```

- No hace falta poner parentesis, y si los pones el compilador te avisara de que sobran.
- Las llaves son obligatorias.
- Las condiciones se comprueban en orden y solo se ejecuta el primer bloque cuya condición se cumple.

> Para las comparaciones se tiene que usar ==, !=, <, >, <= y >= y se puede combinar con && (y), || (o) y ! (no).

### la codición tiene que ser un bool

En JS o Python se puede usar un número o un texto como condición pero en Rust tiene que ser un boolean.

## if con expresión

Se puede asignar el resultado de un if a una varible puesto que es una condición.

```Rust
fn main(){
    let edad = 15;
    let entrada = if edad >= 18 {"general"} else {"reducida"};
    
    println!("Entrada {entrada}");
}
````

Cada rama en Rust es un bloque y su valor es la última expresión, por eso Rust no necesita los operadores ternarios.

Las dos ramas tienen que devolver el mismo tipo puesto que el compilador tiene que saber el tipo sin necesidad de tener que ejecutar el programa.

```Rust
fn main(){
    let lleno = true;
    let valor = if lleno {100} else {"vacio"};
    println!("{valor}");
}
```
> error[E0308]: `if` and `else` have incompatible types

## Loop

loop repite su bloque de codigo indefinidamente hasta que se detiene con break.

```Rust
fn main(){
    let mut contador = 0;

    let resultado = loop {
        contador += 1;

        if contador == 10{
            break contador * 2;
        }
    };

    println!("Resultado: {resultado}");
}
```

> Tambien esta continue que permite saltar directamente a la siguiente vuelta del bucle sin ejecutar el resto del bloque.

## While

While comprueba una condición antes de cada vuelta y cuando se deja de cumplir se detiene.

```Rust
fn main(){
    let mut cuenta = 3;

    while cuenta > 0{
        println!("{cuenta}...");
        cuenta -= 1;
    }

    println!("¡Despegue!");
}
```

## For

For recorre uno a uno los elementos de algo que se pueda recorrer.

```Rust
fn main(){
    for i in 1..4{
        println!("Vuelta {i}");
    }
}
```

Un rango inicio..fin incluye el inicio pero no el final: 1..4 recorre 1, 2 y 3. Para incluir el final, usa ..=. Y para recorrerlo al revés, .rev()

```Rust
fn main(){
    for i in (1..3).rev(){
        println!("{i}...");
    }

    println!("¡Despegue!");
}
```

> Los paréntesis son necesarios para que .rev() se aplique al rango entero.

### Recorrer un array

for también recorre directamente los elementos de un array, sin índices

```Rust
fn main() {
    let lenguajes = ["Rust", "Go", "Zig"];

    for lenguaje in lenguajes {
        println!("Me gusta {lenguaje}");
    }
}
```

> [!TIP]
> Si no necesitas el valor de cada vuelta, usa _ como nombre: for _ in 0..3 repite el bloque tres veces.

## Etiquetas de bucle

Con bucles anidados, break y continue afectan al bucle más interno. Para salir de uno exterior, ponle una etiqueta: un nombre que empieza por comilla simple, seguido de dos puntos.

```Rust
fn main() {
    'externo: for fila in 1..=3 {
        for columna in 1..=3 {
            if fila * columna == 4 {
                println!("Encontrado: {fila} × {columna} = 4");
                break 'externo;
            }
            println!("{fila} × {columna}");
        }
    }
}
```

break 'externo termina los dos bucles de golpe. Sin la etiqueta, solo saldría del bucle de columna y seguiría con la siguiente fila. También puedes usar continue 'externo.

## ¿Qué bucle elegir?

- for: Recorres un rango o un array. Es la opción por defecto.
- while: Repites mientras se cumpla una condición.
- loop: Repites hasta que ocurra algo dentro del bucle o quieres devolver un valor con break.