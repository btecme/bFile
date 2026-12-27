// Integration tests use the shipping resolver, unlike the upstream translation unit tests.
use rf_i18n::{Lang, active, set, t, td, tx};

#[test]
fn bfile_english_only() {
    assert_eq!(active(), Lang::En);
    assert_eq!(Lang::default(), Lang::En);
    assert_eq!(Lang::all(), vec![Lang::En]);
    for code in ["system", "tr", "tr-TR", "ar", "de-DE", "en", "unknown"] {
        assert_eq!(Lang::from_code(code), Lang::En);
    }
    for pref in [Lang::System, Lang::Tr, Lang::Other(0), Lang::En] {
        set(pref);
        assert_eq!(active(), Lang::En);
        assert_eq!(pref.resolve(), Lang::En);
        assert_eq!(tx("Açık", "Light"), "Light");
        assert_eq!(t("Pil azaldı"), "Low battery");
        assert_eq!(t("Pilde"), "On battery");
        assert_eq!(t("Yeni klasör"), "New folder");
        assert_eq!(t("Dil ve bölge"), "Regional formats");
        assert_eq!(td("Listeleme hatası (kod 87)"), "Listing error (code 87)");
        assert_eq!(td("Klasör bulunamadı: İpek.txt"), "Folder not found: İpek.txt");
        assert_eq!(t("Eksik deneme anahtarı"), "English label unavailable");
    }
    for &(key, expected) in rf_i18n::i18n_en::EN {
        let translated = t(key);
        assert!(!translated.is_empty() && translated != "English label unavailable", "{key}");
        if !matches!(key, "Dil ve bölge" | "Arayüzün dili, tarih ve boyut biçimi") {
            assert_eq!(translated, expected, "{key}");
        }
    }
}
