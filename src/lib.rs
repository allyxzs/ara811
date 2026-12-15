//! ARA 811 · Modelagem 3D — bancada de escultura em arame e argila, local.
//!
//! Primitivas e malhas a partir de descrição textual simples, com
//! transformações, OBJ, volume/área e wireframe com backface culling.
//! Só stdlib: nenhuma crate externa, nenhuma nuvem (o servidor escuta
//! apenas em 127.0.0.1).

pub mod grafico;
pub mod json;
pub mod nucleo;
pub mod web;
