import QtQuick
import QtQuick.Layouts

Item {
    id: root
    property string status: "waiting"
    property string label: ""

    readonly property color tint: theme.statusColor(status)
    readonly property color fill: status === "done" ? theme.successBg
        : status === "error" ? theme.errorBg
        : status === "running" ? theme.surfaceRose
        : theme.surfaceHi

    implicitWidth: row.implicitWidth + 16
    implicitHeight: 20

    PixelRect {
        anchors.fill: parent
        fillColor: root.fill
        strokeColor: theme.alpha(root.tint, 0.45)
        strokeWidth: 1
        cut: 4
        step: 2
        Behavior on fillColor { ColorAnimation { duration: theme.durNormal } }
        Behavior on strokeColor { ColorAnimation { duration: theme.durNormal } }
    }

    RowLayout {
        id: row
        anchors.centerIn: parent
        spacing: 5

        Rectangle {
            visible: root.status !== "waiting"
            Layout.preferredWidth: 6
            Layout.preferredHeight: 6
            color: root.tint

            SequentialAnimation on opacity {
                running: root.status === "running"
                loops: Animation.Infinite
                NumberAnimation { from: 1.0; to: 0.35; duration: 550; easing.type: Easing.InOutSine }
                NumberAnimation { from: 0.35; to: 1.0; duration: 550; easing.type: Easing.InOutSine }
            }
        }

        Text {
            text: root.label.length > 0 ? root.label : theme.statusText(root.status)
            color: root.tint
            font.family: theme.fontBody
            font.pixelSize: 10
            font.weight: Font.DemiBold
            font.letterSpacing: 0.3
        }
    }
}
