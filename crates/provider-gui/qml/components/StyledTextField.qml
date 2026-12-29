import QtQuick
import QtQuick.Controls.Basic

TextField {
    id: control
    property bool invalid: false

    implicitHeight: 38
    leftPadding: 12
    rightPadding: 12
    color: theme.text
    selectionColor: theme.accent
    selectedTextColor: "#ffffff"
    font.pixelSize: 13
    selectByMouse: true
    hoverEnabled: true

    background: Rectangle {
        radius: theme.radiusSm + 2
        color: control.invalid ? Qt.rgba(theme.error.r, theme.error.g, theme.error.b, 0.08) : theme.surfaceAlt
        border.width: 1
        border.color: control.invalid ? theme.error
            : control.activeFocus ? theme.accent
            : control.hovered ? theme.borderStrong
            : theme.border
        Behavior on border.color { ColorAnimation { duration: theme.durFast } }
        Behavior on color { ColorAnimation { duration: theme.durFast } }
    }
}
