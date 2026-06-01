use std::io::{self, Write};
use std::process::Command;

fn main() {
    println!("========================================");
    println!("    🐚 VOSSHELL v0.1 - Active & Libre   ");
    println!("========================================");

    // Iniciamos el bucle infinito (Loop)
    loop {
        // Bloque 1: Mostrar el Prompt personalizado
        print!("vos_shell ➜ ");
        io::stdout().flush().unwrap(); // Fuerza a Linux a pintar el texto en pantalla YA

        // Bloque 2: Leer lo que escribes en el teclado (Read)
        let mut input = String::new();
        io::stdin()
            .read_line(&mut input)
            .expect("Error al leer la entrada");

        // Limpiamos los espacios y el salto de línea (\n) que se genera al presionar Enter
        let input = input.trim();

        // Control de salida: Si el usuario escribe "exit", rompemos el bucle
        if input == "exit" {
            println!("Saliendo de VOSSHELL. ¡Hasta la vista!");
            break;
        }

        // Si presionas Enter sin escribir nada, volvemos a empezar el bucle
        if input.is_empty() {
            continue;
        }

        // Bloque 3: Separar el comando de los argumentos (Evaluate)
        // Ejemplo: "ls -la /home" se convierte en: comando = "ls", argumentos = ["-la", "/home"]
        let mut parts = input.split_whitespace();
        let command = parts.next().unwrap();
        let args: Vec<&str> = parts.collect();

        // Bloque 4: Pedirle a Linux que ejecute el proceso (Print)
        let output = Command::new(command)
            .args(&args)
            .output();

        // Evaluamos si el sistema operativo pudo ejecutar el comando o no
        match output {
            Ok(result) => {
                // Si el comando existía, pintamos su salida estándar (stdout) y sus errores (stderr)
                io::stdout().write_all(&result.stdout).unwrap();
                io::stderr().write_all(&result.stderr).unwrap();
            }
            Err(_) => {
                // Si escribes algo que no existe (ej: "inventado")
                println!("vosshell: comando no encontrado: {}", command);
            }
        }
    }
}
