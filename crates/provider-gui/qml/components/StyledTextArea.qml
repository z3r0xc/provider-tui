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
        radius: 3
        color: theme.borderStrong
    }

    TextArea {
        id: area
        color: theme.text
        placeholderTextColor: theme.textDim
        selectionColor: theme.accent
        selectedTextColor: "#ffffff"
        font.pixelSize: 13
        wrapMode: TextEdit.Wrap
        selectByMouse: true
        leftPadding: 12
        rightPadding: 12
        topPadding: 10
        bottomPadding: 10

        background: Rectangle {
            radius: theme.radiusSm + 2
            color: root.invalid ? Qt.rgba(theme.error.r, theme.error.g, theme.error.b, 0.08) : theme.surfaceAlt
            border.width: 1
            border.color: root.invalid ? theme.error : area.activeFocus ? theme.accent : theme.border
            Behavior on border.color { ColorAnimation { duration: theme.durFast } }
            Behavior on color { ColorAnimation { duration: theme.durFast } }
        }
    }
}
