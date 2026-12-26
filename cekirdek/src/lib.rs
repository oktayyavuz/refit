//! Refit çekirdeği: güncellemeleri toplar, anlaşılır gruplara ayırır, güncelleme çıktısından ilerlemeyi çıkarır.
use serde_json::{Value, json};
use std::{collections::{HashMap, HashSet}, env, fs, path::{Path, PathBuf}, process::{Command, Stdio}, thread, time::{SystemTime, UNIX_EPOCH}};

pub fn cikti(k: &str, a: &[&str]) -> Option<String> {
    let o = Command::new(k).args(a).env("LC_ALL", "C").env("CHECKUPDATES_DB", vt()).stdin(Stdio::null()).stderr(Stdio::null()).output().ok()?;
    // checkupdates güncelleme yoksa 2 döndürür; bu bir hata değildir.
    (o.status.success() || o.status.code() == Some(2) || !o.stdout.is_empty()).then(|| String::from_utf8_lossy(&o.stdout).into_owned())
}
pub fn var(k: &str) -> bool { env::var_os("PATH").is_some_and(|p| env::split_paths(&p).any(|d| d.join(k).is_file())) }
fn klasor(d: &str, y: &str) -> PathBuf { env::var_os(d).map(PathBuf::from).unwrap_or_else(|| PathBuf::from(env::var_os("HOME").unwrap_or_default()).join(y)).join("refit") }
fn vt() -> PathBuf { klasor("XDG_CACHE_HOME", ".cache").join("db") }
pub fn durum_dosyasi() -> PathBuf { klasor("XDG_STATE_HOME", ".local/state").join("durum.json") }
pub fn simdi() -> i64 { SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |d| d.as_secs() as i64) }
/// Takvim gününün 1970'ten beri kaçıncı gün olduğu
fn gun(y: i64, a: i64, g: i64) -> i64 { let y = if a <= 2 { y - 1 } else { y }; let e = y.div_euclid(400); let o = y - e * 400; let d = (153 * (if a > 2 { a - 3 } else { a + 9 }) + 2) / 5 + g - 1; e * 146097 + o * 365 + o / 4 - o / 100 + d - 719468 }

pub fn boyut(s: &str) -> f64 {
    let mut p = s.replace('\u{a0}', " ").replace(',', "."); p = p.trim().into(); let i = p.find(|c: char| !(c.is_ascii_digit() || c == '.')).unwrap_or(p.len());
    let n: f64 = p[..i].parse().unwrap_or(0.0); let u = p[i..].trim().to_uppercase();
    n * match u.chars().next() { Some('K') => 1024.0, Some('M') => 1048576.0, Some('G') => 1073741824.0, _ => 1.0 }
}
/// Yeniden başlatmadan etkisi görülmeyen paketler
fn yeniden(ad: &str) -> bool {
    (ad.starts_with("linux") && !ad.ends_with("-headers") && !ad.starts_with("linux-api") && !ad.starts_with("linux-firmware-w")) || ad.starts_with("nvidia") || ad.contains("-ucode")
        || ["systemd", "glibc", "mesa", "dbus", "dbus-broker", "kwin", "plasma-workspace", "limine", "mkinitcpio", "cryptsetup", "wayland", "qt6-base", "qt6-wayland", "pipewire", "wireplumber"].contains(&ad)
}
/// `checkupdates` satırları: ad eski -> yeni
pub fn depo_oku(m: &str) -> Vec<(String, String, String)> {
    m.lines().filter_map(|s| { let k: Vec<&str> = s.split_whitespace().collect(); (k.len() >= 4 && k[2] == "->").then(|| (k[0].into(), k[1].into(), k[3].into())) }).collect()
}
/// `pacman -Si` çıktısından ad → (açıklama, indirme boyutu)
pub fn si_oku(m: &str) -> HashMap<String, (String, f64)> {
    let mut o = HashMap::new(); let (mut ad, mut ac) = (String::new(), String::new());
    for s in m.lines() { let Some((k, v)) = s.split_once(" : ") else { continue }; match k.trim() { "Name" => ad = v.trim().into(), "Description" => ac = v.trim().into(), "Download Size" => { o.insert(ad.clone(), (ac.clone(), boyut(v))); } _ => {} } }
    o
}
fn depo() -> Result<Vec<Value>, String> {
    fs::create_dir_all(vt()).ok();
    let l = depo_oku(&cikti("checkupdates", &["--nocolor"]).ok_or("Paket listesi alınamadı. İnternet bağlantısını kontrol et.")?);
    if l.is_empty() { return Ok(vec![]); }
    let y = vt(); let mut a = vec!["--dbpath", y.to_str().unwrap_or(""), "-Si"]; a.extend(l.iter().map(|x| x.0.as_str()));
    let b = si_oku(&cikti("pacman", &a).unwrap_or_default());
    let secilen: HashSet<String> = cikti("pacman", &["-Qqe"]).unwrap_or_default().lines().map(str::to_string).collect();
    Ok(l.into_iter().map(|(ad, e, n)| {
        let (ac, bo) = b.get(&ad).cloned().unwrap_or_default(); let y = yeniden(&ad);
        json!({ "tur": if y { "sistem" } else if secilen.contains(&ad) { "program" } else { "parca" }, "ad": ad, "eski": e, "yeni": n, "aciklama": ac, "boyut": bo, "yeniden": y })
    }).collect())
}
pub fn flatpak_oku(m: &str) -> Vec<Value> {
    m.lines().filter_map(|s| { let k: Vec<&str> = s.split('\t').collect(); (k.len() >= 4 && !k[1].is_empty()).then(|| json!({ "tur": "flatpak", "ad": if k[0].is_empty() { k[1] } else { k[0] }, "kimlik": k[1], "eski": "", "yeni": k[2], "aciklama": "", "boyut": boyut(k[3]), "yeniden": false })) }).collect()
}
pub fn yardimci() -> Option<&'static str> { ["paru", "yay"].into_iter().find(|k| var(k)) }

