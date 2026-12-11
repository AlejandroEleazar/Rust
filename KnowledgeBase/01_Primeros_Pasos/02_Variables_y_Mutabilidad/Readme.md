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

> [!WARNING]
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