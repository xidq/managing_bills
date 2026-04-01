// use ocrs::*;
use ocrscli::xoxo;
// use regex::Regex;

pub fn organizacja_danych(sciezka: String) -> Vec<String> {
    let tekst = match xoxo(sciezka) {
        Ok(t) => t,
        Err(e) => return vec![format!("error: {}", e)],
    };

    // let testowy_string = "CDeu\nP\nT\nP\nM\n/\nS\nPHU JUBILER 5p.Z 0.0\n02-801 Warszaua ul Pukauska 381\nBut ik SW5S Focus Mal l\n65-427 Zielona G?r Wrorvauska 1/\nOcusesuiss.eu\nNIP 5261032125\n2026-03-1 10:50 844\nPARAGON F ISKALNY\nZegarek Ionmy HilFiger 1710669\n\"1-X460.00 460.00A\n---=~---\nSPRZEDAZ OPODATKOWANA A 460 00\nPIUA 23.00 7 8b.02\nSUMA PTU 86.02\nSUMA PLN 460.00\n00001 #Kasa: 0 Kasjer: 1\n7076-03-17 10:50\nF390E5C0139 BFFCDD24AD6/CD52819FB6078F54\nA CAO 16014/5129\nMAMNMIIM\nNi S45. PA 051/186/2026\nN\nS\n6\nS\nGOTOWKA 450.00PN\n*\nMA\n***** ZaprasZanl Ponowmie ****\nCO\nMPW";

    let mut wynik = Vec::new();

    // Filtry produktów, które będą wyłapywane
    let filtry_produkty = vec![
        "Zegarek", "Jabłko", "Chleb", "Pasek", "Tommy", "jewbox", "large", "opa",
        "tor", "szkat", "toreb", "torba", "torby","naprawa"];

    // Rozdzielanie stringa po liniach
    let linie: Vec<&str> = tekst.split('\n').collect();

    // Zmienne na metadane (całe linie)
    let mut linia_data = String::new();
    let mut linia_suma = String::new();
    let mut linia_ptu = String::new();
    let mut znalezione_produkty = Vec::new();

    // szukanie rzeczy
    for l in linie {
        let linia = l.trim();
        if linia.is_empty() { continue; }

        let linia_upper = linia.to_uppercase();

        // --- Filtr Daty ---
        if linia_data.is_empty() {
            let count_dash = linia.chars().filter(|&c| c == '-').count();
            let count_slash = linia.chars().filter(|&c| c == '/').count();

            if (count_dash >= 2 || count_slash >= 2) && linia.chars().any(|c| c.is_ascii_digit()) {
                let separator = if count_dash >= 2 { '-' } else { '/' };

                // fragmenty wyglądające na date
                // Pierwsze wystąpienia cyfry i ostatnie, odcięcie zbędnych
                let fragmenty: Vec<&str> = linia.split_whitespace().collect();
                for f in fragmenty {
                    let czesci: Vec<&str> = f.split(separator).collect();

                    if czesci.len() >= 3 {
                        // branie cyfr z segmentów - usuwanie kropek etc
                        // let s1 = czesci[0].chars().filter(|c| c.is_digit(10)).collect::<String>();
                        // let s2 = czesci[1].chars().filter(|c| c.is_digit(10)).collect::<String>();
                        // let s3 = czesci[2].chars().filter(|c| c.is_digit(10)).collect::<String>();
                        let s1 = czesci[0].chars().filter(|c| c.is_ascii_digit()).collect::<String>();
                        let s2 = czesci[1].chars().filter(|c| c.is_ascii_digit()).collect::<String>();
                        let s3 = czesci[2].chars().filter(|c| c.is_ascii_digit()).collect::<String>();

                        if s1.is_empty() || s2.is_empty() || s3.is_empty() { continue; }

                        // Logika zamiany formatu i dodawania zer
                        let mut dzien;
                        let mut miesiac;
                        let mut rok;

                        if s1.len() == 4 {
                            // Format: yyyy/mm/dd
                            rok = s1;
                            miesiac = s2;
                            dzien = s3;
                        } else {
                            // Format: dd/mm/yyyy
                            dzien = s1;
                            miesiac = s2;
                            rok = s3;
                        }

                        // Dodawanie brakujących zer na początku
                        if dzien.len() == 1 { dzien = format!("0{}", dzien); }
                        if miesiac.len() == 1 { miesiac = format!("0{}", miesiac); }

                        // Ograniczamy rok do 4 cyfr (na wypadek gdyby OCR dokleił coś do roku)
                        rok = rok.chars().take(4).collect();

                        linia_data = format!("{}/{}/{}", dzien, miesiac, rok);
                        break;
                    }
                }
            }
        }

        // --- FILTR SUMY ---
        if linia_suma.is_empty()
            && (linia_upper.contains("SUMA") || linia_upper.contains("TOTAL"))
            && !linia_upper.contains("PTU")
        {
            // ujednolicenie znaków
            let znormalizowana = linia.replace(',', ".");

            // ogarnięcie tylko cyfr i kropek
            let mut czysta_liczba: String = znormalizowana.chars()
                // .filter(|c| c.is_digit(10) || *c == '.')
                .filter(|c| c.is_ascii_digit() || *c == '.')

                .collect();

            // hmmm, jak na końcu była dodana kropka to tu to czyści
            if czysta_liczba.ends_with('.') {
                czysta_liczba.pop();
            }

            // Jeśli w linii było kilka liczb, bierzemy tylko ostatnią (zazwyczaj to właściwa suma)
            // Jeśli linia to "SUMA PLN 100.50", po filtrze może być ".100.50" lub "100.50"
            let fragmenty: Vec<&str> = czysta_liczba.split_whitespace().collect();
            if let Some(ostatni) = fragmenty.last() {
                linia_suma = ostatni.to_string();
            } else {
                // Jeśli split_whitespace nie zadziałał (bo nie ma spacji), bierzemy całość
                linia_suma = czysta_liczba;
            }
        }

        // --- FILTR PTU ---
        if linia_ptu.is_empty() && linia_upper.contains("PTU") {
            // kropki wszędzie...
            let znormalizowana = linia.replace(',', ".");

            // Zostają tylko cyfry i kropki
            let mut czyste_ptu: String = znormalizowana.chars()
                // .filter(|c| c.is_digit(10) || *c == '.')
                .filter(|c| c.is_ascii_digit() || *c == '.')
                .collect();

            // Usuwanie kropki z końca, jeśli OCR ją tam zostawił
            if czyste_ptu.ends_with('.') {
                czyste_ptu.pop();
            }

            // Jeśli w linii było coś jeszcze (np. "PTU A 23"),
            // bierzemy ostatni fragment, który zazwyczaj jest stawką
            let fragmenty: Vec<&str> = czyste_ptu.split_whitespace().collect();
            if let Some(ostatni) = fragmenty.last() {
                linia_ptu = ostatni.to_string();
            } else {
                linia_ptu = czyste_ptu;
            }
        }

        // Szukaj produktów z filtrów (całe linie)
        for f in &filtry_produkty {
            if linia_upper.contains(&f.to_uppercase()) {
                znalezione_produkty.push(linia.to_string());
                break; // Idź do następnej linii, żeby nie dublować produktu
            }
        }
    }

    // Składanie wektora wynikowego (Vec<String>)
    wynik.push(linia_data);      // Index 0
    wynik.push(linia_suma);      // Index 1
    wynik.push(linia_ptu);       // Index 2

    // Dodawanie wszystkich znalezionych linii produktów
    wynik.extend(znalezione_produkty);

    wynik
}


#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_organizacja_danych() {
        let sciezka = String::from("../image.jpg");

        // wywołanie funkcji
        let wynik = organizacja_danych(sciezka.clone());

        // asercje - sprawdzenie poprawności działania
        println!("{:?}", wynik);
    }
}