/// RSS tarihini saniyeye çevirir: "Thu, 24 Dec 2026 19:10:55 +0000"
fn rss_tarih(s: &str) -> Option<i64> {
    let k: Vec<&str> = s.split_whitespace().collect(); let a = ["Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec"].iter().position(|x| k.get(2) == Some(x))? as i64 + 1;
    let h: Vec<i64> = k.get(4)?.split(':').filter_map(|x| x.parse().ok()).collect();
    Some(gun(k.get(3)?.parse().ok()?, a, k.get(1)?.parse().ok()?) * 86400 + h.first()? * 3600 + h.get(1)? * 60)
}
fn kacis(s: &str) -> String { s.replace("&lt;", "<").replace("&gt;", ">").replace("&quot;", "\"").replace("&#39;", "'").replace("&#x27;", "'").replace("&amp;", "&") }
/// Son güncellemeden sonra çıkan ve elle iş gerektirebilecek Arch duyuruları
pub fn haber_oku(m: &str, son: i64) -> Vec<Value> {
    m.split("<item>").skip(1).filter_map(|i| {
        let al = |e: &str| { let a = i.find(&format!("<{e}>"))? + e.len() + 2; Some(kacis(i[a..].split(&format!("</{e}>")).next()?)) };
        let (b, t, l) = (al("title")?, rss_tarih(&al("pubDate")?)?, al("link")?); let k = b.to_lowercase();
        (t > son && l.starts_with("https://") && ["update", "upgrade", "intervention", "replace", "require", "migrat", "remov", "drop", "manual"].iter().any(|x| k.contains(x))).then(|| json!({ "baslik": b, "tarih": t, "adres": l }))
    }).take(3).collect()
}
/// Son tam güncellemenin zamanı (pacman.log)
pub fn son_guncelleme(m: &str) -> i64 {
    m.lines().rev().find(|s| s.contains("starting full system upgrade")).and_then(|s| {
        let t = s.strip_prefix('[')?.split(']').next()?; let (g, sa) = t.split_once(['T', ' '])?; let g: Vec<i64> = g.split('-').filter_map(|x| x.parse().ok()).collect();
        let dk = |x: &str| Some(x.get(..2)?.parse::<i64>().ok()? * 60 + x.get(x.len() - 2..)?.parse::<i64>().ok()?);
        let fark = sa.rfind(['+', '-']).map(|i| (if sa.as_bytes()[i] == b'-' { -1 } else { 1 }) * dk(&sa[i + 1..]).unwrap_or(0)).unwrap_or(0);
        Some(gun(*g.first()?, *g.get(1)?, *g.get(2)?) * 86400 + dk(sa.get(..5)?)? * 60 - fark * 60)
    }).unwrap_or(0)
}
/// `paccache -d` özeti: silinebilecek dosya sayısı ve boyutu
pub fn onbellek_oku(m: &str) -> (i64, f64) {
    let Some(s) = m.lines().find(|s| s.contains("disk space saved")) else { return (0, 0.0) };
    (s.split_whitespace().find_map(|k| k.parse().ok()).unwrap_or(0), s.split("saved: ").nth(1).map(|x| boyut(x.trim_end_matches(')'))).unwrap_or(0.0))
}
/// Çalışan çekirdeğin modülleri güncellemede silindiyse USB, Wi-Fi gibi şeyler takılınca çalışmaz.
fn cekirdek_eski() -> bool { let s = fs::read_to_string("/proc/sys/kernel/osrelease").unwrap_or_default(); let k = env::var("REFIT_MODUL").unwrap_or("/usr/lib/modules".into()); !s.trim().is_empty() && Path::new(&k).is_dir() && !Path::new(&k).join(s.trim()).is_dir() }

