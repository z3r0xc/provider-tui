import QtQuick
import QtQuick.Layouts

Rectangle {
    id: root
    property int currentIndex: 0
    signal navigate(int index)

    readonly property var items: [
        { glyph: "◈", title: "Провайдеры", hint: "Ключи и адреса" },
        { glyph: "▶", title: "Проверка", hint: "Запуск моделей" },
        { glyph: "◷", title: "История", hint: "Прошлые запуски" },
        { glyph: "⚙", title: "Настройки", hint: "Хранилище и пути" }
    ]

    readonly property int itemHeight: 58
    readonly property int topOffset: 82

    color: theme.surface
    border.width: 0

    Rectangle {
        anchors.right: parent.right
        anchors.top: parent.top
        anchors.bottom: parent.bottom
        width: 1
        color: theme.border
    }

    // Brand
    RowLayout {
        anchors.left: parent.left
        anchors.right: parent.right
        anchors.top: parent.top
        anchors.leftMargin: 18
        anchors.rightMargin: 18
        anchors.topMargin: 20
        spacing: 10

        Rectangle {
            Layout.preferredWidth: 32
            Layout.preferredHeight: 32
            radius: 9
            gradient: Gradient {
                GradientStop { position: 0.0; color: theme.accentHover }
                GradientStop { position: 1.0; color: theme.accentPress }
            }
            Text {
                anchors.centerIn: parent
                text: "P"
                color: "#ffffff"
                font.pixelSize: 17
                font.weight: Font.Bold
            }
        }

        ColumnLayout {
            Layout.fillWidth: true
            spacing: 0
            Text {
                text: "Provider TUI"
                color: theme.text
                font.pixelSize: 14
                font.weight: Font.DemiBold
            }
            Text {
                text: "проверка моделей"
                color: theme.textDim
                font.pixelSize: 11
            }
        }
    }

    // Animated active indicator
    Rectangle {
        id: indicator
        x: 0
        y: root.topOffset + root.currentIndex * root.itemHeight + 10
        width: 3
        height: root.itemHeight - 20
        radius: 1.5
        color: theme.accent
        Behavior on y { NumberAnimation { duration: 280; easing.type: theme.easeOut } }
    }

    Column {
        anchors.left: parent.left
        anchors.right: parent.right
        anchors.top: parent.top
        anchors.topMargin: root.topOffset
        spacing: 0

        Repeater {
            model: root.items
            Rectangle {
                id: navItem
                required property var modelData
                required property int index

                readonly property bool active: root.currentIndex === index
                property bool hovered: hover.hovered

                width: root.width
                height: root.itemHeight
                color: active ? Qt.rgba(theme.accent.r, theme.accent.g, theme.accent.b, 0.12)
                    : hovered ? Qt.rgba(1, 1, 1, 0.04)
                    : "transparent"
                HoverHandler { id: hover }
                TapHandler { onTapped: root.navigate(navItem.index) }
                Behavior on color { ColorAnimation { duration: theme.durFast } }

                RowLayout {
                    anchors.fill: parent
                    anchors.leftMargin: 20
                    anchors.rightMargin: 16
                    spacing: 12

                    Text {
                        text: navItem.modelData.glyph
                        color: navItem.active ? theme.accent : theme.textMuted
                        font.pixelSize: 15
                        Layout.preferredWidth: 18
                        horizontalAlignment: Text.AlignHCenter
                        Behavior on color { ColorAnimation { duration: theme.durFast } }
                    }

                    ColumnLayout {
                        Layout.fillWidth: true
                        spacing: 0
                        Text {
                            text: navItem.modelData.title
                            color: navItem.active ? theme.text : theme.textMuted
                            font.pixelSize: 13
                            font.weight: navItem.active ? Font.DemiBold : Font.Normal
                            Behavior on color { ColorAnimation { duration: theme.durFast } }
                        }
                        Text {
                            text: navItem.modelData.hint
                            color: theme.textDim
                            font.pixelSize: 11
                            elide: Text.ElideRight
                            Layout.fillWidth: true
                        }
                    }
                }
            }
        }
    }

    // Footer: keyring mode
    Rectangle {
        anchors.left: parent.left
        anchors.right: parent.right
        anchors.bottom: parent.bottom
        anchors.margins: 16
        height: 42
        radius: theme.radiusSm + 2
        color: theme.surfaceAlt
        border.width: 1
        border.color: theme.border

        RowLayout {
            anchors.fill: parent
            anchors.leftMargin: 12
            anchors.rightMargin: 12
            spacing: 8

            Rectangle {
                Layout.preferredWidth: 8
                Layout.preferredHeight: 8
                radius: 4
                color: backend.keyringMode ? theme.success : theme.warning
            }
            ColumnLayout {
                Layout.fillWidth: true
                spacing: 0
                Text {
                    text: backend.keyringMode ? "Хранилище ОС" : "JSON-файл"
                    color: theme.text
                    font.pixelSize: 12
                    font.weight: Font.DemiBold
                }
                Text {
                    text: "режим хранения ключей"
                    color: theme.textDim
                    font.pixelSize: 10
                    elide: Text.ElideRight
                    Layout.fillWidth: true
                }
            }
        }
    }
}
