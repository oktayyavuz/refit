//! Rust ile QML arasındaki tek nesne. Mantık `refit-cekirdek` içinde.
use core::pin::Pin;
use cxx_qt::Threading;
use cxx_qt_lib::QString;
use serde_json::{Value, json};
use crate::is;
use std::{process::{Command, Stdio}, sync::Mutex};

#[cxx_qt::bridge]
pub mod ffi {
    unsafe extern "C++" {
        include!("cxx-qt-lib/qstring.h");
        type QString = cxx_qt_lib::QString;
    }
    unsafe extern "RustQt" {
        #[qobject]
        #[qml_element]
        #[qml_singleton]
        type Arka = super::ArkaRust;
        #[qsignal]
        fn olay(self: Pin<&mut Arka>, veri: QString);
        #[qinvokable]
        fn cagir(self: Pin<&mut Arka>, istek: &QString) -> QString;
        /// Haberleri almaya başlar.
        #[qinvokable]
        fn hazir(self: Pin<&mut Arka>);
    }
    impl cxx_qt::Threading for Arka {}
}
#[derive(Default)]
pub struct ArkaRust;

type Yayici = Box<dyn Fn(String) + Send>;
static YAYICI: Mutex<Option<Yayici>> = Mutex::new(None);
/// Arayüz hazır olmadan istendiyse
static BEKLEYEN: Mutex<bool> = Mutex::new(false);

pub fn yay(v: Value) { if let Ok(y) = YAYICI.lock() { if let Some(f) = y.as_ref() { f(v.to_string()); } } }
/// Pencereyi öne getirir.
pub fn ac() { if YAYICI.lock().is_ok_and(|y| y.is_some()) { yay(json!({ "o": "ac" })) } else { *BEKLEYEN.lock().unwrap() = true } }

impl ffi::Arka {
    fn cagir(self: Pin<&mut Self>, istek: &QString) -> QString {
        let i: Value = serde_json::from_str(&istek.to_string()).unwrap_or_default();
        match i["k"].as_str().unwrap_or("") {
            "saklanan" => return QString::from(&refit_cekirdek::saklanan().to_string()),
            "denetle" => is::denetle(),
            "guncelle" => is::guncelle(i["v"].clone()),
            "temizle" => is::temizle(),
            "terminal" => is::terminal(i["ne"].as_str().unwrap_or("")),
            "mesgul" => return QString::from(if is::mesgul() { "true" } else { "false" }),
            "yardimci" => return QString::from(&json!(refit_cekirdek::yardimci()).to_string()),
            // Epilogue kuruluysa onun ekranı, değilse Plasma'nınki açılır.
            "yenidenBaslat" => { let e = std::path::PathBuf::from(std::env::var_os("HOME").unwrap_or_default()).join(".local/bin/epilogue"); let mut k = if e.is_file() { let mut k = Command::new(e); k.arg("ac"); k } else { let mut k = Command::new("qdbus6"); k.args(["org.kde.LogoutPrompt", "/LogoutPrompt", "promptReboot"]); k }; let _ = k.stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::null()).spawn(); }
            _ => {}
        }
        QString::from("null")
    }
    fn hazir(self: Pin<&mut Self>) {
        let t = self.qt_thread();
        *YAYICI.lock().unwrap() = Some(Box::new(move |s| { let _ = t.queue(move |a| a.olay(QString::from(&s))); }));
        if std::mem::take(&mut *BEKLEYEN.lock().unwrap()) { yay(json!({ "o": "ac" })); }
    }
}

