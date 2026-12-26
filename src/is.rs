//! Uzun süren işler: denetleme, güncelleme, temizlik. Aynı anda yalnız biri çalışır.
use crate::kopru::yay;
use refit_cekirdek::{self as c, Ilerleme};
use serde_json::{Value, json};
use std::{io::{BufRead, BufReader}, process::{Command, Stdio}, sync::{Mutex, atomic::{AtomicBool, Ordering}}, thread};

static MESGUL: AtomicBool = AtomicBool::new(false);
static KAYIT: Mutex<String> = Mutex::new(String::new());
pub fn mesgul() -> bool { MESGUL.load(Ordering::SeqCst) }
fn yap(f: impl FnOnce() + Send + 'static) { if !MESGUL.swap(true, Ordering::SeqCst) { thread::spawn(move || { f(); MESGUL.store(false, Ordering::SeqCst); yay(json!({ "o": "bosta" })); }); } }

fn topla() -> Value { let v = c::topla(); if v["hata"].is_null() { c::sakla(&v); } v }
pub fn denetle() { yap(|| { yay(json!({ "o": "denetliyor" })); yay(json!({ "o": "durum", "v": topla() })); }) }

/// Komutu çalıştırır, her satırı arayüze yollar. Çıktının tamamı KAYIT'ta birikir.
fn calistir(k: &str, a: &[&str], mut satir: impl FnMut(&str)) -> bool {
    let Ok((oku, yaz)) = std::io::pipe() else { return false }; let Ok(yaz2) = yaz.try_clone() else { return false };
    let mut p = Command::new(k); p.args(a).env("LC_ALL", "C").stdin(Stdio::null()).stdout(yaz).stderr(yaz2);
    let Ok(mut s) = p.spawn() else { let m = format!("{k} başlatılamadı."); KAYIT.lock().unwrap().push_str(&m); satir(&m); return false };
    // Yazma uçları burada da açık kalırsa okuma hiç bitmez.
    drop(p);
    for b in BufReader::new(oku).split(b'\n').map_while(Result::ok) { let l = String::from_utf8_lossy(&b); let l = l.trim_end(); if l.is_empty() { continue; } let mut k = KAYIT.lock().unwrap(); k.push_str(l); k.push('\n'); drop(k); satir(l); }
    s.wait().is_ok_and(|x| x.success())
}
pub fn guncelle(v: Value) {
    yap(move || {
        KAYIT.lock().unwrap().clear();
        let say = |t: &[&str]| v["liste"].as_array().into_iter().flatten().filter(|x| t.contains(&x["tur"].as_str().unwrap_or(""))).count();
        let (d, f) = (say(&["sistem", "program", "parca"]), say(&["flatpak"])); let pay = d as f64 / (d + f).max(1) as f64;
        let mut hata = None;
        if d > 0 {
            let mut i = Ilerleme::yeni(d); yay(json!({ "o": "ilerleme", "is": "Parolanı bekliyor", "p": 0.0 }));
            if !calistir("pkexec", &["pacman", "-Syu", "--noconfirm", "--color", "never"], |l| { let y = i.satir(l); yay(json!({ "o": "satir", "m": l })); if y { yay(json!({ "o": "ilerleme", "is": i.is, "p": i.oran() * pay })); } }) { hata = Some(c::neden(&KAYIT.lock().unwrap())); }
        }
        if f > 0 && hata.is_none() {
            yay(json!({ "o": "ilerleme", "is": "Flatpak programları güncelleniyor", "p": pay.min(0.97) }));
            if !calistir("flatpak", &["update", "-y", "--noninteractive"], |l| yay(json!({ "o": "satir", "m": l }))) { hata = Some("Flatpak programları güncellenemedi. Sistem paketleri tamam."); }
        }
        let yeniden = hata.is_none() && v["liste"].as_array().into_iter().flatten().any(|x| x["yeniden"] == true);
        let mut n = topla(); if yeniden { n["yenidenBaslat"] = json!(true); }
        yay(json!({ "o": "durum", "v": n })); yay(json!({ "o": "bitti", "hata": hata, "sayi": d + f }));
    })
}
/// Her paketin son iki sürümü kalır; eskiler silinir.
pub fn temizle() { yap(|| { let o = calistir("pkexec", &["paccache", "-rk2", "--nocolor"], |_| {}); yay(json!({ "o": "durum", "v": topla() })); yay(json!({ "o": "temizlendi", "tamam": o })); }) }

/// Kullanıcının kararını isteyen işler terminalde yapılır.
pub fn terminal(k: &str) {
    let y = c::yardimci().unwrap_or("");
    let ic = match k { "guncelle" => "sudo pacman -Syu".to_string(), "aur" if !y.is_empty() => format!("{y} -Sua"), "ayar" => "DIFFPROG='diff --color=auto' pacdiff -o; echo; echo 'Birleştirmek için: sudo DIFFPROG=nano\\ -m pacdiff'".into(), _ => return };
    let b = format!("{ic}; echo; printf 'Bitti. Kapatmak için Enter. '; read -r _");
    for (t, a) in [("konsole", "-e"), ("kitty", ""), ("ghostty", "-e"), ("alacritty", "-e"), ("foot", "")] {
        if c::var(t) { let mut p = Command::new("systemd-run"); p.args(["--user", "--scope", "--slice=app.slice", "-q", t]); if !a.is_empty() { p.arg(a); } let _ = p.args(["sh", "-c", &b]).stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::null()).spawn(); return; }
    }
}
/// Zamanlayıcı bununla çalışır: penceresiz denetler, gerekirse günde bir kez haber verir.
pub fn yokla() {
    let eski = c::saklanan(); let mut v = c::topla(); if !v["hata"].is_null() { return; }
    let bugun = c::simdi() / 86400; let n = v["liste"].as_array().map_or(0, Vec::len);
    let haber = n > 0 && eski["bildirildi"] != bugun; v["bildirildi"] = if haber { json!(bugun) } else { eski["bildirildi"].clone() }; c::sakla(&v);
    if !haber { return; }
    let m = match v["haber"].as_array().map_or(0, Vec::len) { 0 => "Hazır olduğunda tek tuşla kurabilirsin.".to_string(), _ => format!("Önce şu duyuruya bak: {}", v["haber"][0]["baslik"].as_str().unwrap_or("")) };
    let o = Command::new("timeout").args(["600", "notify-send", "-a", "Refit", "-i", "refit", "-h", "string:desktop-entry:io.github.oktayyavuz.refit", "-A", "ac=Göster", &format!("{n} güncelleme var"), &m]).output();
    if o.is_ok_and(|o| String::from_utf8_lossy(&o.stdout).trim() == "ac") { let _ = Command::new("systemd-run").args(["--user", "--scope", "--slice=app.slice", "-q"]).arg(std::env::current_exe().unwrap_or("refit".into())).stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::null()).spawn(); }
}