pub fn topla() -> Value {
    let gunluk = fs::read(env::var("REFIT_GUNLUK").unwrap_or("/var/log/pacman.log".into())).map(|b| String::from_utf8_lossy(&b).into_owned()).unwrap_or_default(); let son = son_guncelleme(&gunluk); drop(gunluk);
    let (d, a, f, h, o, p) = thread::scope(|s| {
        let d = s.spawn(depo);
        let a = s.spawn(|| yardimci().and_then(|y| cikti(y, &["-Qua", "--color", "never"])).map(|m| depo_oku(&m)).unwrap_or_default());
        let f = s.spawn(|| if var("flatpak") { flatpak_oku(&cikti("flatpak", &["remote-ls", "--updates", "--columns=name,application,version,download-size"]).unwrap_or_default()) } else { vec![] });
        let h = s.spawn(move || haber_oku(&cikti("curl", &["-fsS", "-m", "10", "https://archlinux.org/feeds/news/"]).unwrap_or_default(), son.max(simdi() - 45 * 86400)));
        let o = s.spawn(|| onbellek_oku(&cikti("paccache", &["-dk2", "--nocolor"]).unwrap_or_default()));
        let p = s.spawn(|| cikti("pacdiff", &["-o"]).unwrap_or_default().lines().filter(|x| x.starts_with('/')).count());
        (d.join().unwrap(), a.join().unwrap(), f.join().unwrap(), h.join().unwrap(), o.join().unwrap(), p.join().unwrap())
    });
    let hata = d.as_ref().err().cloned(); let mut l = d.unwrap_or_default();
    l.extend(a.into_iter().map(|(ad, e, n)| json!({ "tur": "aur", "ad": ad, "eski": e, "yeni": n, "aciklama": "", "boyut": 0, "yeniden": false }))); l.extend(f);
    json!({ "liste": l, "hata": hata, "haber": h, "eskiPaket": o.0, "eskiBoyut": o.1, "ayarDosyasi": p, "son": son, "zaman": simdi(), "yenidenBaslat": cekirdek_eski(), "goruntu": Path::new("/usr/share/libalpm/hooks/05-snap-pac-pre.hook").exists() })
}
pub fn sakla(v: &Value) { let y = durum_dosyasi(); let _ = fs::create_dir_all(y.parent().unwrap()).and_then(|_| fs::write(y, v.to_string())); }
pub fn saklanan() -> Value { fs::read_to_string(durum_dosyasi()).ok().and_then(|s| serde_json::from_str(&s).ok()).unwrap_or(Value::Null) }

/// Güncelleme çıktısını okuyup ilerlemeyi hesaplar. İndirme ilk yarı, kurulum ikinci yarıdır.
#[derive(Default)]
pub struct Ilerleme { pub toplam: usize, indi: usize, kuruldu: usize, pub is: String }
impl Ilerleme {
    pub fn yeni(toplam: usize) -> Self { Ilerleme { toplam: toplam.max(1), is: "Hazırlanıyor".into(), ..Default::default() } }
    pub fn satir(&mut self, s: &str) -> bool {
        let s = s.trim(); let k: Vec<&str> = s.split_whitespace().collect();
        if let Some(a) = k.first().filter(|_| s.ends_with("downloading...") && k.len() == 2) { self.indi += 1; self.is = format!("İniyor: {}", paket_adi(a)); }
        else if let (Some(f), Some(a)) = (k.first(), k.get(1)) && ["upgrading", "installing", "reinstalling", "downgrading"].contains(f) && s.ends_with("...") { self.indi = self.toplam; self.kuruldu += 1; self.is = format!("Kuruluyor: {}", a.trim_end_matches("...")); }
        else if s.starts_with(":: Running post-transaction hooks") { self.indi = self.toplam; self.kuruldu = self.toplam; self.is = "Son işler yapılıyor".into(); }
        else if s.starts_with(":: Running pre-transaction hooks") { self.indi = self.toplam; self.is = "Sistem görüntüsü alınıyor".into(); }
        else if s.starts_with("checking ") || s.starts_with("loading package files") { self.indi = self.toplam; self.is = "Paketler denetleniyor".into(); }
        else { return false; }
        true
    }
    pub fn oran(&self) -> f64 { let t = self.toplam as f64; ((self.indi as f64 / t).min(1.0) * 0.48 + (self.kuruldu as f64 / t).min(1.0) * 0.5 + 0.01).min(0.99) }
}
/// "qt6-base-6.12.1-2-x86_64" → "qt6-base"
fn paket_adi(s: &str) -> String { let p: Vec<&str> = s.split('-').collect(); if p.len() > 3 { p[..p.len() - 3].join("-") } else { s.into() } }
/// Güncelleme durduysa çıktının sonundan anlaşılır bir neden
pub fn neden(m: &str) -> &'static str {
    let k = m.to_lowercase();
    if k.contains("not authorized") || k.contains("request dismissed") || k.contains("authentication failed") { "Parola girilmedi. Hiçbir şey değişmedi." }
    else if k.contains("unable to lock database") { "Başka bir güncelleme sürüyor. Bitince yeniden dene." }
    else if k.contains("are in conflict") || k.contains("unresolvable package conflicts") || k.contains("could not satisfy dependencies") { "Bir paket senin kararını istiyor. Terminalde devam edersen soruyu orada görürsün." }
    else if k.contains("exists in filesystem") { "Bir dosya başka bir programdan kalmış. Terminalde ayrıntısına bak." }
    else if k.contains("not enough free disk space") { "Diskte yer kalmadı. Önce eski paketleri temizle." }
    else if k.contains("failed retrieving file") || k.contains("could not resolve host") || k.contains("failed to synchronize") { "Paketler indirilemedi. İnternet bağlantısını kontrol et." }
    else if k.contains("invalid or corrupted package") || k.contains("signature") { "İmzası tutmayan bir paket var, kurulmadı. Terminalde ayrıntısına bak." }
    else { "Güncelleme tamamlanmadı. Ayrıntıya bak ya da terminalde dene." }
}

