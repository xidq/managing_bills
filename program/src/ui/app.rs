// --------------------------------USE----------------------------------------------
use iced::{
    // gradient::{ColorStop},
    Radians, Background, Border,
    Shadow, Vector, Alignment,
    Element, Length, Task,
    Event, /* window, */ Color,
    /* Rotation, */ color,
    widget::{
        button, column, container,
        row, scrollable, text,
        image, text_input,
        operation::{
            scroll_to, AbsoluteOffset
        },
    },
};
use std::path::PathBuf;
use crate::operacje::ogarnianie_rachunku::organizacja_danych;
use iced_aw::ContextMenu;
use iced_widget::stack;
use crate::ui::jezyki::Language;






#[derive(Debug, Clone)]
pub struct OdczytanyRachunek {
    pub data: String,
    pub cena: String,
    pub podatek: String,
    pub elementy: String,
    pub foto_handle: image::Handle,
    pub foto_raw: Vec<u8>, // To jest te foto jednak do obsługi ponownego zapisu/nadpisu
    pub nazwa:String,
    pub waluta:String,
}
pub struct Program {
    // pub pozycje: Vec<String>,
    pub pokazu_zdjecie: bool,
    pub sciezka_obrazu: Option<PathBuf>,
    temp_data:String,
    temp_cena:String,
    temp_nazwa:String,
    temp_podatek:String,
    temp_waluta:String,
    temp_waluta_format:String,
    temp_elementy: String,
    temp_elementy_vec: Vec<String>,
    temp_cena_f32: f32,
    temp_podatek_f32: f32,
    odczyt_data:String,
    odczyt_cena:String,
    odczyt_podatek:String,
    odczyt_elementy: String,
    odczyt_elementy_vec: Vec<String>,
    odczyt_cena_f32: f32,
    odczyt_podatek_f32: f32,
    odczyt_danych:Vec<String>,
    pub zapisane_rachunki: Vec<OdczytanyRachunek>,
    pub wybrany_index: Option<usize>,
    pub is_loading: bool,
    pub edytowany_index: Option<usize>,
    pub czy_powiekszony: bool,
    scroll_id: iced::widget::Id,
    pub ostatnie_klikniecie: std::time::Instant,
    szerokosc_powiekszonego_foto: f32,
    wysokosc_powiekszonego_foto: f32,
    pub czy_filtrowanie: bool,
    filter_nazwa: String,
    filter_data_od: String,
    filter_data_do: String,
    filter_cena_od: String,
    filter_cena_do: String,
    filter_elementy: String,
    pub jezyk: Language,

}

#[derive(Debug, Clone)]
pub enum Message {
    AkcjaNaglowka(usize),
    ToggleImage,
    FileDropped(PathBuf),
    OcrResult(Vec<String>),
    EventOccurred(Event),
    DataChanged(String),
    NazwaChanged(String),
    CenaChanged(String),
    ElementyChanged(String),
    PodatekChanged(String),
    DodajClicked,
    AnulujClicked,
    ZapisZakonczony(Result<(), String>),
    WczytajDane,
    DaneWczytane(Vec<OdczytanyRachunek>),
    WybierzRachunek(usize),
    CtxMenuUsun(usize),
    CtxMenuEdytuj(usize),
    CtxMenuKopiuj(usize),
    CtxMenuSchowekZaktualizowany(Result<(), String>),
    ZatwierdzEdycje,
    ZmienPowiekszenie,
    ToggleFiltrowanie,
    FilterNazwaChanged(String),
    FilterDataOdChanged(String),
    FilterDataDoChanged(String),
    FilterCenaOdChanged(String),
    FilterCenaDoChanged(String),
    FilterElementyChanged(String),
    ZmienJezyk(Language),
}

pub fn procesuj_input_ceny(input: &str) -> (String, String, f32) {
    let mut liczby_str = String::new();
    let mut litery_str = String::new();

    for c in input.chars() {
        if c.is_ascii_digit() || c == '.' || c == ',' {
            liczby_str.push(c);
        } else if c.is_alphabetic() || "$€£¥".contains(c) {
            litery_str.push(c);
        }
    }

    // Czyszczenie i mapowanie waluty
    let waluta_raw = litery_str.to_lowercase().trim().to_string();
    let znormalizowana_waluta = match waluta_raw.as_str() {
        "pln" | "zł" | "zl" | "złotych" | "zlotych" | "zlotys" => "zł",
        "usd" | "$" | "dolar" | "dolary" | "dolarów" => "$",
        "eur" | "euro" | "€" => "€",
        "gbp" | "funt" | "funty" | "pounds" | "£" => "£",
        "huf" | "ft" | "forint" | "forinty" => "Ft",
        "czk" | "kc" | "korona" | "korony" | "korun" => "Kč",
        "jpy" | "cny" | "jen" | "jemy" | "yuan" | "¥" => "¥",
        "chf" | "frank" | "franki" => "CHF",
        "nok" | "sek" | "dkk" | "kr" => "kr",
        "uah" | "hrywna" | "hrywny" | "₴" => "₴",
        "try" | "lira" | "lire" | "türk" | "₺" => "₺",
        "ron" | "lei" | "leu" => "lei",
        "rub" | "rubel" | "ruble" | "₽" => "₽",
        _ => {
            if waluta_raw.is_empty() {
                "zł" // Domyślna waluta
            } else {
                waluta_raw.as_str() // Jeśli wpisane coś egzotycznego, to zostaje
            }
        }
    }.to_string();

    // Parsowanie liczby na f32
    let kwota_f32 = liczby_str
        .replace(',', ".")
        .parse::<f32>()
        .unwrap_or(0.0);

    (liczby_str, znormalizowana_waluta, kwota_f32)
}

