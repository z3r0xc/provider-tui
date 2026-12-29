import QtQuick

// Ступенчатая карточка (surface + hairline border). Контент кладётся во внутренний Item.
Item {
    id: root
    property color cardColor: theme.surface
    property color borderColor: theme.border
    property real cut: 8
    property real step: 4
    default property alias content: contentItem.data

    Behavior on cardColor { ColorAnimation { duration: theme.durFast } }
    Behavior on borderColor { ColorAnimation { duration: theme.durFast } }

    PixelRect {
        id: bg
        anchors.fill: parent
        fillColor: root.cardColor
        strokeColor: root.borderColor
        strokeWidth: 1
        cut: root.cut
        step: root.step
    }

    Item {
        id: contentItem
        anchors.fill: parent
    }
}