#[cfg(test)]
mod testler {
    use super::*;
    #[test]
    fn listeler() {
        assert_eq!(depo_oku("a 1-1 -> 2-1\nbozuk\nb 1:3 -> 1:4 [ignored]").len(), 2);
        let s = si_oku("Repository      : extra\nName            : mesa\nDescription     : Grafik\nDownload Size   : 12.50 MiB\n\nName : x\nDescription : y\nDownload Size : 900.00 B");
        assert_eq!((s["mesa"].0.as_str(), s["mesa"].1, s["x"].1), ("Grafik", 13107200.0, 900.0));
        let f = flatpak_oku("Spotify\tcom.spotify.Client\t1.2\t180,5 MB\n\torg.gl\t\t1.0 kB"); assert_eq!((f[0]["ad"].as_str(), f[1]["ad"].as_str()), (Some("Spotify"), Some("org.gl")));
        assert!(yeniden("linux-cachyos") && yeniden("intel-ucode") && !yeniden("linux-cachyos-headers") && !yeniden("firefox"));
        assert_eq!(onbellek_oku("==> finished dry run: 512 candidates (disk space saved: 9.41 GiB)"), (512, boyut("9.41 GiB"))); assert_eq!(onbellek_oku("==> no candidate packages found for pruning"), (0, 0.0));
    }
    #[test]
    fn tarihler() {
        assert_eq!(rss_tarih("Thu, 24 Dec 2026 19:10:55 +0000"), Some(1798139400)); assert_eq!(son_guncelleme("[2026-12-24T22:10:01+0300] [PACMAN] starting full system upgrade\n[x] y"), 1798139400);
        let r = "<item><title>gcc-libs to be replaced &amp; more</title><link>https://archlinux.org/a</link><pubDate>Thu, 24 Dec 2026 19:10:55 +0000</pubDate></item><item><title>Delays in onboarding</title><link>https://archlinux.org/b</link><pubDate>Thu, 24 Dec 2026 19:10:55 +0000</pubDate></item>";
        assert_eq!(haber_oku(r, 0).len(), 1); assert_eq!(haber_oku(r, 0)[0]["baslik"], "gcc-libs to be replaced & more"); assert!(haber_oku(r, 1798139400).is_empty());
    }
    #[test]
    fn ilerleme() {
        let mut i = Ilerleme::yeni(2); assert!(i.satir(" qt6-base-6.12.1-2-x86_64 downloading...") && i.is == "İniyor: qt6-base"); let a = i.oran(); i.satir("(1/2) checking keys"); i.satir("checking keyring..."); i.satir("upgrading qt6-base..."); let b = i.oran();
        assert!(a < b && i.is == "Kuruluyor: qt6-base"); i.satir("installing x..."); i.satir(":: Running post-transaction hooks..."); assert!(i.oran() > b && i.oran() < 1.0); assert!(!i.satir("Total Download Size: 3 MiB"));
        assert!(neden("Error executing command as another user: Request dismissed").starts_with("Parola") && neden(":: a and b are in conflict").contains("karar"));
    }
}
