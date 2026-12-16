# Funciones y expresiones.
## Declarar una función.
En Rust las funciones se declaran con fn, un nombre, unos parametros y un cuerpo entre llaves. Para poder llamar a dicha función hay que escribir su nombre seguido de un paréntesis.

```Rust
fn main(){
    saludar();
    saludar();
}

fn saludar(){
    println!("¡Hola desde una función!");
}
```

- El orden no importa, se puede colocar primero el main y luego las funciones o vicebersa.
- Los nombres de las funciones van en snake_case.

## Parámetros.