import QtQuick

Item {
    id: root
    property real value: 0          // 0..1
    property bool indeterminate: false
    property color fillColor: theme.rose

    implicitHeight: 12

    PixelRect {
        anchors.fill: parent
        fillColor: theme.surfaceHi
        strokeColor: theme.borderSoft
        strokeWidth: 1
        cut: 6
        step: 3
    }

    PixelRect {
        id: fill
        visible: !root.indeterminate
        x: 1
        y: 1
        height: Math.max(0, parent.height - 2)
        width: Math.max(0, Math.min(1, Math.max(0, root.value)) * Math.max(0, parent.width - 2))
        fillColor: root.fillColor
        strokeWidth: 0
        cut: 5
        step: 3
        Behavior on width { NumberAnimation { duration: 200; easing.type: Easing.OutCubic } }
        Behavior on fillColor { ColorAnimation { duration: theme.durFast } }
    }

    Item {
        id: shimmerClip
        visible: root.indeterminate
        anchors.fill: parent
        anchors.margins: 1
        clip: true

        Rectangle {
            id: shimmer
            width: Math.max(24, shimmerClip.width * 0.32)
            height: shimmerClip.height
            color: root.fillColor
            opacity: 0.9

            SequentialAnimation {
                running: root.indeterminate
                loops: Animation.Infinite
                NumberAnimation {
                    target: shimmer
                    property: "x"
                    from: -shimmer.width
                    to: shimmerClip.width
                    duration: 1300
                    easing.type: Easing.InOutSine
                }
            }
        }
    }
}
