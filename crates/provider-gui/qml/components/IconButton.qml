import QtQuick
import QtQuick.Controls.Basic

// Маленькая кнопка-иконка (pencil, trash-2, x, eye).
Button {
    id: control
    property string iconSource: ""
    property int iconSize: 16
    property color iconColor: theme.textSoft
    property string variant: "ghost"   // ghost | danger

    implicitWidth: 30
    implicitHeight: 30
    hoverEnabled: true
    focusPolicy: Qt.StrongFocus
    scale: down ? 0.94 : 1.0
    Behavior on scale { NumberAnimation { duration: 90; easing.type: theme.easeOut } }

    background: PixelRect {
        anchors.fill: parent
        fillColor: control.down ? theme.surface : control.hovered ? theme.surfaceHigh : "transparent"
        strokeColor: control.hovered
            ? (control.variant === "danger" ? theme.alpha(theme.error, 0.6) : theme.border)
            : "transparent"
        strokeWidth: 1
        cut: 5
        step: 2
        Behavior on fillColor { ColorAnimation { duration: theme.durFast } }
        Behavior on strokeColor { ColorAnimation { duration: theme.durFast } }
    }

    contentItem: Item {
        AppIcon {
            anchors.centerIn: parent
            source: control.iconSource
            size: control.iconSize
            color: control.variant === "danger" ? theme.error : control.iconColor
        }
    }
}
