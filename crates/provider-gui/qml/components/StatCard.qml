import QtQuick
import QtQuick.Layouts

GlassCard {
    id: root
    property string label: ""
    property real value: 0
    property string suffix: ""
    property int decimals: 0
    property color accentColor: theme.accent
    property string hint: ""
    property real shown: 0

    implicitHeight: 88
    implicitWidth: 150

    Component.onCompleted: shown = value
    onValueChanged: shown = value
    Behavior on shown { NumberAnimation { duration: theme.durSlow; easing.type: theme.easeOut } }

    ColumnLayout {
        anchors.fill: parent
        anchors.leftMargin: 12
        anchors.rightMargin: 12
        anchors.topMargin: 9
        anchors.bottomMargin: 7
        spacing: 1

        RowLayout {
            Layout.fillWidth: true
            spacing: 7
            Rectangle {
                Layout.preferredWidth: 8
                Layout.preferredHeight: 8
                radius: 4
                color: root.accentColor
                Layout.alignment: Qt.AlignVCenter
            }
            Text {
                text: root.label
                color: theme.textMuted
                font.pixelSize: 12
                elide: Text.ElideRight
                Layout.fillWidth: true
            }
        }

        Text {
            text: root.shown.toFixed(root.decimals) + root.suffix
            color: theme.text
            font.pixelSize: 22
            font.weight: Font.DemiBold
            Layout.fillWidth: true
            elide: Text.ElideRight
        }

        Text {
            visible: root.hint.length > 0
            text: root.hint
            color: theme.textDim
            font.pixelSize: 11
            elide: Text.ElideRight
            Layout.fillWidth: true
        }
    }
}
