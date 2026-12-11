# Rust

Rust tiene 3 puntos importantes: 
- Rendimiento: Compila código máquina nativo, sin máquina virtual ni recolector de basura.(es tan rapido como C).
- Fiabilidad: Detecta en tiempo de compilación errores que en otros errores se descubrirían en produccion.
- Productividad: Viene con un gestor de paquetes, formateador, linter y mensajes de error que explican como arraglar el fallo.

## Como intalar Rust.
Para poder instalar Rust en Windos hay que ejecutar el siguiente comando

```Bash
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
```
A continuación comprobaremos su funcionamiento con los comandos
```Bash
rustc --version
```
> <ins> rustc </ins> es el compilador

```Bash
cargo --version
```
> cargo es la herramienta para crear, compilar y ejecutar los proyectos.

## Introducción a la programación en Rust.

```Rust
fn main(){
  println!("Hola mundo");
}
```
Este pequeño codigo es el "hola mundo!" de todos los lenguajes de programación, pero podemos sacar varias partes importantes de el.
- fn: Declara la función.
- {}: Delimitan el cuerpo de la función.
- println!: Imprime texto.
> [!TIP]
> La ultima linea del bloque puede ir sin ; pero si después viene otra instrucción, el compilador te lo pedira.

## Compilar y ejecutar

Rust es un lenguaje compilado, es decir, que antes de ejecutar el programa el compilador se encarga de traducirlo en un fichero binario para que el sistema operativo pueda ejecutarlo directamente.

Se puede ejecutar un fichero suelto pero en la practica siempre hay que usar cargo.

```Bash
  cargo new hola
  cd hola
  cargo run
```

- cargo new: Crea la estructura del proyecto.
  ```
  hola/
  ├── Cargo.toml
  └── src/
       └── main.rs
  ```
  >Cargo.toml: Describe el proyecto (nombre, versión y depencencias).
  
- cargo run: compila y ejecuta el programa.
- cargo build: compila sin ejecutar en target/debug.
- cargo build --release: compila con optmazaciones para producción.
- cargo check: comprueba que el código compila, sin generar el binario.

## Imprimir valores con println!

Println! no solo nos permite imprimir un texto fijo, sino que con {} podemos intercalar valores.

```Rust
fn main(){
  let nombre = "Ferris";
  let patas = 8;

  println!("Me llamo {nombre} y tengo {patas} patas");
  println!("{} + {} = {}", 2, 3, 2+3);
}
```

- {nombre}: mete el valor de la variable nombre.
- {}: se llenan en orden con los argumentos que pongas.

>[!IMPORTANT]
>Tambien existe:
> - print!: Imprime sin salto de línea
> - eprintln!: Escribe en la salida de errores.

## Comentarios
Los comentarios se usan para explicar el código.

```Rust
fn main(){
  //Comentario de una linea
  println!("hola"); //Comentario al final de una línea
  /* Comentario
  de varias líneas */
}
```

>[!TIP]
>Lee siempre los errores del compilador hasta el final. Los mensajes de Rust indican la línea exacta, explican el problema y muchas veces proponen el arreglo con un help:.
