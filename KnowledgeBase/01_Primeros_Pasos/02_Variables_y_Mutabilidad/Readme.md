# Variables y mutabilidad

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