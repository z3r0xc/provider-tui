import QtQuick
import QtQuick.Layouts

// KPI-блок: uppercase-лейбл + крупное число cream (Bahnschrift), плавный счётчик.
Item {
    id: root
    property string label: ""
    property real value: 0
    property string suffix: ""
    property int decimals: 0
    property color accentColor: theme.rose
    property color labelColor: theme.muted
    property color valueColor: theme.cream
    property string hint: ""
    property real shown: 0

    implicitHeight: 52
    implicitWidth: 92

    Component.onCompleted: shown = value
    onValueChanged: shown = value
    Behavior on shown { NumberAnimation { duration: 300; easing.type: theme.easeOut } }

    ColumnLayout {
        anchors.fill: parent
        spacing: 1

        Text {
            text: root.label.toUpperCase()
            color: root.labelColor
            font.family: theme.fontBody
            font.pixelSize: 10
            font.weight: Font.DemiBold
            font.letterSpacing: 0.8
            elide: Text.ElideRight
            Layout.fillWidth: true
        }

        Text {
            text: root.shown.toFixed(root.decimals) + root.suffix
            color: root.valueColor
            font.family: theme.fontUi
            font.pixelSize: 23
            font.weight: Font.DemiBold
            elide: Text.ElideRight
            Layout.fillWidth: true
        }

        Text {
            visible: root.hint.length > 0
            text: root.hint
            color: theme.dim
            font.family: theme.fontBody
            font.pixelSize: 10
            elide: Text.ElideRight
            Layout.fillWidth: true
        }
    }
}