impl Program {



    fn czy_pasuje(&self, r: &OdczytanyRachunek) -> bool {
        // Nazwa
        if !self.filter_nazwa.is_empty() && !r.nazwa.to_lowercase().contains(&self.filter_nazwa.to_lowercase()) {
            return false;
        }
        // Elementy
        if !self.filter_elementy.is_empty() && !r.elementy.to_lowercase().contains(&self.filter_elementy.to_lowercase()) {
            return false;
        }
        // Kwota OD
        if let Ok(od) = self.filter_cena_od.replace(',', ".").parse::<f32>() {
            let cena_r = r.cena.replace(',', ".").parse::<f32>().unwrap_or(0.0);
            if cena_r < od { return false; }
        }
        // Kwota DO
        if let Ok(do_kw) = self.filter_cena_do.replace(',', ".").parse::<f32>() {
            let cena_r = r.cena.replace(',', ".").parse::<f32>().unwrap_or(0.0);
            if cena_r > do_kw { return false; }
        }
        // Data zawiera
        if !self.filter_data_od.is_empty() && !r.data.contains(&self.filter_data_od) {
            return false;
        }

        true
    }

    fn reset_ocr(&mut self) {

        self.sciezka_obrazu = None;
        self.temp_data = String::from("dd/mm/yyyy");
        self.temp_cena = String::from("0.00");
        self.temp_podatek = String::from("0.00%");
        self.temp_elementy = String::from("");
        self.temp_elementy_vec = vec![];
        self.temp_cena_f32 = 0.0;
        self.temp_podatek_f32 = 0.0;
        self.is_loading = false;
        self.edytowany_index = None;
        self.temp_nazwa = String::new();
        self.temp_waluta = String::new();
        self.temp_waluta_format = String::new();

    }


