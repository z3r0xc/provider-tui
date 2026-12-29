import QtQuick
import QtQuick.Controls.Basic

Button {
    id: control
    // primary | secondary | ghost | danger
    property string variant: "secondary"
    property bool small: false

    implicitHeight: small ? 30 : 38
    implicitWidth: Math.max(small ? 72 : 100, contentLabel.implicitWidth + (small ? 24 : 34))
    font.pixelSize: small ? 12 : 13
    font.weight: Font.DemiBold
    hoverEnabled: true
    focusPolicy: Qt.StrongFocus
    opacity: enabled ? 1.0 : 0.45
    scale: down ? 0.96 : (hovered && enabled ? 1.02 : 1.0)

    Behavior on scale { NumberAnimation { duration: theme.durFast; easing.type: theme.easeOut } }
    Behavior on opacity { NumberAnimation { duration: theme.durFast } }

    function baseColor() {
        if (variant === "primary")
            return theme.accent
        if (variant === "danger")
            return "#5a2330"
        if (variant === "ghost")
            return "transparent"
        return theme.surfaceHigh
    }
    function hoverColor() {
        if (variant === "primary")
            return theme.accentHover
        if (variant === "danger")
            return "#7a2c3c"
        if (variant === "ghost")
            return Qt.rgba(1, 1, 1, 0.06)
        return theme.border
    }
    function pressColor() {
        if (variant === "primary")
            return theme.accentPress
        if (variant === "danger")
            return "#481c27"
        return theme.surfaceAlt
    }
    function textColor() {
        if (variant === "primary")
            return "#ffffff"
        if (variant === "danger")
            return "#ffdada"
        if (variant === "ghost")
            return hovered ? theme.text : theme.textMuted
        return theme.text
    }

    contentItem: Text {
        id: contentLabel
        text: control.text
        color: control.textColor()
        font: control.font
        horizontalAlignment: Text.AlignHCenter
        verticalAlignment: Text.AlignVCenter
        elide: Text.ElideRight
        Behavior on color { ColorAnimation { duration: theme.durFast } }
    }

    background: Rectangle {
        radius: theme.radiusSm + 2
        color: control.down ? control.pressColor() : (control.hovered ? control.hoverColor() : control.baseColor())
        border.width: control.variant === "secondary" || control.variant === "danger" ? 1 : 0
        border.color: control.variant === "danger" ? "#a3404f" : control.visualFocus ? theme.accent : theme.borderStrong
        Behavior on color { ColorAnimation { duration: theme.durFast } }
        Behavior on border.color { ColorAnimation { duration: theme.durFast } }
    }
}
