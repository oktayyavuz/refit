pragma Singleton
import QtQuick
import refit

QtObject { function cagir(i) { return JSON.parse(Arka.cagir(JSON.stringify(i))) } }
