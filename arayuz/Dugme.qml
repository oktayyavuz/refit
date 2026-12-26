import QtQuick
import org.kde.kirigami as Kirigami

Rectangle {
    id: d
    property string simge
    property string ad
    property string yazi
    property string tus
    property bool secili: false
    property bool asil: false
    signal tiklandi
    width: yazi ? ic.implicitWidth + 26 : 38; height: 38; radius: 8; opacity: enabled ? 1 : .35
    color: asil ? (f.containsMouse ? "#e3e7ee" : "#ffffff") : secili ? "#ffffff" : f.containsMouse ? "#24ffffff" : yazi ? "#14ffffff" : "transparent"
    readonly property color renk: asil || secili ? "#0f1216" : "#f4f5f7"
    Accessible.role: Accessible.Button; Accessible.name: ad || yazi; Accessible.onPressAction: tiklandi()
    Row {
        id: ic
        anchors.centerIn: parent; spacing: 8
        Kirigami.Icon { visible: d.simge !== ""; width: 20; height: 20; source: d.simge; isMask: true; color: d.renk; anchors.verticalCenter: parent.verticalCenter }
        Yazi { visible: d.yazi !== ""; text: d.yazi; color: d.renk; font { pixelSize: 15; weight: Font.DemiBold } anchors.verticalCenter: parent.verticalCenter }
    }
    MouseArea { id: f; anchors.fill: parent; hoverEnabled: true; cursorShape: Qt.PointingHandCursor; onClicked: d.tiklandi() }
    // İpucu pencereden taşmasın diye kenarda içeri kayar.
    Rectangle {
        visible: f.containsMouse && d.ad !== "" && gecikme.gecti; z: 9
        readonly property real sol: d.mapToItem(null, 0, 0).x
        x: Math.max(8 - sol, Math.min((d.width - width) / 2, (d.Window.width ?? 9999) - sol - width - 8)); y: d.height + 8
        width: iy.implicitWidth + 20; height: 30; radius: 6; color: "#2a2e36"
        Yazi { id: iy; anchors.centerIn: parent; text: d.tus ? d.ad + "  " + d.tus : d.ad; font.pixelSize: 13 }
    }
    Timer { id: gecikme; property bool gecti: false; interval: 450; running: f.containsMouse; onTriggered: gecti = true; onRunningChanged: if (!f.containsMouse) gecti = false }
}
