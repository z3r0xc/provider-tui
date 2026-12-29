import QtQuick
import QtQuick.Controls.Basic

ScrollView {
    id: root
    property alias text: area.text
    property alias placeholderText: area.placeholderText
    property alias readOnly: area.readOnly
    property alias selectByMouse: area.selectByMouse
    property alias textArea: area
    property bool invalid: false

    implicitHeight: 88
    clip: true
    ScrollBar.horizontal.policy: ScrollBar.AlwaysOff
    ScrollBar.vertical.policy: area.contentHeight > area.height ? ScrollBar.AsNeeded : ScrollBar.AlwaysOff
    ScrollBar.vertical.contentItem: Rectangle {
        implicitWidth: 6
        color: theme.borderStrong
    }

    TextArea {
        id: area
        color: theme.text
        placeholderTextColor: theme.dim
        selectionColor: theme.roseDim
        selectedTextColor: theme.text
        font.family: theme.fontBody
        font.pixelSize: 13
        wrapMode: TextEdit.Wrap
        selectByMouse: true
        leftPadding: 10
        rightPadding: 10
        topPadding: 8
        bottomPadding: 8

        background: PixelRect {
            anchors.fill: parent
            fillColor: root.invalid ? theme.alpha(theme.error, 0.08) : theme.surfaceHi
            strokeColor: root.invalid ? theme.error : area.activeFocus ? theme.rose : theme.borderSoft
            strokeWidth: 1
            cut: 6
            step: 3
            Behavior on strokeColor { ColorAnimation { duration: theme.durFast } }
        }
    }
}
