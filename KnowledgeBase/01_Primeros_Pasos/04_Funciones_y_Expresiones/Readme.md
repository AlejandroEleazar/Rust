# Funciones y expresiones

## Declarar una función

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

## Parámetros

Los parámetros en Rust son los datos que recibe la función. El tipo de cada parametro es obligatorio.

```Rust
fn main(){
    mostrar_puntos("Ferris", 120);
    mostrar_puntos("Corro", 95);
}

fn mostrar_puntos(nombre: &str, puntos: u32){
    println!("{nombre} tiene {puntos} puntos");
}
```

Dentro de las funciones Rust infiere los tipos, pero en la firma (la primera linea) no lo hace. Esto funciona asi en Rust para que lea la funcion sepa lo que recibe sin tener que mirar el cuerpo de esta.

> [!WARNING]
> Si en Rust olvidas el tipo no compila.

```Rust
fn doble(n) -> i32{
    n * 2
}

fn main(){
    println!("{}", doble(4));
}
```

## Devolver un valor

El tipo que devuelve la función se indica con una flecha -> después de los parametros.
> [!IMPORTANT]
> El valor devuelto es la última expresión del cuerpo escrita SIN PUNTO Y COMA.

```Rust
fn doble(n: i32) -> i32{
    n * 2
}

fn main(){
    let resultado = doble(21);
    println!("El doble de 21 es {resultado}")
}
```

> No hace falta escribir return porque es lo ultimo que se evalua.

## Sentencias y expresioes

Una sentencia realiza una acción y no produce ningún valor. (let x = 5; es una sentencia).

Una expresión se evalúa a un valor. (5, x + 1, doble(3) o x > 0 son expresiones).

En Rust como let es una sentencia no se puede escribir: let a = (let b = 1);
Casi todo es una expresión, incluso un bloque entre llaves. Su valor es el de la última expresión que contiene.

```Rust
fn main(){
    let y = {
        let x = 3;
        x + 1
    };

    println!("y vale {y}");
}
```

> El bloque vale 4 porque x + 1 no lleva punto y coma (;). Si se pone se convierte en una sentencia y deja de devolver 4.
> El cuerpo de una función también es un bloque.

## El tipo unit()

Unit() es la forma que tiene Rust de indicar que no hay nada que devolver.

Las funciones sin -> devuelven () de forma implicita.

```Rust
fn saludar(){
    println!("Hola");
}

fn saludar_explicito() -> (){
    println!("Hola")
}
```

## Return para salir antes

En Rust el return sale de la función en ese mismo momento con el valor que se le indique. Se usa para salir antes de tiempo en un caso especial.

```Rust
fn dividir(a: i32, b: i32) -> i32{
    if b == 0 {
        return 0;
    }

    a / b
}

fn main(){
    println!("{}", dividir(10, 2));
    println!("{}", dividir(10, 0));
}
```

return 0; sí lleva punto y coma y compila sin problemas: return sale de la función con ese valor de inmediato, así que el ; no lo convierte en (). La regla de omitir el punto y coma solo aplica cuando devuelves la última expresión sin return.

> [!TIP]
> En Rust se usa return para salidas tempranas. Al final de la función deja la última expresión sin punto y coma.

## Devolver varios valores

Una función devuelve un único valor, pero se puede devolver una tupla y asi devolver varios datos a la vez.

```Rust
fn rectangulo(ancho: u32, alto: u32) -> (u32, u32){
    let area = ancho * alto;
    let perimetro = 2 * (ancho + alto);
    (area, perimetro)
}

fn main(){
    let (area, perimetro) = rectangulo(3, 4);
    println!("Area: {area}, prerímetro: {perimetro}");
}
```

Al final de rectangulo se pueden ver dos sentencias let y al final una expresión sin punto y coma, que es la tupla.