    pub fn new() -> (Self, Task<Message>) {
        (
            Self {

                // pozycje: vec![],
                pokazu_zdjecie: true,
                sciezka_obrazu: None,
                temp_data: String::from("dd/mm/yyyy"),
                temp_cena: String::from("0.00"),
                temp_nazwa: "".to_string(),
                temp_podatek: String::from("0.00%"),
                temp_waluta: "".to_string(),
                temp_waluta_format: "".to_string(),
                temp_elementy: String::from(""),
                temp_elementy_vec: vec![],
                temp_cena_f32: 0.0,
                temp_podatek_f32: 0.0,
                odczyt_data: "".to_string(),
                odczyt_cena: "".to_string(),
                odczyt_podatek: "".to_string(),
                odczyt_elementy: "".to_string(),
                odczyt_elementy_vec: vec![],
                odczyt_cena_f32: 0.0,
                odczyt_podatek_f32: 0.0,
                odczyt_danych: vec![],
                zapisane_rachunki: vec![],
                wybrany_index: None,
                is_loading: false,

                edytowany_index: None,
                czy_powiekszony: false,
                scroll_id: iced::widget::Id::unique(),
                ostatnie_klikniecie: std::time::Instant::now(),
                szerokosc_powiekszonego_foto: 1024.0,
                wysokosc_powiekszonego_foto: 1024.0,
                czy_filtrowanie: false,
                filter_nazwa: "".to_string(),
                filter_data_od: "".to_string(),
                filter_data_do: "".to_string(),
                filter_cena_od: "".to_string(),
                filter_cena_do: "".to_string(),
                filter_elementy: "".to_string(),
                jezyk: Language::PL,
            },
            // hmmm, wywoływanie aktualizacji z pliku zaraz po uruchomieniu programu? to tutaj!
            Task::done(Message::WczytajDane),

        )
    }

// No i tutaj się zaczyna... wszystkie 'eventy' są zawarte tutaj, aktualizacje etc...
    pub fn update(&mut self, message: Message) -> Task<Message> {

        match message {

            Message::ToggleFiltrowanie => {
                self.czy_filtrowanie = !self.czy_filtrowanie;
                if self.czy_filtrowanie {
                    self.wybrany_index = None;
                    self.edytowany_index = None;
                }
            }
            Message::FilterNazwaChanged(s) => self.filter_nazwa = s,
            Message::FilterCenaOdChanged(s) => self.filter_cena_od = s,
            Message::FilterCenaDoChanged(s) => self.filter_cena_do = s,
            Message::FilterElementyChanged(s) => self.filter_elementy = s,
            Message::FilterDataOdChanged(s) => self.filter_data_od = s,
            Message::FilterDataDoChanged(s) => self.filter_data_do = s,

            Message::WczytajDane => {

                return Task::perform(
                    async {
                        crate::operacje::zapis_do_binarki::odczytaj_z_pliku().unwrap_or_default()
                    },
                    Message::DaneWczytane
                );

            }


            Message::DaneWczytane(dumdum) => {
                self.zapisane_rachunki = dumdum;
            }


            Message::WybierzRachunek(index) => {
                // Jeśli klikasz w to, co już jest wybrane -> odznacz (None)
                // W przeciwnym razie -> zaznacz nowy index
                if self.wybrany_index == Some(index) {
                    self.wybrany_index = None;
                } else {
                    self.wybrany_index = Some(index);
                    // Wyczyszczenie trybu OCR, gdy przeglądamy historię
                    self.sciezka_obrazu = None;
                }
            }


            Message::ZapisZakonczony(Ok(_)) => {
                println!("Zapisano! Odświeżam listę...");
                return Task::done(Message::WczytajDane); // Automatyczne odświeżenie po dodaniu
            }


            Message::OcrResult(odczyt) => {
                self.is_loading = false;
                // Tutaj wklejasz swoją logikę przypisywania danych, którą miałeś wcześniej:
                if let Some(data) = odczyt.first() {
                    self.temp_data = data.clone();
                }

                if let Some(cena_raw) = odczyt.get(1) {
                    // Wykorzystujemy naszą nową funkcję
                    let (tylko_liczby, waluta, kwota_f32) = procesuj_input_ceny(cena_raw);

                    self.temp_cena = tylko_liczby; // W polu tekstowym zostawiamy same cyfry
                    self.temp_waluta = waluta;     // Zapisujemy znormalizowany symbol
                    self.temp_cena_f32 = kwota_f32;
                }
                if let Some(podatek) = odczyt.get(2) {

                    self.temp_podatek = podatek.clone(); // <--- TO MA BYĆ temp_podatek
                    if let Ok(val) = self.temp_podatek.replace(',', ".").parse::<f32>() {
                        self.temp_podatek_f32 = val;
                    }

                }

                self.odczyt_danych = odczyt;

            }

            Message::DataChanged(mut nowa_data) => {
                // 1. Ograniczamy długość do 10 znaków (dd/mm/yyyy)
                if nowa_data.len() > 10 {
                    return Task::none();
                }

                // 2. Pobieramy długość przed i po, żeby wiedzieć czy użytkownik pisał czy usuwał
                let stara_dlugosc = self.temp_data.len();
                let nowa_dlugosc = nowa_data.len();

                // 3. Jeśli użytkownik DOPISUJE (nie usuwa)
                if nowa_dlugosc > stara_dlugosc
                    // Dodaj separator po 2 i 5 znaku (jeśli go tam nie ma)
                    && (nowa_dlugosc == 2 || nowa_dlugosc == 5) {
                        nowa_data.push('/');

                }

                // 4. Prosta walidacja cyfr (blokujemy litery)
                if nowa_data.chars().all(|c| c.is_ascii_digit() || c == '/') {
                    // Sprawdzenie dni (pierwsze 2 znaki)
                    if nowa_data.len() >= 2 &&
                         let Ok(dzien) = nowa_data[0..2].parse::<u32>()
                            && dzien > 31 { return Task::none(); } // Ignoruj błędny wpis
                        

                    // Sprawdzenie miesięcy
                    if nowa_data.len() >= 5 &&
                         let Ok(miesiac) = nowa_data[3..5].parse::<u32>()
                            && miesiac > 12 { return Task::none(); } // Ignoruj błędny wpis


                    self.temp_data = nowa_data;

                }
            }

            Message::NazwaChanged(nowa_nazwa) => {
                self.temp_nazwa = nowa_nazwa;
            }

            Message::CenaChanged(nowa_cena) => {
                // 1. Zapisujemy DOKŁADNIE to, co wpisuje użytkownik (żeby nie blokować klawiatury)
                self.temp_cena = nowa_cena;

                // 2. W tle analizujemy ten tekst
                let (tylko_liczby, waluta, kwota_f32) = procesuj_input_ceny(&self.temp_cena);

                // 3. Aktualizujemy wartości logiczne
                self.temp_cena_f32 = kwota_f32;

                // 4. Walutę aktualizujemy tylko, jeśli faktycznie coś sensownego znaleziono
                // (żeby nie nadpisywać "zł" pustym znakiem w trakcie pisania)
                if !waluta.is_empty() {
                    self.temp_waluta = waluta;
                }
                println!("Cena: {}", self.temp_cena_f32);
                println!("Waluta: {}", self.temp_waluta);
                println!("tylko liczby: {}", tylko_liczby);
            }

            Message::PodatekChanged(nowy_podatek) => {
                self.temp_podatek = nowy_podatek;
                if let Ok(val) = self.temp_podatek.replace(',', ".").parse::<f32>() {
                    self.temp_podatek_f32 = val;
                }
            }

            Message::ElementyChanged(nowe_elementy) => {
                self.temp_elementy = nowe_elementy;
                // Opcjonalnie aktualizuj wektor, jeśli go potrzebujesz do zapisu
                self.temp_elementy_vec = self.temp_elementy.split(',').map(|s| s.trim().to_string()).collect();
            }

            Message::AkcjaNaglowka(id) => println!("Przycisk: {}", id),

            Message::ToggleImage => self.pokazu_zdjecie = !self.pokazu_zdjecie,

            Message::AnulujClicked => {
                self.reset_ocr();
            }

            Message::DodajClicked => {
                // dane do zapisu (klonowane, by wysłać do wątku)
                let dane_do_zapisu = (
                    self.temp_data.clone(),
                    self.temp_cena_f32,
                    self.temp_podatek_f32,
                    self.temp_elementy_vec.clone(),
                    self.sciezka_obrazu.clone().unwrap_or_default(),
                    self.temp_nazwa.clone(),
                    self.temp_waluta.clone(),
                );

                // Resetuje UI od razu, by użytkownik mógł wrzucić następne foto
                self.reset_ocr();

                // Asynchroniczny zapis
                return Task::perform(
                    async move {
                        tokio::task::spawn_blocking(move || {
                            crate::operacje::zapis_do_binarki::zapis_do_pliku(dane_do_zapisu
                                .clone())
                                .expect("Oh no... nie powiódł się zapis do pliku");
                            println!("Zapisywanie: {:?}", dane_do_zapisu);
                            Ok(())
                        })
                            .await
                            .unwrap_or(Err("Błąd wątku".to_string()))
                    },
                    Message::ZapisZakonczony,
                );
            }

            Message::ZapisZakonczony(result) => {
                if let Err(e) = result {
                    println!("Błąd zapisu: {}", e);
                } else {
                    println!("Zapisano pomyślnie!");
                }
            }


            Message::EventOccurred(event) => {
                match event {

                    Event::Window(iced::window::Event::FileDropped(path)) => {
                        self.wybrany_index = None;
                        self.is_loading = true;
                        self.sciezka_obrazu = Some(path.clone());
                        let path_str = path.to_string_lossy().to_string();

                        return Task::perform(
                            async move {
                                tokio::task::spawn_blocking(move || organizacja_danych(path_str))
                                    .await
                                    .unwrap_or_default()
                            },
                            Message::OcrResult,
                        );
                    }

                    // --- Obsługa Delete ---
                    Event::Keyboard(iced::keyboard::Event::KeyPressed { key, .. }) => {
                        if let iced::keyboard::Key::Named(iced::keyboard::key::Named::Delete) = key
                        && let Some(index) = self.wybrany_index {
                             return Task::done(Message::CtxMenuUsun(index));
                        }
                    }
                    _ => {}
                }
            }

            Message::CtxMenuUsun(index) => {
                // Usuwane z RAM
                self.zapisane_rachunki.remove(index);
                self.wybrany_index = None;

                // Nadpisywanie binarki bez danego elementu
                let nowa_lista = self.zapisane_rachunki.clone();
// z tego co pamiętam z innych gui, miałem trochę wyzwania z async i Tokio... a tutaj?
                // tyle i działa ;D
                return Task::perform(
                    async move {
                        crate::operacje::zapis_do_binarki::nadpisz_plik_binarny(nowa_lista)
                    },
                    Message::ZapisZakonczony
                );
            }

            Message::CtxMenuKopiuj(index) => {
                if let Some(r) = self.zapisane_rachunki.get(index) {
                    let tekst_do_skopiowania = format!(
                        "Rachunek z dnia: {}\nSuma: {} {}\nVAT: {}\nProdukty: {}",
                        r.data, r.cena, r.waluta, r.podatek, r.elementy
                    );
                    // Iced 0.14 ma wbudowane zadanie do schowka
                    return iced::clipboard::write(tekst_do_skopiowania);
                }
            }

            Message::CtxMenuEdytuj(index) => {
                if let Some(r) = self.zapisane_rachunki.get(index) {
                    // Przełączamy dane z historii do pól edycji (OCR)
                    self.temp_data = r.data.clone();
                    self.temp_cena = r.cena.clone();
                    self.temp_podatek = r.podatek.clone();
                    self.temp_elementy = r.elementy.clone();
                    self.temp_nazwa = r.nazwa.clone();
                    self.edytowany_index = Some(index);

                    self.temp_waluta = r.waluta.clone();
                    // Parsuje liczby do podglądu
                    self.temp_cena_f32 = r.cena.replace(',', ".").parse::<f32>().unwrap_or(0.0);
                    self.temp_podatek_f32 = r.podatek.replace("%", "").replace(',', ".").parse::<f32>().unwrap_or(0.0);

                    // Czyści index, żeby pokazać panel edycji zamiast podglądu
                    // Odznaczamy niebieskie podświetlenie na liście,
                    // żeby UI wyświetlało menu Edycji a nie podglądu
                    self.wybrany_index = None;
                    self.sciezka_obrazu = None;
                }
            }
            Message::ZmienPowiekszenie => {
                let teraz = std::time::Instant::now();
                let odstep = teraz.duration_since(self.ostatnie_klikniecie);
                self.ostatnie_klikniecie = teraz;

                // Sprawdzamy Double Click
                if odstep.as_millis() < 300 {
                    self.czy_powiekszony = !self.czy_powiekszony;

                    // Jeśli pomniejszamy, zwracamy Task przewijający
                    if !self.czy_powiekszony {
                        // Używamy funkcji z iced::widget::operation
                        return scroll_to(
                            self.scroll_id.clone(),
                            AbsoluteOffset {
                                x: Some(0.0), // Dokumentacja mówi o Option<f32>
                                y: Some(0.0)
                            }
                        );
                    }
                }

                // Opcjonalnie można by dać jako dodatkowe zabezpieczenie,
                // jednak jest poniżej a z tym w tym miejscu nie działą

                // Task::none()
            }
            Message::ZmienJezyk(nowy_jezyk) => {
                self.jezyk = nowy_jezyk;
            }
            Message::ZatwierdzEdycje => {
                if let Some(idx) = self.edytowany_index {
                    // aktualizacja elementu w wektorze w RAM
                    if let Some(r) = self.zapisane_rachunki.get_mut(idx) {
                        r.data = self.temp_data.clone();
                        r.nazwa = self.temp_nazwa.clone();
                        r.cena = self.temp_cena_f32.to_string();
                        r.podatek = self.temp_podatek.clone();
                        r.elementy = self.temp_elementy.clone();
                        r.waluta = self.temp_waluta.clone();
                    }

                    let nowa_lista = self.zapisane_rachunki.clone();
                    self.edytowany_index = None;
                    self.reset_ocr();

                    // 2. Nadpisujemy plik binarny
                    return Task::perform(
                        async move { crate::operacje::zapis_do_binarki::nadpisz_plik_binarny(nowa_lista) },
                         Message::ZapisZakonczony
                    );
                }
            }
            _ => {}
        }
        Task::none()
    }



