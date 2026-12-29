import QtQuick
import QtQuick.Controls.Basic

// Kнопка в стиле референсов: stepped-углы, cream primary / ghost / danger.
Button {
    id: control
    // primary | secondary | ghost | danger
    property string variant: "secondary"
    property bool small: false
    property string iconSource: ""
    property int iconSize: small ? 13 : 15

    readonly property color labelColor: variant === "primary" ? theme.creamInk
        : variant === "danger" ? theme.error
        : variant === "ghost" ? theme.textSoft
        : theme.text

    function bgColor() {
        if (variant === "primary")
            return down ? theme.textSoft : hovered ? "#ffffff" : theme.cream
        if (variant === "danger")
            return down ? theme.errorBg : hovered ? theme.alpha(theme.error, 0.14) : "transparent"
        if (variant === "ghost")
            return down ? Qt.rgba(1, 1, 1, 0.10) : hovered ? Qt.rgba(1, 1, 1, 0.05) : "transparent"
        return down ? theme.surface : hovered ? theme.surfaceHigh : theme.surfaceHi
    }

    function borderColor() {
        if (variant === "primary")
            return "transparent"
        if (variant === "danger")
            return theme.alpha(theme.error, 0.7)
        if (variant === "ghost")
            return hovered ? theme.borderStrong : theme.border
        return hovered ? theme.borderStrong : theme.border
    }

    implicitHeight: small ? 28 : 34
    implicitWidth: Math.max(small ? 64 : 88, contentRow.implicitWidth + (small ? 22 : 28))
    font.family: theme.fontBody
    font.pixelSize: small ? 12 : 13
    font.weight: Font.DemiBold
    hoverEnabled: true
    focusPolicy: Qt.StrongFocus
    opacity: enabled ? 1.0 : 0.4
    scale: down ? 0.97 : 1.0

    Behavior on scale { NumberAnimation { duration: 90; easing.type: theme.easeOut } }
    Behavior on opacity { NumberAnimation { duration: theme.durFast } }

    contentItem: Item {
        implicitWidth: contentRow.implicitWidth
        implicitHeight: contentRow.implicitHeight

        Row {
            id: contentRow
            anchors.centerIn: parent
            spacing: 7

            AppIcon {
                visible: control.iconSource.length > 0
                width: control.iconSize
                height: control.iconSize
                source: control.iconSource
                color: control.labelColor
                anchors.verticalCenter: parent.verticalCenter
            }

            Text {
                id: label
                text: control.text
                color: control.labelColor
                font: control.font
                anchors.verticalCenter: parent.verticalCenter
            }
        }
    }

    background: PixelRect {
        anchors.fill: parent
        fillColor: control.bgColor()
        strokeColor: control.borderColor()
        strokeWidth: 1
        cut: control.small ? 6 : 8
        step: control.small ? 3 : 4
        Behavior on fillColor { ColorAnimation { duration: theme.durFast } }
        Behavior on strokeColor { ColorAnimation { duration: theme.durFast } }
    }
}
