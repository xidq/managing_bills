use crate::no_sync::haslo::TAJNE_HASLO;

/// IO, przekładanko bitów
pub(crate) fn aplikuj_xor(dane: &mut [u8]) {
    let klucz = TAJNE_HASLO.as_bytes();
    for (i, bajt) in dane.iter_mut().enumerate() {
        // Operator ^ to właśnie XOR w Rust
        *bajt ^= klucz[i % klucz.len()];
    }
}