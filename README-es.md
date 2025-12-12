# xoce_tools 🦀

<div align="left">
  <a href="./README.md">
    <img src="https://img.shields.io/badge/English_README-1a5fb4?style=for-the-badge&logo=googletranslate&logoColor=white" alt="English README">
  </a>
</div>

## 📚 Resumen

Colección de herramientas personales para Rust. Diseñadas para ser **rápidas**, **ligeras** y **minimalistas**.

## 🚀 Ventajas

- **Minimalista**: Sin dependencias pesadas, solo lo esencial.
- **Ligera**: Código optimizado para no inflar tus binarios.
- **Rápida**: Implementaciones directas y eficientes.

## 📦 Contenido

Actualmente incluye utilidades para entrada de datos en consola:

- `inputstr(text: &str) -> String`: Solicita una cadena de texto al usuario.
- `inputall<T>(text: &str) -> T`: Solicita y convierte automáticamente cualquier tipo de dato (enteros, flotantes, booleanos, etc.).

## 🛠️ Mini Tutorial: Cómo usarla en tus proyectos

Puedes usar esta librería en cualquier otro proyecto de Rust agregándola directamente desde tu repositorio (local o remoto).

### Paso 1: Agregar la dependencia

Abre el archivo `Cargo.toml` de tu nuevo proyecto y agrega `xoce_tools` en la sección `[dependencies]`.

**Opción A: Usando Git/GitHub (Recomendado)**
```toml
[dependencies]
xoce_tools = { git = "https://github.com/Kat404/xoce_tools.git", branch = "master" }
```

**Opción B: Usando la librería localmente (en tu misma PC)** <br>
<small>La librería tiene que estar dentro de la **misma carpeta madre** que el proyecto en el que desees utilizarla</small>

```toml
[dependencies]
xoce_tools = { path = "../xoce_tools" }
```

### Paso 2: Usarla en tu código (`main.rs`)

```rust
use xoce_tools::{inputstr, inputall};

fn main() {
    // Ejemplo de texto
    let nombre = inputstr("¿Cómo te llamas?");
    println!("Hola, {}!", nombre);

    // Ejemplo de números (o cualquier otro tipo)
    let edad: u32 = inputall("¿Cuántos años tienes?");
    println!("Tienes {} años.", edad);
}
```

## 📜 Licencia

Esta librería de Rust cuenta con una (des)lincecia total y completamente libre, para más información consulta más detalles sobre [Unlicense](https://choosealicense.com/licenses/unlicense/)

---
