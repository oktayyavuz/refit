import QtQuick
import org.kde.kirigami as Kirigami
import refit

Window {
    id: kok
    width: 940; height: 720; minimumWidth: 720; minimumHeight: 520; visible: true; color: Tema.kutu; title: "Refit"
    property var v: null
    property string kip: "bos"      // bos, denetliyor, guncelliyor, temizliyor
    property string is
    property real oran: 0
    property string hata
    property string haberci
    property bool ayrinti: false
    readonly property var liste: v?.liste ?? []
    readonly property var kurulacak: liste.filter(x => x.tur !== "aur")
    readonly property var aur: liste.filter(x => x.tur === "aur")
    readonly property real boyut: liste.reduce((t, x) => t + x.boyut, 0)
    readonly property string yardimci: Depo.cagir({ k: "yardimci" }) ?? ""
    readonly property var turler: [
        { t: "program", ad: "Programların", not: "" },
        { t: "flatpak", ad: "Flatpak programları", not: "" },
        { t: "sistem", ad: "Sistem", not: "Bunların etkisi yeniden başlatınca görülür." },
        { t: "aur", ad: "Topluluk paketleri (AUR)", not: "Bunları herkes yükleyebilir. Kurmadan önce ne değiştiğine terminalde bakarsın." },
        { t: "parca", ad: "Arka plandaki parçalar", not: "" }]
    function mb(b) { const l = Qt.locale("tr_TR"); return b >= 1073741824 ? (b / 1073741824).toLocaleString(l, "f", 1) + " GB" : b >= 1048576 ? Math.round(b / 1048576).toLocaleString(l, "f", 0) + " MB" : Math.max(1, Math.round(b / 1024)) + " KB" }
    function once(z) { const g = Math.floor((Date.now() / 1000 - z) / 86400); return !z ? "" : g <= 0 ? "bugün" : g === 1 ? "dün" : g + " gün önce" }
    Component.onCompleted: { Arka.hazir(); v = Depo.cagir({ k: "saklanan" }); kip = "denetliyor"; Depo.cagir({ k: "denetle" }) }
    onClosing: e => { if (kip === "guncelliyor" || kip === "temizliyor") { e.accepted = false; hide() } else Qt.quit() }
    Connections {
        target: Arka
        function onOlay(m) {
            const o = JSON.parse(m)
            if (o.o === "ac") { kok.show(); kok.raise(); kok.requestActivate() }
            else if (o.o === "durum") { kok.v = o.v; if (kok.kip === "denetliyor") kok.kip = "bos" }
            else if (o.o === "ilerleme") { kok.is = o.is; kok.oran = o.p }
            else if (o.o === "satir") kayit.append(o.m)
            else if (o.o === "temizlendi") { kok.kip = "bos"; if (o.tamam) kok.haberci = "Eski paketler silindi." }
            else if (o.o === "bitti") { kok.kip = "bos"; kok.hata = o.hata ?? ""; kok.haberci = o.hata ? "" : o.sayi + " güncelleme kuruldu."; if (!o.hata) kok.ayrinti = false; if (!kok.visible) { if (o.hata) kok.show(); else Qt.quit() } }
        }
    }
    function guncelle() { hata = ""; haberci = ""; is = "Hazırlanıyor"; oran = 0; kayit.clear(); kip = "guncelliyor"; Depo.cagir({ k: "guncelle", v }) }
    Shortcut { sequence: "Esc"; onActivated: kok.close() }
    Shortcut { sequences: ["F5", "Ctrl+R"]; enabled: kok.kip === "bos"; onActivated: { kok.kip = "denetliyor"; Depo.cagir({ k: "denetle" }) } }

    Item {
        id: ust
        anchors { left: parent.left; right: parent.right; top: parent.top; margins: 28 } height: 76
        Column {
            anchors { left: parent.left; right: sag.left; rightMargin: 20; verticalCenter: parent.verticalCenter } spacing: 4
            Yazi { width: parent.width; elide: Text.ElideRight; font { pixelSize: 30; weight: Font.Bold }
                text: kok.kip === "guncelliyor" ? kok.is : kok.v === null ? "Bakılıyor" : kok.liste.length === 0 ? (kok.v.hata ? "Bakılamadı" : "Her şey güncel") : kok.liste.length + " güncelleme var" }
            Yazi { width: parent.width; elide: Text.ElideRight; font.pixelSize: 15; opacity: .75
                text: kok.kip === "guncelliyor" ? "Bu pencereyi kapatabilirsin, güncelleme sürer. Bilgisayarı kapatma." : kok.kip === "denetliyor" ? "Yeni sürümlere bakılıyor" : [kok.boyut > 0 ? kok.mb(kok.boyut) + " inecek" : "", kok.v?.son ? (kok.boyut > 0 ? "son" : "Son") + " güncelleme " + kok.once(kok.v.son) : ""].filter(x => x).join(", ") }
        }
        Row {
            id: sag
            anchors { right: parent.right; verticalCenter: parent.verticalCenter } spacing: 10; visible: kok.kip !== "guncelliyor"
            Dugme { height: 46; simge: "view-refresh"; ad: "Yeniden bak"; tus: "F5"; enabled: kok.kip === "bos"; onTiklandi: { kok.kip = "denetliyor"; Depo.cagir({ k: "denetle" }) } }
            Dugme { height: 46; asil: true; visible: kok.kurulacak.length > 0; enabled: kok.kip === "bos"; yazi: "Hepsini güncelle"; onTiklandi: kok.guncelle() }
        }
    }
    Rectangle {
        id: cubuk
        visible: kok.kip === "guncelliyor"; anchors { left: parent.left; right: parent.right; top: ust.bottom; leftMargin: 28; rightMargin: 28 } height: 8; radius: 4; color: "#26ffffff"
        Rectangle { height: 8; radius: 4; color: Tema.cizgi; width: parent.width * kok.oran; Behavior on width { enabled: !Tema.duragan; NumberAnimation { duration: 220; easing.type: Easing.OutCubic } } }
    }
    component Kutu: Rectangle {
        property alias yazi: ky.text
        property alias dugme: kd.yazi
        signal tiklandi
        width: ListView.view ? ListView.view.width : parent.width; height: Math.max(56, ky.implicitHeight + 28); radius: 12; color: "#1c2230"
        Yazi { id: ky; anchors { left: parent.left; leftMargin: 18; right: kd.visible ? kd.left : parent.right; rightMargin: 16; verticalCenter: parent.verticalCenter } wrapMode: Text.Wrap; font.pixelSize: 15 }
        Dugme { id: kd; visible: yazi !== ""; enabled: kok.kip === "bos"; anchors { right: parent.right; rightMargin: 12; verticalCenter: parent.verticalCenter } onTiklandi: parent.tiklandi() }
    }
    Flickable {
        id: fl
        anchors { left: parent.left; right: parent.right; top: cubuk.visible ? cubuk.bottom : ust.bottom; bottom: alt.top; leftMargin: 28; rightMargin: 28; topMargin: 18 } clip: true
        contentHeight: ic.implicitHeight + 20; boundsBehavior: Flickable.StopAtBounds; visible: !(kok.ayrinti && kok.kip === "guncelliyor")
        Column {
            id: ic
            width: parent.width; spacing: 10
            Kutu { visible: kok.hata !== ""; color: "#43231f"; yazi: kok.hata; dugme: "Terminalde aç"; onTiklandi: Depo.cagir({ k: "terminal", ne: "guncelle" }) }
            Kutu { visible: (kok.v?.hata ?? "") !== ""; color: "#43231f"; yazi: kok.v?.hata ?? "" }
            Kutu { visible: kok.haberci !== ""; color: "#173527"; yazi: kok.haberci + (kok.v?.goruntu && kok.haberci.includes("kuruldu") ? " Bir sorun çıkarsa açılış menüsündeki görüntülerden öncesine dönebilirsin." : "") }
            Kutu { visible: kok.v?.yenidenBaslat ?? false; color: "#3a3018"; yazi: "Güncellemelerin tamamlanması için bilgisayarı yeniden başlat."; dugme: "Yeniden başlat"; onTiklandi: Depo.cagir({ k: "yenidenBaslat" }) }
            Repeater { model: kok.v?.haber ?? []; Kutu { required property var modelData; color: "#1a2b4d"; yazi: "Güncellemeden önce oku: " + modelData.baslik; dugme: "Duyuruyu aç"; onTiklandi: Qt.openUrlExternally(modelData.adres) } }
            Repeater {
                model: kok.turler
                Column {
                    id: gr
                    required property var modelData
                    readonly property var l: kok.liste.filter(x => x.tur === modelData.t).sort((a, b) => a.ad.localeCompare(b.ad))
                    property bool acik: modelData.t !== "parca"
                    visible: l.length > 0; width: ic.width; spacing: 0
                    Item {
                        width: parent.width; height: 48
                        Kirigami.Icon { id: ok; width: 18; height: 18; source: gr.acik ? "arrow-down" : "arrow-right"; isMask: true; color: Tema.yazi; anchors.verticalCenter: bs.verticalCenter }
                        Yazi { id: bs; anchors { left: ok.right; leftMargin: 8; bottom: parent.bottom; bottomMargin: 10 } text: gr.modelData.ad; font { pixelSize: 17; weight: Font.DemiBold } }
                        Yazi { anchors { left: bs.right; leftMargin: 10; baseline: bs.baseline } text: gr.l.length; font.pixelSize: 15; opacity: .6 }
                        MouseArea { anchors.fill: parent; cursorShape: Qt.PointingHandCursor; onClicked: gr.acik = !gr.acik }
                        Dugme { visible: gr.modelData.t === "aur" && kok.yardimci !== ""; anchors { right: parent.right; verticalCenter: bs.verticalCenter } yazi: "Terminalde güncelle"; onTiklandi: Depo.cagir({ k: "terminal", ne: "aur" }) }
                    }
                    Yazi { visible: gr.modelData.not !== "" && gr.acik; width: parent.width; wrapMode: Text.Wrap; text: gr.modelData.not; font.pixelSize: 14; opacity: .7; bottomPadding: 8 }
                    Repeater {
                        model: gr.acik ? gr.l : []
                        Item {
                            id: pk
                            required property var modelData
                            required property int index
                            width: gr.width; height: 54
                            Rectangle { visible: pk.index > 0; width: parent.width; height: 1; color: "#14ffffff" }
                            Kirigami.Icon { id: si; width: 28; height: 28; anchors.verticalCenter: parent.verticalCenter; source: pk.modelData.kimlik || pk.modelData.ad; fallback: "package-x-generic" }
                            Column {
                                anchors { left: si.right; leftMargin: 14; right: sr.left; rightMargin: 16; verticalCenter: parent.verticalCenter } spacing: 1
                                Yazi { width: parent.width; text: pk.modelData.ad; elide: Text.ElideRight; font { pixelSize: 15; weight: Font.DemiBold } }
                                Yazi { visible: text !== ""; width: parent.width; text: pk.modelData.aciklama; elide: Text.ElideRight; font.pixelSize: 13; opacity: .65 }
                            }
                            Yazi { id: sr; anchors { right: by.left; rightMargin: 18; verticalCenter: parent.verticalCenter } text: pk.modelData.eski ? pk.modelData.eski + "  →  " + pk.modelData.yeni : pk.modelData.yeni; font.pixelSize: 13; opacity: .8; width: Math.min(implicitWidth, 300); elide: Text.ElideMiddle }
                            Yazi { id: by; anchors { right: parent.right; verticalCenter: parent.verticalCenter } width: 62; horizontalAlignment: Text.AlignRight; text: pk.modelData.boyut > 0 ? kok.mb(pk.modelData.boyut) : ""; font.pixelSize: 13; opacity: .65 }
                        }
                    }
                }
            }
        }
    }
    Rectangle {
        visible: kok.ayrinti && kok.kip === "guncelliyor"; anchors.fill: fl; radius: 12; color: "#0a0d13"
        Flickable {
            id: kf
            anchors { fill: parent; margins: 16 } clip: true; contentHeight: kayit.implicitHeight; contentY: Math.max(0, contentHeight - height)
            TextEdit { id: kayit; width: kf.width; readOnly: true; selectByMouse: true; wrapMode: Text.WrapAnywhere; color: Tema.yazi; font { family: "monospace"; pixelSize: 13 } textFormat: TextEdit.PlainText }
        }
    }
    Item {
        id: alt
        anchors { left: parent.left; right: parent.right; bottom: parent.bottom; leftMargin: 28; rightMargin: 28 } height: 66
        Rectangle { width: parent.width; height: 1; color: "#1cffffff" }
        Row {
            anchors.verticalCenter: parent.verticalCenter; spacing: 10; visible: kok.kip !== "guncelliyor"
            Dugme { visible: (kok.v?.eskiBoyut ?? 0) > 5e7; enabled: kok.kip === "bos"; yazi: kok.kip === "temizliyor" ? "Siliniyor" : "Eski paketleri sil, " + kok.mb(kok.v?.eskiBoyut ?? 0) + " aç"; onTiklandi: { kok.haberci = ""; kok.kip = "temizliyor"; Depo.cagir({ k: "temizle" }) } }
            Dugme { visible: (kok.v?.ayarDosyasi ?? 0) > 0; yazi: kok.v?.ayarDosyasi + " ayar dosyasının yenisi var"; onTiklandi: Depo.cagir({ k: "terminal", ne: "ayar" }) }
            Yazi { visible: (kok.v?.eskiBoyut ?? 0) > 5e7; anchors.verticalCenter: parent.verticalCenter; leftPadding: 6; text: "Her paketin son iki sürümü kalır."; font.pixelSize: 13; opacity: .6 }
        }
        Dugme { visible: kok.kip === "guncelliyor"; anchors.verticalCenter: parent.verticalCenter; yazi: kok.ayrinti ? "Listeyi göster" : "Ayrıntıyı göster"; onTiklandi: kok.ayrinti = !kok.ayrinti }
    }
}
