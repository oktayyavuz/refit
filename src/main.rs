//! Refit: güncelleme ekranı. `refit yokla` penceresiz denetler (zamanlayıcı bunu kullanır).
mod is;
mod kopru;

use cxx_qt_lib::{QGuiApplication, QQmlApplicationEngine, QString, QUrl};
use std::{env, fs, io::{BufRead, BufReader, Write}, os::unix::net::{UnixListener, UnixStream}, path::{Path, PathBuf}, process::ExitCode, thread, time::Duration};

pub const KIMLIK: &str = "io.github.oktayyavuz.refit";
const YARDIM: &str = "Refit: güncelleme ekranı

  refit               pencereyi aç
  refit yokla         penceresiz denetle, güncelleme varsa haber ver
  refit durum         bulunanları JSON olarak yaz
  refit --surum";

fn soket() -> Option<PathBuf> { env::var_os("XDG_RUNTIME_DIR").map(|d| Path::new(&d).join("refit.sock")) }
fn gonder(m: &str) -> bool {
    let Some(mut s) = soket().and_then(|y| UnixStream::connect(y).ok()) else { return false };
    let _ = s.set_write_timeout(Some(Duration::from_secs(2)));
    writeln!(s, "{m}").is_ok()
}
/// Qt çizim yaparken güvenle çıkar: temizlik kancaları başka iş parçacığından çalıştırılmaz.
fn cik(k: i32) -> ! { unsafe extern "C" { fn _exit(k: i32) -> !; } unsafe { _exit(k) } }
fn dinle() {
    let Some(y) = soket() else { return };
    let _ = fs::remove_file(&y);
    let Ok(d) = UnixListener::bind(&y) else { return };
    thread::spawn(move || for s in d.incoming().flatten() {
        let _ = s.set_read_timeout(Some(Duration::from_secs(2)));
        let mut l = String::new();
        if BufReader::new(s).read_line(&mut l).is_err() { continue; }
        match l.trim() {
            "ac" => kopru::ac(),
            "kapat" => { let _ = fs::remove_file(&y); cik(0) }
            _ => {}
        }
    });
}

fn main() -> ExitCode {
    let a = env::args().nth(1).unwrap_or_default();
    match a.as_str() {
        "" => {}
        "yokla" => { is::yokla(); return ExitCode::SUCCESS }
        "durum" => { println!("{:#}", refit_cekirdek::topla()); return ExitCode::SUCCESS }
        "kapat" => { gonder("kapat"); return ExitCode::SUCCESS }
        "--surum" | "--version" => { println!("refit {}", env!("CARGO_PKG_VERSION")); return ExitCode::SUCCESS }
        "-h" | "--yardim" | "--help" => { println!("{YARDIM}"); return ExitCode::SUCCESS }
        x => { eprintln!("Bilinmeyen komut: {x}\n\n{YARDIM}"); return ExitCode::FAILURE }
    }
    if gonder("ac") { return ExitCode::SUCCESS; }
    dinle();
    let mut app = QGuiApplication::new();
    QGuiApplication::set_desktop_file_name(&QString::from(KIMLIK));
    if let Some(a) = app.as_mut() { a.set_application_name(&QString::from("refit")); }
    let mut m = QQmlApplicationEngine::new();
    if let Some(m) = m.as_mut() { m.load(&QUrl::from("qrc:/qt/qml/refit/arayuz/Ana.qml")); }
    let kod = app.as_mut().map_or(1, |a| a.exec());
    if let Some(y) = soket() { let _ = fs::remove_file(y); }
    std::process::exit(kod);
}
