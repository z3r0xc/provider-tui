import QtQuick
import QtQuick.Controls.Basic
import QtQuick.Layouts

Rectangle {
    id: root
    property int currentIndex: 0
    signal navigate(int index)

    readonly property var items: [
        { icon: "layers", title: "Провайдеры", hint: "Ключи и адреса" },
        { icon: "play", title: "Проверка", hint: "Запуск моделей" },
        { icon: "history", title: "История", hint: "Прошлые запуски" },
        { icon: "settings", title: "Настройки", hint: "Хранилище и пути" }
    ]

    readonly property int itemHeight: 56
    readonly property int topOffset: 92

    color: theme.bg

    Rectangle {
        anchors.right: parent.right
        anchors.top: parent.top
        anchors.bottom: parent.bottom
        width: 1
        color: theme.borderSoft
    }

    // Brand
    RowLayout {
        anchors.left: parent.left
        anchors.right: parent.right
        anchors.top: parent.top
        anchors.leftMargin: 16
        anchors.rightMargin: 10
        anchors.topMargin: 18
        spacing: 10

        Image {
            Layout.preferredWidth: 34
            Layout.preferredHeight: 34
            source: "qrc:/qt/qml/ProviderTui/assets/icon.svg"
            sourceSize.width: 68
            sourceSize.height: 68
            fillMode: Image.PreserveAspectFit
            smooth: true
        }

        ColumnLayout {
            Layout.fillWidth: true
            spacing: 0

            Text {
                text: "Provider TUI"
                color: theme.cream
                font.family: theme.fontUi
                font.pixelSize: 15
                font.weight: Font.DemiBold
                elide: Text.ElideRight
                Layout.fillWidth: true
            }
            Text {
                text: "проверка моделей"
                color: theme.muted
                font.family: theme.fontBody
                font.pixelSize: 10
                elide: Text.ElideRight
                Layout.fillWidth: true
            }
        }
    }

    // Скользящая подсветка активного пункта
    PixelRect {
        id: activeBg
        x: 8
        width: root.width - 16
        height: root.itemHeight - 8
        y: root.topOffset + root.currentIndex * root.itemHeight + 4
        fillColor: theme.surfaceRose
        strokeWidth: 0
        cut: 6
        step: 3
        Behavior on y { NumberAnimation { duration: 180; easing.type: theme.easeOut } }

        Rectangle {
            anchors.left: parent.left
            anchors.top: parent.top
            anchors.bottom: parent.bottom
            width: 4
            color: theme.rose
        }
    }

    Column {
        anchors.left: parent.left
        anchors.right: parent.right
        anchors.top: parent.top
        anchors.topMargin: root.topOffset

        Repeater {
            model: root.items
            Item {
                id: navItem
                required property var modelData
                required property int index

                readonly property bool active: root.currentIndex === index

                width: root.width
                height: root.itemHeight

                HoverHandler { id: hover }
                TapHandler { onTapped: root.navigate(navItem.index) }

                Rectangle {
                    anchors.fill: parent
                    anchors.margins: 4
                    color: hover.hovered && !navItem.active ? Qt.rgba(1, 1, 1, 0.04) : "transparent"
                    Behavior on color { ColorAnimation { duration: theme.durFast } }
                }

                RowLayout {
                    anchors.fill: parent
                    anchors.leftMargin: 22
                    anchors.rightMargin: 10
                    spacing: 11

                    AppIcon {
                        source: navItem.modelData.icon
                        size: 18
                        color: navItem.active ? theme.cream : theme.muted
                        Behavior on color { ColorAnimation { duration: theme.durFast } }
                    }

                    ColumnLayout {
                        Layout.fillWidth: true
                        spacing: 0

                        Text {
                            text: navItem.modelData.title
                            color: navItem.active ? theme.cream : theme.textSoft
                            font.family: theme.fontBody
                            font.pixelSize: 13
                            font.weight: navItem.active ? Font.DemiBold : Font.Normal
                            elide: Text.ElideRight
                            Layout.fillWidth: true
                            Behavior on color { ColorAnimation { duration: theme.durFast } }
                        }
                        Text {
                            text: navItem.modelData.hint
                            color: theme.muted
                            font.family: theme.fontBody
                            font.pixelSize: 10
                            elide: Text.ElideRight
                            Layout.fillWidth: true
                        }
                    }
                }
            }
        }
    }

    // Статус хранилища
    Item {
        id: footer
        anchors.left: parent.left
        anchors.right: parent.right
        anchors.bottom: parent.bottom
        anchors.leftMargin: 12
        anchors.rightMargin: 12
        anchors.bottomMargin: 14
        height: 42

        HoverHandler { id: footHover }
        ToolTip.visible: footHover.hovered
        ToolTip.delay: 350
        ToolTip.text: (backend.keyringMode === "keyring"
            ? "Хранилище ОС: "
            : backend.keyringMode === "keyfile" ? "Файл ключа: " : "Ключ недоступен: ")
            + backend.dbPath

        PixelRect {
            anchors.fill: parent
            fillColor: theme.surface
            strokeColor: theme.borderSoft
            strokeWidth: 1
            cut: 6
            step: 3
        }

        RowLayout {
            anchors.fill: parent
            anchors.leftMargin: 10
            anchors.rightMargin: 8
            spacing: 8

            Rectangle {
                Layout.preferredWidth: 7
                Layout.preferredHeight: 7
                Layout.alignment: Qt.AlignVCenter
                color: backend.keyringMode === "keyring"
                    ? theme.success
                    : backend.keyringMode === "keyfile" ? theme.warning : theme.error
            }

            Text {
                Layout.fillWidth: true
                text: backend.keyringMode === "keyring"
                    ? "Хранилище ОС · подключено"
                    : backend.keyringMode === "keyfile"
                        ? "Файл ключа · рядом с БД"
                        : "Ключ шифрования недоступен"
                color: theme.muted
                font.family: theme.fontBody
                font.pixelSize: 10
                wrapMode: Text.WordWrap
                maximumLineCount: 2
                elide: Text.ElideRight
                lineHeight: 1.1
            }
        }
    }
}