    pub fn subscription(&self) -> iced::Subscription<Message> {
        iced::event::listen().map(Message::EventOccurred)
    }


    // No... to teraz ui...
/*
     ░▒▓██████▓▒░ ░▒▓██████▓▒░░▒▓███████▓▒░ ░▒▓██████▓▒░
    ░▒▓█▓▒░░▒▓█▓▒░▒▓█▓▒░░▒▓█▓▒░▒▓█▓▒░░▒▓█▓▒░▒▓█▓▒░░▒▓█▓▒░
    ░▒▓█▓▒░      ░▒▓█▓▒░░▒▓█▓▒░▒▓█▓▒░░▒▓█▓▒░▒▓█▓▒░░▒▓█▓▒░
    ░▒▓█▓▒▒▓███▓▒░▒▓█▓▒░░▒▓█▓▒░▒▓███████▓▒░░▒▓████████▓▒░
    ░▒▓█▓▒░░▒▓█▓▒░▒▓█▓▒░░▒▓█▓▒░▒▓█▓▒░░▒▓█▓▒░▒▓█▓▒░░▒▓█▓▒░
    ░▒▓█▓▒░░▒▓█▓▒░▒▓█▓▒░░▒▓█▓▒░▒▓█▓▒░░▒▓█▓▒░▒▓█▓▒░░▒▓█▓▒░
     ░▒▓██████▓▒░ ░▒▓██████▓▒░░▒▓█▓▒░░▒▓█▓▒░▒▓█▓▒░░▒▓█▓▒░
*/
    pub fn view(&self) -> Element<'_, Message> {

