import QtQuick
import QtQuick.Controls.Basic

TextField {
    id: control
    property bool invalid: false

    implicitHeight: 34
    leftPadding: 10
    rightPadding: 10
    color: theme.text
    placeholderTextColor: theme.dim
    selectionColor: theme.roseDim
    selectedTextColor: theme.text
    font.family: theme.fontBody
    font.pixelSize: 13
    selectByMouse: true
    hoverEnabled: true
    verticalAlignment: TextInput.AlignVCenter

    background: PixelRect {
        anchors.fill: parent
        fillColor: control.invalid ? theme.alpha(theme.error, 0.08) : theme.surfaceHi
        strokeColor: control.invalid ? theme.error
            : control.activeFocus ? theme.rose
            : control.hovered ? theme.border
            : theme.borderSoft
        strokeWidth: 1
        cut: 6
        step: 3
        Behavior on strokeColor { ColorAnimation { duration: theme.durFast } }
        Behavior on fillColor { ColorAnimation { duration: theme.durFast } }
    }
}
