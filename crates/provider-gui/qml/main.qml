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
    // Обычное окно (WS_OVERLAPPEDWINDOW) с оконными стилями: системная рамка/заголовок
    // скрываются нативно в src/window_icon.cpp (WM_NCCALCSIZE), поэтому кастомный title bar
    // сохраняется, а Windows/DWM применяют штатные анимации minimize/maximize/restore и Snap.
    flags: Qt.Window | Qt.WindowTitleHint
        | Qt.WindowMinimizeButtonHint | Qt.WindowMaximizeButtonHint
        | Qt.WindowSystemMenuHint | Qt.WindowCloseButtonHint

    palette.window: theme.bg
    palette.windowText: theme.text
    palette.text: theme.text
    palette.base: theme.surfaceHi
    palette.alternateBase: theme.surface
    palette.mid: theme.border
    palette.light: theme.borderStrong
    palette.dark: theme.bg
    palette.button: theme.surfaceHi
    palette.buttonText: theme.text
    palette.highlight: theme.rose
    palette.highlightedText: theme.cream
    palette.placeholderText: theme.dim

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

    function toggleMaximize() {
        if (root.visibility === Window.Maximized || root.visibility === Window.Minimized)
            root.showNormal()
        else
            root.showMaximized()
    }

    Theme { id: theme }

    Backend { id: backend }

    Component.onCompleted: backend.reload()

    ColumnLayout {
        anchors.fill: parent
        spacing: 0

        // ── Title bar (44px, frameless, drag region) ─────────────────────────
        Item {
            id: titleBar
            Layout.fillWidth: true
            Layout.preferredHeight: 44

            property bool manualDrag: false
            property point pressPoint
            property point pressGlobal
            property real winX: 0
            property real winY: 0

            Rectangle {
                anchors.fill: parent
                color: theme.bg
            }
            Rectangle {
                anchors.left: parent.left
                anchors.right: parent.right
                anchors.bottom: parent.bottom
                height: 1
                color: theme.borderSoft
            }

            MouseArea {
                anchors.fill: parent
                acceptedButtons: Qt.LeftButton

                onPressed: function(mouse) {
                    titleBar.manualDrag = false
                    titleBar.pressPoint = Qt.point(mouse.x, mouse.y)
                }
                onPositionChanged: function(mouse) {
                    if (!pressed || titleBar.manualDrag)
                        return
                    var dx = Math.abs(mouse.x - titleBar.pressPoint.x)
                    var dy = Math.abs(mouse.y - titleBar.pressPoint.y)
                    if (dx + dy < 4)
                        return
                    titleBar.pressGlobal = titleBar.mapToGlobal(titleBar.pressPoint.x, titleBar.pressPoint.y)
                    titleBar.winX = root.x
                    titleBar.winY = root.y
                    if (!root.startSystemMove()) {
                        titleBar.manualDrag = true
                        var g = titleBar.mapToGlobal(mouse.x, mouse.y)
                        root.x = titleBar.winX + (g.x - titleBar.pressGlobal.x)
                        root.y = titleBar.winY + (g.y - titleBar.pressGlobal.y)
                    }
                }
                onReleased: titleBar.manualDrag = false
                onDoubleClicked: root.toggleMaximize()
            }

            RowLayout {
                anchors.fill: parent
                anchors.leftMargin: 14
                anchors.rightMargin: 0
                spacing: 10

                Text {
                    text: ">_"
                    color: theme.cream
                    font.family: theme.fontMono
                    font.pixelSize: 14
                    font.weight: Font.Bold
                }
                Rectangle {
                    Layout.preferredWidth: 1
                    Layout.preferredHeight: 16
                    color: theme.border
                }
                Text {
                    text: "Provider TUI"
                    color: theme.cream
                    font.family: theme.fontUi
                    font.pixelSize: 17
                    font.weight: Font.DemiBold
                }
                Item { Layout.fillWidth: true }

                // Свернуть
                Item {
                    Layout.preferredWidth: 44
                    Layout.preferredHeight: 44

                    Rectangle {
                        anchors.fill: parent
                        color: minHover.hovered ? theme.surfaceHi : "transparent"
                        Behavior on color { ColorAnimation { duration: theme.durFast } }
                    }
                    Rectangle {
                        anchors.centerIn: parent
                        width: 11
                        height: 1
                        color: minHover.hovered ? theme.cream : theme.textSoft
                    }
                    HoverHandler { id: minHover }
                    TapHandler { onTapped: root.showMinimized() }
                }

                // Развернуть / восстановить
                Item {
                    id: maxButton
                    Layout.preferredWidth: 44
                    Layout.preferredHeight: 44

                    Rectangle {
                        anchors.fill: parent
                        color: maxHover.hovered ? theme.surfaceHi : "transparent"
                        Behavior on color { ColorAnimation { duration: theme.durFast } }
                    }
                    readonly property color glyphColor: maxHover.hovered ? theme.cream : theme.textSoft

                    // Обычное состояние: один квадрат
                    Rectangle {
                        visible: root.visibility !== Window.Maximized
                        anchors.centerIn: parent
                        width: 10
                        height: 10
                        color: "transparent"
                        border.width: 1
                        border.color: maxButton.glyphColor
                    }
                    // Развёрнуто: значок «восстановить» из двух квадратов
                    Rectangle {
                        visible: root.visibility === Window.Maximized
                        x: 21
                        y: 15
                        width: 9
                        height: 9
                        color: "transparent"
                        border.width: 1
                        border.color: maxButton.glyphColor
                    }
                    Rectangle {
                        visible: root.visibility === Window.Maximized
                        x: 15
                        y: 19
                        width: 9
                        height: 9
                        color: maxHover.hovered ? theme.surfaceHi : "transparent"
                        border.width: 1
                        border.color: maxButton.glyphColor
                    }
                    HoverHandler { id: maxHover }
                    TapHandler { onTapped: root.toggleMaximize() }
                }

                // Закрыть
                Item {
                    Layout.preferredWidth: 44
                    Layout.preferredHeight: 44

                    Rectangle {
                        anchors.fill: parent
                        color: closeHover.hovered ? theme.errorBg : "transparent"
                        Behavior on color { ColorAnimation { duration: theme.durFast } }
                    }
                    AppIcon {
                        anchors.centerIn: parent
                        source: "x"
                        size: 15
                        color: closeHover.hovered ? theme.error : theme.textSoft
                    }
                    HoverHandler { id: closeHover }
                    TapHandler { onTapped: root.close() }
                }
            }
        }

        // ── Body ─────────────────────────────────────────────────────────────
        RowLayout {
            Layout.fillWidth: true
            Layout.fillHeight: true
            spacing: 0

            SideBar {
                id: sidebar
                Layout.preferredWidth: 190
                Layout.fillHeight: true
                onNavigate: function(index) { root.openPage(index) }
            }

            StackView {
                id: stack
                Layout.fillWidth: true
                Layout.fillHeight: true
                initialItem: providersPage
                clip: true

                pushEnter: Transition {
                    ParallelAnimation {
                        NumberAnimation { property: "opacity"; from: 0; to: 1; duration: 220; easing.type: Easing.OutCubic }
                        NumberAnimation { property: "x"; from: 12; to: 0; duration: 220; easing.type: Easing.OutCubic }
                    }
                }
                pushExit: Transition {
                    ParallelAnimation {
                        NumberAnimation { property: "opacity"; from: 1; to: 0; duration: 160; easing.type: Easing.OutCubic }
                        NumberAnimation { property: "x"; from: 0; to: -8; duration: 160; easing.type: Easing.OutCubic }
                    }
                }
                popEnter: Transition {
                    ParallelAnimation {
                        NumberAnimation { property: "opacity"; from: 0; to: 1; duration: 220; easing.type: Easing.OutCubic }
                        NumberAnimation { property: "x"; from: -12; to: 0; duration: 220; easing.type: Easing.OutCubic }
                    }
                }
                popExit: Transition {
                    ParallelAnimation {
                        NumberAnimation { property: "opacity"; from: 1; to: 0; duration: 160; easing.type: Easing.OutCubic }
                        NumberAnimation { property: "x"; from: 0; to: 8; duration: 160; easing.type: Easing.OutCubic }
                    }
                }
                replaceEnter: Transition {
                    ParallelAnimation {
                        NumberAnimation { property: "opacity"; from: 0; to: 1; duration: 220; easing.type: Easing.OutCubic }
                        NumberAnimation { property: "x"; from: 12; to: 0; duration: 220; easing.type: Easing.OutCubic }
                    }
                }
                replaceExit: Transition {
                    ParallelAnimation {
                        NumberAnimation { property: "opacity"; from: 1; to: 0; duration: 160; easing.type: Easing.OutCubic }
                        NumberAnimation { property: "x"; from: 0; to: -8; duration: 160; easing.type: Easing.OutCubic }
                    }
                }
            }
        }
    }

    Component { id: providersPage; ProvidersPage { } }
    Component { id: runPage; RunPage { } }
    Component { id: historyPage; HistoryPage { } }
    Component { id: settingsPage; SettingsPage { } }

    // ── Resize handles (невидимые зоны по краям окна) ────────────────────────
    MouseArea {
        z: 200
        anchors.top: parent.top
        anchors.left: parent.left
        anchors.right: parent.right
        height: 4
        cursorShape: Qt.SizeVerCursor
        enabled: root.visibility !== Window.Maximized
        onPressed: root.startSystemResize(Qt.TopEdge)
    }
    MouseArea {
        z: 200
        anchors.bottom: parent.bottom
        anchors.left: parent.left
        anchors.right: parent.right
        height: 4
        cursorShape: Qt.SizeVerCursor
        enabled: root.visibility !== Window.Maximized
        onPressed: root.startSystemResize(Qt.BottomEdge)
    }
    MouseArea {
        z: 200
        anchors.left: parent.left
        anchors.top: parent.top
        anchors.bottom: parent.bottom
        width: 4
        cursorShape: Qt.SizeHorCursor
        enabled: root.visibility !== Window.Maximized
        onPressed: root.startSystemResize(Qt.LeftEdge)
    }
    MouseArea {
        z: 200
        anchors.right: parent.right
        anchors.top: parent.top
        anchors.bottom: parent.bottom
        width: 4
        cursorShape: Qt.SizeHorCursor
        enabled: root.visibility !== Window.Maximized
        onPressed: root.startSystemResize(Qt.RightEdge)
    }
    MouseArea {
        z: 201
        anchors.top: parent.top
        anchors.left: parent.left
        width: 8
        height: 8
        cursorShape: Qt.SizeFDiagCursor
        enabled: root.visibility !== Window.Maximized
        onPressed: root.startSystemResize(Qt.TopEdge | Qt.LeftEdge)
    }
    MouseArea {
        z: 201
        anchors.top: parent.top
        anchors.right: parent.right
        width: 8
        height: 8
        cursorShape: Qt.SizeBDiagCursor
        enabled: root.visibility !== Window.Maximized
        onPressed: root.startSystemResize(Qt.TopEdge | Qt.RightEdge)
    }
    MouseArea {
        z: 201
        anchors.bottom: parent.bottom
        anchors.left: parent.left
        width: 8
        height: 8
        cursorShape: Qt.SizeBDiagCursor
        enabled: root.visibility !== Window.Maximized
        onPressed: root.startSystemResize(Qt.BottomEdge | Qt.LeftEdge)
    }
    MouseArea {
        z: 201
        anchors.bottom: parent.bottom
        anchors.right: parent.right
        width: 8
        height: 8
        cursorShape: Qt.SizeFDiagCursor
        enabled: root.visibility !== Window.Maximized
        onPressed: root.startSystemResize(Qt.BottomEdge | Qt.RightEdge)
    }

    // ── Toast ────────────────────────────────────────────────────────────────
    PixelRect {
        id: toast
        property string toastKind: "success"   // success | error
        property string message: ""

        z: 100
        visible: opacity > 0
        opacity: 0
        anchors.right: parent.right
        anchors.rightMargin: root.width < 1040 ? 12 : 16
        anchors.bottom: parent.bottom
        anchors.bottomMargin: root.width < 1040 ? 12 : 16
        width: Math.min(640, toastText.implicitWidth + 92)
        height: 44
        fillColor: theme.surface
        strokeColor: toast.toastKind === "error" ? theme.error : theme.rose
        strokeWidth: 1
        cut: 8
        step: 4

        Behavior on opacity { NumberAnimation { duration: 200; easing.type: Easing.OutCubic } }
        transform: Translate {
            y: toast.opacity > 0 ? 0 : 14
            Behavior on y { NumberAnimation { duration: 200; easing.type: Easing.OutCubic } }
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
            anchors.leftMargin: 12
            anchors.rightMargin: 10
            spacing: 9

            AppIcon {
                source: toast.toastKind === "error" ? "circle-alert" : "circle-check"
                size: 16
                color: toast.toastKind === "error" ? theme.error : theme.success
                Layout.alignment: Qt.AlignVCenter
            }

            Text {
                id: toastText
                text: toast.message
                color: theme.text
                font.family: theme.fontBody
                font.pixelSize: 12
                elide: Text.ElideRight
                Layout.fillWidth: true
            }

            IconButton {
                iconSource: "x"
                iconSize: 13
                implicitWidth: 26
                implicitHeight: 26
                onClicked: toast.dismiss()
            }
        }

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
