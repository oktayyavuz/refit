# Refit

Arch tabanlı sistemler için güncelleme ekranı. pacman, AUR ve Flatpak güncellemelerini tek pencerede gösterir.

[English](README.md)

- Güncellemeler anlaşılır gruplara ayrılır: programların, sistem, arka plandaki parçalar.
- **Hepsini güncelle** parolanı bir kez sorar, ilerlemeyi gösterir. Pencereyi kapatsan da sürer.
- Son güncellemeden sonra çıkan ve elle iş isteyebilecek Arch duyurularını önceden gösterir.
- Güncelleme bir karar istiyorsa durur, nedenini söyler ve terminalde devam etmeni önerir. Senin yerine tahmin yürütmez.
- AUR paketleri terminalde güncellenir; böylece kurmadan önce ne değiştiğini görürsün.
- Yeniden başlatmak gerekiyorsa söyler. Eski paketleri siler, her paketin son iki sürümünü bırakır.

Hep tam güncelleme yapar; Arch'ta tek tek paket güncellemek sistemi bozabildiği için paket seçme yoktur.

## Kurulum

```bash
sudo pacman -S pacman-contrib
```

```bash
./kur.sh --otomatik
```

`--otomatik`, altı saatte bir güncellemeye bakar ve günde en çok bir kez haber verir. Arka planda açık kalan bir program yoktur. Plasma 6 ve derlemek için Rust ister. `./kaldir.sh` kaldırır.

## Testler

`cargo test -p refit-cekirdek` çekirdeği dener. `testler/oturum.sh` pencereyi görünmez bir KWin oturumunda sahte bir paket yöneticisiyle kullanır; [Stash](https://github.com/oktayyavuz/stash)'teki `dene` yardımcısını ister.

## Lisans

[GPL-3.0](LICENSE)
