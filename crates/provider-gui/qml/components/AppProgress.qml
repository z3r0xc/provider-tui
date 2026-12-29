import QtQuick

Item {
    id: root
    property real value: 0          // 0..1
    property bool indeterminate: false
    property color fillColor: theme.accent

    implicitHeight: 10

    Rectangle {
        id: track
        anchors.fill: parent
        radius: height / 2
        color: theme.surfaceHigh
        border.width: 1
        border.color: theme.border
        clip: true

        Rectangle {
            id: fill
            visible: !root.indeterminate
            anchors.left: parent.left
            anchors.top: parent.top
            anchors.bottom: parent.bottom
            anchors.margins: 1
            width: Math.max(0, Math.min(1, Math.max(0, root.value)) * (track.width - 2))
            radius: height / 2
            color: root.fillColor
            Behavior on width { NumberAnimation { duration: 320; easing.type: Easing.OutCubic } }
        }

        Rectangle {
            id: shimmer
            visible: root.indeterminate
            height: track.height - 2
            width: track.width * 0.3
            y: 1
            radius: height / 2
            color: root.fillColor
            opacity: 0.85

            SequentialAnimation {
                running: root.indeterminate
                loops: Animation.Infinite
                NumberAnimation {
                    target: shimmer
                    property: "x"
                    from: -shimmer.width
                    to: track.width
                    duration: 1300
                    easing.type: Easing.InOutSine
                }
            }
        }
    }
}
