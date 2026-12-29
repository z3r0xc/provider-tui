import QtQuick
import QtQuick.Controls.Basic
import QtQuick.Layouts
import QtQuick.Dialogs
import ProviderTui 1.0
import "components"
import "pages"

ApplicationWindow {
    id: root

    width: 1100
    height: 740
    minimumWidth: 960
    minimumHeight: 640
    visible: true
    title: "Проверка провайдеров"
    color: theme.bg

    palette.window: theme.bg
    palette.windowText: theme.text
    palette.text: theme.text
    palette.base: theme.surfaceAlt
    palette.alternateBase: theme.surface
    palette.mid: theme.border
    palette.light: theme.borderStrong
    palette.dark: theme.bg
    palette.button: theme.surfaceHigh
    palette.buttonText: theme.text
    palette.highlight: theme.accent
    palette.highlightedText: "#ffffff"
    palette.placeholderText: theme.textDim

    property string exportId: ""
    property string exportFormat: "json"

    function requestExport(id, format) {
        exportId = id
        exportFormat = format
        if (format === "csv")
            csvDialog.open()
        else
            jsonDialog.open()
    }

    function openPage(index) {
        if (index === sidebar.currentIndex)
            return
        sidebar.currentIndex = index
        var comp = index === 0 ? providersPage
            : index === 1 ? runPage
            : index === 2 ? historyPage
            : settingsPage
        stack.replace(null, comp)
    }

    Theme { id: theme }

    Backend { id: backend }

    Component.onCompleted: backend.reload()

    // Ambient background
    Rectangle {
        anchors.fill: parent
        gradient: Gradient {
            GradientStop { position: 0.0; color: theme.bgGlow }
            GradientStop { position: 0.45; color: theme.bg }
            GradientStop { position: 1.0; color: theme.bg }
        }
    }

    Row {
        anchors.fill: parent

        SideBar {
            id: sidebar
            width: 220
            height: parent.height
            onNavigate: function(index) { root.openPage(index) }
        }

        StackView {
            id: stack
            width: parent.width - sidebar.width
            height: parent.height
            initialItem: providersPage
            clip: true

            pushEnter: Transition {
                ParallelAnimation {
                    NumberAnimation { property: "opacity"; from: 0; to: 1; duration: 200; easing.type: Easing.OutCubic }
                    NumberAnimation { property: "x"; from: 36; to: 0; duration: 260; easing.type: Easing.OutCubic }
                }
            }
            pushExit: Transition {
                NumberAnimation { property: "opacity"; from: 1; to: 0; duration: 150 }
            }
            popEnter: Transition {
                ParallelAnimation {
                    NumberAnimation { property: "opacity"; from: 0; to: 1; duration: 200; easing.type: Easing.OutCubic }
                    NumberAnimation { property: "x"; from: -36; to: 0; duration: 260; easing.type: Easing.OutCubic }
                }
            }
            popExit: Transition {
                NumberAnimation { property: "opacity"; from: 1; to: 0; duration: 150 }
            }
            replaceEnter: Transition {
                ParallelAnimation {
                    NumberAnimation { property: "opacity"; from: 0; to: 1; duration: 200; easing.type: Easing.OutCubic }
                    NumberAnimation { property: "x"; from: 28; to: 0; duration: 260; easing.type: Easing.OutCubic }
                }
            }
            replaceExit: Transition {
                ParallelAnimation {
                    NumberAnimation { property: "opacity"; from: 1; to: 0; duration: 130 }
                    NumberAnimation { property: "x"; from: 0; to: -20; duration: 130; easing.type: Easing.InCubic }
                }
            }
        }
    }

    Component { id: providersPage; ProvidersPage { } }
    Component { id: runPage; RunPage { } }
    Component { id: historyPage; HistoryPage { } }
    Component { id: settingsPage; SettingsPage { } }

    // Status / error toast
    Rectangle {
        id: toast
        property string toastKind: "success"   // success | error
        property string message: ""

        z: 100
        visible: opacity > 0
        opacity: 0
        anchors.horizontalCenter: parent.horizontalCenter
        anchors.bottom: parent.bottom
        anchors.bottomMargin: 22
        width: Math.min(640, toastText.implicitWidth + 78)
        height: 46
        radius: theme.radiusMd + 2
        color: toastKind === "error" ? "#3a1822" : theme.surfaceHigh
        border.width: 1
        border.color: toastKind === "error" ? Qt.rgba(theme.error.r, theme.error.g, theme.error.b, 0.65) : theme.borderStrong

        Behavior on opacity { NumberAnimation { duration: 180; easing.type: Easing.OutCubic } }
        transform: Translate {
            y: toast.opacity > 0 ? 0 : 14
            Behavior on y { NumberAnimation { duration: 220; easing.type: Easing.OutCubic } }
        }

        function show(msg, kind) {
            message = msg
            toastKind = kind
            opacity = 1
            toastTimer.restart()
        }

        function dismiss() {
            toastTimer.stop()
            opacity = 0
        }

        RowLayout {
            anchors.fill: parent
            anchors.leftMargin: 14
            anchors.rightMargin: 12
            spacing: 10

            Rectangle {
                Layout.preferredWidth: 9
                Layout.preferredHeight: 9
                radius: 4.5
                color: toast.toastKind === "error" ? theme.error : theme.success
            }

            Text {
                id: toastText
                text: toast.message
                color: theme.text
                font.pixelSize: 13
                elide: Text.ElideRight
                Layout.fillWidth: true
            }

            Text {
                text: "✕"
                color: theme.textMuted
                font.pixelSize: 13
                TapHandler { onTapped: toast.dismiss() }
            }
        }

        TapHandler { onTapped: toast.dismiss() }

        Timer {
            id: toastTimer
            interval: 4200
            onTriggered: toast.opacity = 0
        }
    }

    Connections {
        target: backend

        function onStatusMessageChanged() {
            if (backend.statusMessage.length > 0)
                toast.show(backend.statusMessage, "success")
        }

        function onErrorMessageChanged() {
            if (backend.errorMessage.length > 0)
                toast.show(backend.errorMessage, "error")
        }
    }

    FileDialog {
        id: jsonDialog
        title: "Экспорт истории в JSON"
        fileMode: FileDialog.SaveFile
        defaultSuffix: "json"
        nameFilters: ["JSON (*.json)"]
        onAccepted: backend.exportHistoryJson(root.exportId, selectedFile)
    }

    FileDialog {
        id: csvDialog
        title: "Экспорт истории в CSV"
        fileMode: FileDialog.SaveFile
        defaultSuffix: "csv"
        nameFilters: ["CSV (*.csv)"]
        onAccepted: backend.exportHistoryCsv(root.exportId, selectedFile)
    }
}
