use std::fmt::Debug;
use std::io::{self, Write};
use std::str::FromStr;

// ! Función para pedir texto al usuario
// * Esta función vive ahora en su propio archivo, lista para ser usada donde sea.
pub fn inputstr(text: &str) -> String {
    // ! Imprimimos el mensaje de solicitud al usuario
    println!("{}", text); // * Muestra el texto (ej: "¿Cuál es tu ciudad?") y salta de línea

    // ! Preparamos el prompt visual
    print!("> "); // * Imprime el indicador "> " sin salto de línea para que el usuario escriba a continuación
    io::stdout().flush().unwrap(); // ? Fuerza al sistema a mostrar el "> " inmediatamente (limpia el buffer)

    // ! Preparamos la variable receptora
    let mut buffer = String::new(); // * Crea un String vacío y mutable donde se guardará lo que el usuario escriba

    // ! Leemos la entrada del teclado
    io::stdin() // * Obtiene el manejador de la entrada estándar (teclado)
        .read_line(&mut buffer) // ? Lee hasta que das Enter y guarda el texto en 'buffer' (modificándolo gracias a &mut)
        .expect("Reading ERROR!"); // ? Si ocurre un error crítico, detiene el programa y muestra este mensaje

    // ! Procesamos y devolvemos el resultado
    // * 'trim()' elimina espacios en blanco y el salto de línea (\n) del final
    // * 'to_string()' convierte el resultado (que es una referencia temporal) en un String propio para devolverlo
    buffer.trim().to_string()
}

// ! Función universal para pedir CUALQUIER tipo de dato (números, booleanos, etc.)
pub fn inputall<T: FromStr>(text: &str) -> T
where
    <T as FromStr>::Err: Debug, // ? Restricción técnica: El error debe poder imprimirse (Debug) por si falla
{
    // ! Paso 1: Mostrar el mensaje y el prompt (Igual que inputstr)
    println!("{}", text);
    print!("> ");
    io::stdout().flush().unwrap();

    // ! Paso 2: Leer el texto crudo del teclado
    let mut buffer = String::new();
    io::stdin().read_line(&mut buffer).expect("Reading ERROR!");

    // ! Paso 3: Limpieza y Conversión Mágica
    let input = buffer.trim(); // * Quitamos espacios y saltos de línea

    // * Intentamos convertir el texto 'input' al tipo 'T' que el usuario pidió
    match input.parse::<T>() {
        Ok(valor) => valor, // ? ¡Éxito! Devolvemos el valor ya convertido (ej: el número 42)
        Err(_) => {
            // ! Error: El usuario escribió algo que no encaja (ej: "hola" cuando pedías un número)
            panic!(
                "Error! You can't convert '{}' to the expected value :(",
                input
            );
        }
    }
}
