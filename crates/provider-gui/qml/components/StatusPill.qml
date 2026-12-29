import QtQuick
import QtQuick.Layouts

Rectangle {
    id: root
    property string status: "waiting"
    property string label: ""

    readonly property color tint: theme.statusColor(status)

    implicitWidth: row.implicitWidth + 18
    implicitHeight: 24
    radius: height / 2
    color: Qt.rgba(tint.r, tint.g, tint.b, 0.12)
    border.width: 1
    border.color: Qt.rgba(tint.r, tint.g, tint.b, 0.35)
    Behavior on color { ColorAnimation { duration: theme.durNormal } }
    Behavior on border.color { ColorAnimation { duration: theme.durNormal } }

    RowLayout {
        id: row
        anchors.centerIn: parent
        spacing: 6

        Item {
            Layout.preferredWidth: 9
            Layout.preferredHeight: 9
            Layout.alignment: Qt.AlignVCenter

            Rectangle {
                id: dot
                anchors.centerIn: parent
                width: 7
                height: 7
                radius: 3.5
                color: root.tint
                Behavior on color { ColorAnimation { duration: theme.durFast } }
            }

            Rectangle {
                id: pulse
                anchors.centerIn: parent
                width: 7
                height: 7
                radius: 3.5
                color: "transparent"
                border.width: 1.5
                border.color: root.tint
                visible: root.status === "running"
                opacity: 0
                scale: 1

                SequentialAnimation {
                    running: root.status === "running"
                    loops: Animation.Infinite
                    ParallelAnimation {
                        NumberAnimation { target: pulse; property: "scale"; from: 1.0; to: 2.6; duration: 1100; easing.type: Easing.OutQuad }
                        NumberAnimation { target: pulse; property: "opacity"; from: 0.8; to: 0.0; duration: 1100; easing.type: Easing.OutQuad }
                    }
                }
            }
        }

        Text {
            text: root.label.length > 0 ? root.label : theme.statusText(root.status)
            color: root.tint
            font.pixelSize: 11
            font.weight: Font.DemiBold
            Behavior on color { ColorAnimation { duration: theme.durFast } }
        }
    }
}
