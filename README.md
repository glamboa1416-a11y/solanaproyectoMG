# solanaproyectoMullerGonzalo
proyecto creado en el entorno de solana

Autor
Nombre: [Muller Gonzalo Lucas Gamboa]
Proyecto realizado como parte del curso de certificación de Solana Developer.

# Notes CRUD Program on Solana (Anchor)

## Descripción del proyecto

Este proyecto consiste en el desarrollo de un programa backend on-chain en la blockchain de **Solana**, utilizando el framework **Anchor** y el lenguaje **Rust**.

El programa implementa un sistema de gestión de notas que permite realizar operaciones **CRUD (Create, Read, Update, Delete)** sobre notas almacenadas en cuentas derivadas del programa (**PDA - Program Derived Address**).

Cada nota se almacena en una cuenta PDA única asociada al usuario creador.

---

## Objetivo

El objetivo del proyecto es demostrar el desarrollo de un **programa descentralizado en Solana**, utilizando:

- Rust
- Anchor Framework
- Program Derived Addresses (PDA)
- Pruebas automatizadas con TypeScript
- Interacción con el programa mediante Anchor

---

## Tecnologías utilizadas

- **Solana Blockchain**
- **Rust**
- **Anchor Framework**
- **TypeScript**
- **Mocha**
- **Chai**
- **Node.js**

---

## Arquitectura del programa

El programa se compone de tres instrucciones principales:

### 1. Create Note
Permite crear una nueva nota asociada a un usuario.

Parámetros:
- `note_id`
- `title`
- `content`

La cuenta de la nota se deriva mediante una **PDA** utilizando las siguientes seeds:
["note", author.publicKey, note_id]


---

### 2. Update Note
Permite actualizar el título y contenido de una nota existente.

Restricción:
- Solo el **autor de la nota** puede modificarla.

---

### 3. Delete Note
Permite eliminar una nota.

La cuenta de la nota se cierra y los **lamports** se devuelven al autor.

---

## Estructura del proyecto
notes_crud_anchor/
│
├── programs/
│ └── notes_crud_anchor/
│ └── src/
│ └── lib.rs
│
├── tests/
│ └── notes_crud_anchor.ts
│
├── Anchor.toml
├── Cargo.toml
├── package.json
├── tsconfig.json
└── README.md
## Program ID

El programa utiliza el siguiente Program ID:
DjYgTpawpx7Zs7bgGZ1RP6YLpBFADdZCxHbDAV9CnYJ8

---

## Cómo ejecutar el proyecto

### 1. Instalar dependencias
bash
npm install

## Compilar el programa
anchor build

## Ejecutar las pruebas
anchor test

## Se implementaron pruebas automatizadas para validar el funcionamiento del programa:

✔ Create Note

✔ Update Note

✔ Delete Note

## Resultado Esperado
3 passing

## Seguridad del programa

El programa implementa validaciones para garantizar:

Solo el autor puede modificar la nota

Solo el autor puede eliminar la nota

Longitud máxima de título y contenido

Validación de PDA mediante seeds


