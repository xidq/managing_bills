use std::fs::{OpenOptions, read, File};
use std::io::{Write, self, Read,/* Cursor */};
use std::path::PathBuf;
use crate::operacje::xor::aplikuj_xor;
use crate::ui::app::OdczytanyRachunek;
use iced::widget::image::Handle;
// use crate::operacje::zapis_do_binarki::OdczytanyRachunek;


// funkcja zapisująca dane do pliku binarnego
pub fn zapis_do_pliku(dane: (String, f32, f32, Vec<String>, PathBuf, String, String)) -> io::Result<()> {
    let (data, cena, podatek, elementy_vec, sciezka_foto, nazwa, waluta) = dane;

    let mut sciezka_pliku = dirs::document_dir()
        .ok_or_else(|| io::Error::new(io::ErrorKind::NotFound, "Nie znaleziono folderu Dokumenty"))?;
    sciezka_pliku.push("reciptdata.rjerz");

    let elementy_str = elementy_vec.join(", ");
    let metadane_str = format!("{}&&&{}&&&{}&&&{}&&&{}&&&{}", data, cena, podatek, elementy_str, nazwa, waluta);

    // Konwertuje na bity i szyfruje metadane
    let mut metadane_bytes = metadane_str.into_bytes();
    aplikuj_xor(&mut metadane_bytes);

    // Wczytywanie foty i szyf. bitów obrazu
    let mut foto_bytes = read(&sciezka_foto).unwrap_or_default();
    aplikuj_xor(&mut foto_bytes);

    let mut plik = OpenOptions::new().create(true).append(true).open(sciezka_pliku)?;

    // Zapisujemy: [Długość][Zaszyfrowane dane]
    plik.write_all(&(metadane_bytes.len() as u64).to_le_bytes())?;
    plik.write_all(&metadane_bytes)?;

    plik.write_all(&(foto_bytes.len() as u64).to_le_bytes())?;
    plik.write_all(&foto_bytes)?;

    Ok(())
}

// fn odczytywania danych z pliku
pub fn odczytaj_z_pliku() -> io::Result<Vec<OdczytanyRachunek>> {
    // wybrałem ścieżkę do folderu z docs, zawsze można inną...
    let mut sciezka_pliku = dirs::document_dir()
        .ok_or_else(|| io::Error::new(io::ErrorKind::NotFound, "Brak folderu Dokumenty"))?;
    sciezka_pliku.push("reciptdata.rjerz");

    if !sciezka_pliku.exists() { return Ok(vec![]); }

    let mut plik = File::open(sciezka_pliku)?;
    let mut wyniki = Vec::new();

    loop {
        let mut len_buf = [0u8; 8];
        if let Err(e) = plik.read_exact(&mut len_buf) {
            if e.kind() == io::ErrorKind::UnexpectedEof { break; }
            return Err(e);
        }
        let text_len = u64::from_le_bytes(len_buf) as usize;

        let mut text_bytes = vec![0u8; text_len];
        plik.read_exact(&mut text_bytes)?;

        // deszyfracja
        aplikuj_xor(&mut text_bytes);
        let caly_string = String::from_utf8_lossy(&text_bytes).to_string();
        // split przez uprzednio dodane znaki
        let czesci: Vec<String> = caly_string.split("&&&").map(|s| s.to_string()).collect();

        // if let Err(_) = plik.read_exact(&mut len_buf) { break; }
        if plik.read_exact(&mut len_buf).is_err(){break;} // lekka zmiana
        let foto_len = u64::from_le_bytes(len_buf) as usize;

        let mut foto_bytes = vec![0u8; foto_len];
        plik.read_exact(&mut foto_bytes)?;

        // ODSZYFROWUJEMY bity zdjęcia
        aplikuj_xor(&mut foto_bytes);

        let handle = Handle::from_bytes(foto_bytes.clone());

        if czesci.len() >= 5 {
            wyniki.push(OdczytanyRachunek {
                data: czesci[0].clone(),
                cena: czesci[1].clone(),
                podatek: czesci[2].clone(),
                elementy: czesci[3].clone(),
                nazwa: czesci[4].clone(),
                waluta: czesci[5].clone(),
                foto_handle: handle,
                foto_raw: foto_bytes,
            });
        }
    }
    Ok(wyniki)
}

pub fn nadpisz_plik_binarny(rachunki: Vec<OdczytanyRachunek>) -> Result<(), String> {
    let mut sciezka_pliku = dirs::document_dir()
        .ok_or_else(|| "Nie znaleziono folderu Dokumenty".to_string())?;
    sciezka_pliku.push("reciptdata.rjerz");

    let mut plik = File::create(sciezka_pliku).map_err(|e| e.to_string())?;

    for r in rachunki {
        let metadane = format!("{}&&&{}&&&{}&&&{}&&&{}&&&{}", r.data, r.cena, r.podatek, r.elementy, r.nazwa, r.waluta);
        let mut m_bytes = metadane.into_bytes();

        // Szyfrujemy przed nadpisaniem
        aplikuj_xor(&mut m_bytes);

        plik.write_all(&(m_bytes.len() as u64).to_le_bytes()).map_err(|e| e.to_string())?;
        plik.write_all(&m_bytes).map_err(|e| e.to_string())?;

        // Zdjęcie w foto_raw jest już odszyfrowane (bo pochodzi z odczytaj_z_pliku),
        // trzeba ponownie zaszyfrować.
        // w sumie foto raw to jest aby nie bawić się z tym iced wyświetlanym obrazem
        let mut f_bytes = r.foto_raw.clone();
        aplikuj_xor(&mut f_bytes);

        plik.write_all(&(f_bytes.len() as u64).to_le_bytes()).map_err(|e| e.to_string())?;
        plik.write_all(&f_bytes).map_err(|e| e.to_string())?;
    }
    Ok(())
}