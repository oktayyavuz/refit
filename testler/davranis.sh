"$REFIT" yokla; esit "zamanlayıcı haber verir" evet "$(grep -q '^notify-send.*8 güncelleme var.*gcc-libs' "$C/istekler.txt" && echo evet || cat "$C/istekler.txt")"
"$REFIT" yokla; esit "aynı gün ikinci kez haber vermez" 1 "$(grep -c ^notify-send "$C/istekler.txt")"
"$REFIT" >"$C/refit.log" 2>&1 & sleep 1.8; cek liste
: > "$G/catisma"; fare 1316 256 :80 sol; sleep 1.5; cek catisma; rm "$G/catisma"
esit "tam güncelleme çalışır" "pkexec pacman -Syu --noconfirm --color never" "$(istek)"
fare 1316 256 :80 sol; sleep 1.3; cek suruyor; tus esc; sleep 3.4; esit "pencere kapansa da güncelleme sürer, sonra çıkar" "flatpak update -y --noninteractive|kapandı" "$(istek)|$(pgrep -f "^$REFIT\$" >/dev/null && echo açık || echo kapandı)"
"$REFIT" >>"$C/refit.log" 2>&1 & sleep 1.6; cek guncel; fare 590 868 :80 sol; sleep .8; esit "temizlik son iki sürümü bırakır" "pkexec paccache -rk2 --nocolor" "$(istek)"
esit "arayüzde hata yok" "" "$(grep -E 'TypeError|ReferenceError|Error:|is not (defined|a function|a type)|loop' "$C/refit.log" | sort -u | head -5)"