        // let kat = Radians(std::f32::consts::PI);

        // tworzenie tablicy 8 opcji ColorStop (zgodnie z dokumentacją: [Option<ColorStop>; 8])
        // let mut stops = [None; 8];
        // stops[0] = Some(ColorStop { offset: 0.0, color: Color::from_rgb(0.1, 0.1, 0.1) });
        // stops[1] = Some(ColorStop { offset: 1.0, color: Color::from_rgb(0.4, 0.4, 0.4) });

        // struktura Linear
        // let dane_linear = iced::gradient::Linear::new(
        //     kat
        // );
        // --- NAGŁÓWEK ---
        let naglowek = row![
            button(self.jezyk.t("skanuj")).on_press(Message::AkcjaNaglowka(1)),
            button(self.jezyk.t("zapisz")).on_press(Message::AkcjaNaglowka(2)),
            button(self.jezyk.t("export")).on_press(Message::AkcjaNaglowka(3)),

    iced::widget::space::horizontal().width(Length::Fill),

    row![
        button("PL").on_press(Message::ZmienJezyk(Language::PL))
            .style(if self.jezyk == Language::PL { button::primary } else { button::secondary }),
        button("EN").on_press(Message::ZmienJezyk(Language::EN))
            .style(if self.jezyk == Language::EN { button::primary } else { button::secondary }),
                //dodany bo tak se chciałem, raczej zostanie usunięty bądź uzupełniony
        button("HU").on_press(Message::ZmienJezyk(Language::HU))
            .style(if self.jezyk == Language::HU { button::primary } else { button::secondary }),
    ].spacing(5)

    ]
            .spacing(10)
            .padding(10)
            .width(Length::Fill)
            .align_y(Alignment::Center);
/*
        ░▒▓█▓▒░      ░▒▓████████▓▒░▒▓█▓▒░░▒▓█▓▒░░▒▓█▓▒░░▒▓██████▓▒░
        ░▒▓█▓▒░      ░▒▓█▓▒░      ░▒▓█▓▒░░▒▓█▓▒░░▒▓█▓▒░▒▓█▓▒░░▒▓█▓▒░
        ░▒▓█▓▒░      ░▒▓█▓▒░      ░▒▓█▓▒░░▒▓█▓▒░░▒▓█▓▒░▒▓█▓▒░░▒▓█▓▒░
        ░▒▓█▓▒░      ░▒▓██████▓▒░ ░▒▓█▓▒░░▒▓█▓▒░░▒▓█▓▒░▒▓████████▓▒░
        ░▒▓█▓▒░      ░▒▓█▓▒░      ░▒▓█▓▒░░▒▓█▓▒░░▒▓█▓▒░▒▓█▓▒░░▒▓█▓▒░
        ░▒▓█▓▒░      ░▒▓█▓▒░      ░▒▓█▓▒░░▒▓█▓▒░░▒▓█▓▒░▒▓█▓▒░░▒▓█▓▒░
        ░▒▓████████▓▒░▒▓████████▓▒░░▒▓█████████████▓▒░░▒▓█▓▒░░▒▓█▓▒░
*/
        // --- LEWY REGION (Scrollable + Loop) ---
        let mut lista_widget = iced::widget::Column::<'_, Message, iced::Theme, iced::Renderer>::new()
            .spacing(5);

        for (i, rachunek) in self.zapisane_rachunki.iter().enumerate() {
            // Pasek z równymi odstępami: Data | Cena | Podatek
            let pasek = button(
                row![
                    text(&rachunek.data).width(Length::FillPortion(2)),
                    text(if rachunek.nazwa.len() > 12 {
                        format!("{}...{}",&rachunek.nazwa.chars().take(12).collect::<String>(),
                            &rachunek.nazwa[&rachunek.nazwa.len()-2..] )
                    }else{
                        rachunek.nazwa.to_string()
                    }).width(Length::FillPortion(2)),
                    text(format!(
                        "{:.2} {}",
                        rachunek.cena.replace(',', ".").parse::<f32>().unwrap_or(0.0),
                        rachunek.waluta
                    )).width(Length::FillPortion(1)),
                    // text(format!("{:.2} {}", 13.5_f32, "zł")).width(Length::FillPortion(1)),
                    text(format!("{} %",&rachunek.podatek)).width(Length::FillPortion(1)),
                ].padding(10)
            )
            .on_press(Message::WybierzRachunek(i))
            .width(Length::Fill)
            .style(if self.wybrany_index == Some(i) { button::primary } else { button::secondary });

            lista_widget = lista_widget.push(
                ContextMenu::new(
                    pasek,
                    move || {  //żeby przenieść i
                        column![
                            button(self.jezyk.t("fnc_delete")).on_press(Message::CtxMenuUsun(i)).width(Length::Fill),
                            button(self.jezyk.t("fnc_edit")).on_press(Message::CtxMenuEdytuj(i)).width(Length::Fill),
                            button(self.jezyk.t("fnc_copy")).on_press(Message::CtxMenuKopiuj(i)).width(Length::Fill),
                        ]
                        .padding(5)
                        .spacing(5)
                        .width(Length::Fixed(100.0)) // Szerokość menu
                        .into()
                    }
                )
            )
        }

        let lewy_region = column![
        // --- NAGŁÓWEK ---
        row![
            text(self.jezyk.t("window_main_history")).size(20),
            button(if self.czy_powiekszony { self.jezyk.t("window_filter_close")} else { self.jezyk.t("window_filter_open") })
                .on_press(Message::ToggleFiltrowanie)
                .style(if self.czy_filtrowanie { button::primary } else { button::secondary })
        ].spacing(10).align_y(Alignment::Center),

        // --- STACK Z WARSTWAMI ---
        stack![
            // WARSTWA 0 (NA SAMYM SPODZIE): Gradient
            container("")
                .width(Length::Fill)
                .height(Length::Fill)
                .style(move |_| {
                    let gradient = iced::gradient::Linear::new(Radians(0.0))
                        .add_stop(0.0, color!(20,21,25))
                        .add_stop(1.0, color!(20,21,25));
                    container::Style {
                        background: Some(Background::Gradient(iced::Gradient::Linear(gradient))),
                        ..Default::default()
                    }
                }),

            // WARSTWA 1 (ŚRODEK): Biały cień
            container(
                container("")
                    .width(Length::Fill)
                    .height(Length::Fill)
                    .style(|_| container::Style {
                        background: Some(Background::Color(color!(52,51,50))),
                        shadow: Shadow {
                            color: color!(82,81,80),
                            offset: Vector::new(0.0, 0.0),
                            blur_radius: 30.0,
                        },
                        ..Default::default()
                    })
            )
            .padding(20) // Margines cienia od krawędzi
            .width(Length::Fill)
            .height(Length::Fill),

            // WARSTWA 2 lista elementów
            scrollable(
                self.zapisane_rachunki.iter().enumerate()
                    .filter(|(_, r)| self.czy_pasuje(r))
                    .fold(
                        iced::widget::Column::<'_, Message, iced::Theme, iced::Renderer>::new().spacing(5),
                        |col, (i, rachunek)| {
                            let is_selected = self.wybrany_index == Some(i);
                            let pasek = button(
                                row![
                                    text(&rachunek.data).width(Length::FillPortion(2)),
                                    // text(if &rachunek.nazwa.len() > &12 {
                                    //     format!("{}...{}",&rachunek.nazwa.chars().take(12).collect::<String>(),&rachunek.nazwa[&rachunek.nazwa.len()-2..] )
                                    // }else{
                                    //     format!("{}",&rachunek.nazwa)
                                    // }).width(Length::FillPortion(2)),
                                    text(format!(
                                        "{:.2} {}",
                                        rachunek.cena.replace(',', ".").parse::<f32>().unwrap_or(0.0),
                                        rachunek.waluta
                                    )).width(Length::FillPortion(1)),
                                    text(format!("{} %", rachunek.podatek)).width(Length::FillPortion(1)),
                                ].padding(10)
                            )
                            .on_press(Message::WybierzRachunek(i))
                            .width(Length::Fill)
                            .style(if self.wybrany_index == Some(i) { button::primary } else { button::secondary })
                            .style(move |_theme, status| {
        let is_hovered = status == iced::widget::button::Status::Hovered;

        iced::widget::button::Style {
            background: Some(Background::Color(
                if is_selected { color!(60, 60, 60) }
                else if is_hovered { color!(50, 50, 50) }
                else { color!(40, 40, 40) }
            )),
            border: Border {
                color: Color::TRANSPARENT,
                width: 0.0,
                radius: 4.0.into(),
            },
            shadow: Shadow {
                color: Color::from_rgba(0.0, 0.05, 0.05, 1.),
                offset: Vector::new(0.0, 0.0),
                // wielkość cieni
                blur_radius: if is_hovered { 80.0 } else { 30.0 },
            },
            text_color: Color::WHITE,
        snap: false,}
    });




                    col.push(
                        ContextMenu::new(pasek, move || {
                            column![
                                button(self.jezyk.t("fnc_delete")).on_press(Message::CtxMenuUsun(i)).width(Length::Fill),
                                button(self.jezyk.t("fnc_edit")).on_press(Message::CtxMenuEdytuj(i)).width(Length::Fill),
                                button(self.jezyk.t("fnc_copy")).on_press(Message::CtxMenuKopiuj(i)).width(Length::Fill),
                            ].padding(5).spacing(5).width(Length::Fixed(100.0)).into()
                        })
                    )
                }
            )
        )

        .height(Length::Fill),

    ]
].spacing(10).width(Length::FillPortion(2));

/*
        ░▒▓███████▓▒░░▒▓███████▓▒░ ░▒▓██████▓▒░░▒▓█▓▒░░▒▓█▓▒░░▒▓█▓▒░░▒▓██████▓▒░
        ░▒▓█▓▒░░▒▓█▓▒░▒▓█▓▒░░▒▓█▓▒░▒▓█▓▒░░▒▓█▓▒░▒▓█▓▒░░▒▓█▓▒░░▒▓█▓▒░▒▓█▓▒░░▒▓█▓▒░
        ░▒▓█▓▒░░▒▓█▓▒░▒▓█▓▒░░▒▓█▓▒░▒▓█▓▒░░▒▓█▓▒░▒▓█▓▒░░▒▓█▓▒░░▒▓█▓▒░▒▓█▓▒░░▒▓█▓▒░
        ░▒▓███████▓▒░░▒▓███████▓▒░░▒▓████████▓▒░▒▓█▓▒░░▒▓█▓▒░░▒▓█▓▒░▒▓████████▓▒░
        ░▒▓█▓▒░      ░▒▓█▓▒░░▒▓█▓▒░▒▓█▓▒░░▒▓█▓▒░▒▓█▓▒░░▒▓█▓▒░░▒▓█▓▒░▒▓█▓▒░░▒▓█▓▒░
        ░▒▓█▓▒░      ░▒▓█▓▒░░▒▓█▓▒░▒▓█▓▒░░▒▓█▓▒░▒▓█▓▒░░▒▓█▓▒░░▒▓█▓▒░▒▓█▓▒░░▒▓█▓▒░
        ░▒▓█▓▒░      ░▒▓█▓▒░░▒▓█▓▒░▒▓█▓▒░░▒▓█▓▒░░▒▓█████████████▓▒░░▒▓█▓▒░░▒▓█▓▒░
*/
        // let cena_bledna = self.temp_cena.replace(',', ".").parse::<f32>().is_err() && !self.temp_cena.is_empty();
        let cena_bledna = !self.temp_cena.is_empty() && self.temp_cena.replace(',', ".").parse::<f32>().is_err();
        let podatek_bledny = self.temp_podatek.replace(',', ".").parse::<f32>().is_err() && !self.temp_podatek.is_empty();
        // Zmieniamy warunek wyświetlania formularza
        let wyswietl_formularz = self.sciezka_obrazu.is_some() || self.edytowany_index.is_some();
        let strefa_foto: Element<'_, Message> = if self.czy_filtrowanie {
            // --- WIDOK FILTROWANIA ---
            container(
                column![
            text(self.jezyk.t("window_filter_base")).size(24),

            text("Nazwa sklepu / firmy:"),
            text_input(self.jezyk.t("window_filter_name"), &self.filter_nazwa)
                .on_input(Message::FilterNazwaChanged).padding(10),

            row![
                column![
                    text(self.jezyk.t("window_filter_price_from")),
                    text_input("0.00", &self.filter_cena_od).on_input(Message::FilterCenaOdChanged).padding(10),
                ].width(Length::Fill),
                column![
                    text(self.jezyk.t("window_filter_price_upto")),
                    text_input("9999", &self.filter_cena_do).on_input(Message::FilterCenaDoChanged).padding(10),
                ].width(Length::Fill),
            ].spacing(10),

            text(self.jezyk.t("window_filter_products")),
            text_input(self.jezyk.t("window_filter_products_hint"), &self.filter_elementy)
                .on_input(Message::FilterElementyChanged).padding(10),

            text(self.jezyk.t("window_filter_date")),
            text_input("np. 2024", &self.filter_data_od)
                .on_input(Message::FilterDataOdChanged).padding(10),

            button(self.jezyk.t("window_filter_cleanup")).on_press(Message::AnulujClicked) // Możesz użyć Anuluj do resetu
                .width(Length::Fill).padding(10).style(button::danger)
        ]
                    .spacing(15)
                    .padding(20)
                    .max_width(400)
            ).into()
        } else if wyswietl_formularz {
            // --- PARAMETRY ROZMIARU (ZOOM) ---
            let (szerokosc_foto, wysokosc_foto) = if self.czy_powiekszony {
                (Length::Fixed(self.szerokosc_powiekszonego_foto), Length::Fixed(self.szerokosc_powiekszonego_foto))
            } else {
                (Length::Shrink, Length::Fixed(400.0))
            };

            // 1. Przygotowanie Handle zdjęcia (wyłącznie Twoje ścieżki)
            let kadr_handle = if let Some(path) = &self.sciezka_obrazu {
                // Nowy skan: Handle z Path
                image::Handle::from_path(path.clone())
            } else if let Some(idx) = self.edytowany_index {
                // Edycja: Handle z historii
                self.zapisane_rachunki[idx].foto_handle.clone()
            } else {
                // --- WYGENEROWANIE SZAREGO OBRAZKA ---
                // taki placeholder żeby else się zgadzało ;)
                image::Handle::from_rgba(1, 1, vec![150, 150, 150])
            };

            // FORMULARZ EDYCJI/DODAWANIA
            scrollable(
                column![
            // Sekcja zdjęcia z Zoomem
            container(
                scrollable(
                    button(
                        // Wyświetlamy JEDEN widget image z poprawnym handle
                        image(kadr_handle)
                            .width(szerokosc_foto)
                            .height(wysokosc_foto)
                    )
                    .on_press(Message::ZmienPowiekszenie)
                    .padding(0)
                    .style(button::secondary)
                )
                .id(self.scroll_id.clone())
                .direction(scrollable::Direction::Both {
                    vertical: scrollable::Scrollbar::default(),
                    horizontal: scrollable::Scrollbar::default(),
                })
            )
            .width(Length::Fill)
            .height(Length::Fixed(400.0)),

            text(self.jezyk.t("window_create_name")).size(14),
            text_input(self.jezyk.t("window_create_name_hint"), &self.temp_nazwa)
                .on_input(Message::NazwaChanged)
                .padding(10),

            text(self.jezyk.t("window_create_date")).size(14),
            text_input(self.jezyk.t("window_create_date_hint"), &self.temp_data)
                .on_input(Message::DataChanged)
                .padding(10),

            text(self.jezyk.t("window_create_price")).size(14),
            text_input(self.jezyk.t("window_create_price_hint"), &self.temp_cena)
                .on_input(Message::CenaChanged)
                .padding(10),

            text(if cena_bledna {
                self.jezyk.t("err_wrong_digit_format").to_string()
            } else {
                format!("{} {:.2}",self.jezyk.t("digit_value"), self.temp_cena_f32)
            }).size(12),

            text(self.jezyk.t("window_create_tax")).size(14),
            text_input(self.jezyk.t("window_create_tax_hint"), &self.temp_podatek)
                .on_input(Message::PodatekChanged)
                .padding(10),

            text(if podatek_bledny {
                self.jezyk.t("err_wrong_digit_format").to_string()
            } else {
                format!("{} {:.2} %",self.jezyk.t("digit_value"), self.temp_podatek_f32)
            }).size(12),

            text(self.jezyk.t("window_create_products")).size(14),
            text_input(self.jezyk.t("window_create_products_hint"), &self.temp_elementy)
                .on_input(Message::ElementyChanged)
                .padding(10),

            button(if self.edytowany_index.is_some() { self.jezyk.t("window_save_changes") } else { self.jezyk.t("window_add_new") })
                .on_press(if self.edytowany_index.is_some() { Message::ZatwierdzEdycje } else { Message::DodajClicked })
                .width(Length::Fill)
                .padding(10)
        ]
                    .spacing(10)
                    .padding(10)
            ).into()
        } else if let Some(idx) = self.wybrany_index {
            // WIDOK PODGLĄDU ZAPISANEGO RACHUNKU
            if let Some(r) = self.zapisane_rachunki.get(idx) {
                let produkty: Vec<Element<'_, Message>> = r.elementy
                    .split(',')
                    .filter(|item| !item.trim().is_empty())
                    .map(|item| text(format!("• {}", item.trim())).into())
                    .collect();

                // Kolumna gotowego vec
                let produkty_lista = column(produkty).spacing(5);

                // --- LOGIKA ZOOMU ---
                // --- PARAMETRY POWIĘKSZENIA ---
                let (szerokosc_foto, wysokosc_foto) = if self.czy_powiekszony {
                    // "ZooM"
                    (Length::Fixed(self.szerokosc_powiekszonego_foto), Length::Fixed(self.szerokosc_powiekszonego_foto))
                } else {
                    // Widok (prawie) dopasowany
                    (Length::Shrink, Length::Fixed(400.))
                };

                let foto_widget = button(
                    image(r.foto_handle.clone())
                        .width(szerokosc_foto)
                        .height(wysokosc_foto)
                )
                    .on_press(Message::ZmienPowiekszenie)
                    .padding(0)
                    .style(button::secondary);

                // --- KONTENER ZDJĘCIA O STAŁYCH PROPORCJACH ---
                let kontener_na_foto = container(
                    scrollable(foto_widget)
                        .id(self.scroll_id.clone())
                        .direction(scrollable::Direction::Both {
                            vertical: scrollable::Scrollbar::default(),
                            horizontal: scrollable::Scrollbar::default(),
                        })
                )
                    .width(Length::Fill)
                    .height(Length::Fixed(400.0));
                    // .center_x(Length::Fill)
                    // .center_y(Length::Fill);

                // Główny scrollable całego panelu (dla tekstu i reszty)
                scrollable(
                    column![
                kontener_na_foto,

                text(format!("{} {}",self.jezyk.t("window_create_date"), r.data)).size(22),

                row![
                    text(format!("{} {} {}",self.jezyk.t("window_sum"), r.cena, r.waluta)).size(18),//suma
                    text(format!("{} {}",self.jezyk.t("window_tax"), r.podatek)).size(18),//podatek
                ].spacing(20),

                column![
                    text(self.jezyk.t("window_products")).size(18),
                    produkty_lista,
                ].spacing(10),
            ]
                        .spacing(15)
                        .padding(10)
                ).into()
            } else {
                container(text(self.jezyk.t("window_choose_bill"))).center_x(Length::Fill).into()
            }
        } else {
            // Gałąź bez zdjęcia - zwraca Column zamieniony na Element
            container(
                column![
            text(self.jezyk.t("window_drop_image")).size(20),
            text(self.jezyk.t("window_drop_image_formats")).size(14)
        ]
                    .spacing(10)
                    .align_x(Alignment::Center)
            )
                .width(Length::Fill)
                .height(Length::Fill)
                .center_x(Length::Fill)
                .center_y(Length::Fill)
                .into() // <--- KLUCZOWE: zamiana na Element
        };
            // .spacing(10)
            // .padding(10);

        let prawy_region = container(strefa_foto)
            .width(Length::FillPortion(1))
            .height(Length::Fill)
            .center_x(Length::Fill)
            .center_y(Length::Fill)
            .padding(20);
            // .style(container::is_dark);

        // --- FINALNY LAYOUT ---
        container(column![
            naglowek,
            row![lewy_region, prawy_region].spacing(20).height(Length::Fill)
        ].padding(10))
            .into()
    }
}