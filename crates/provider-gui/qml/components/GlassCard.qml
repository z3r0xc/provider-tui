import QtQuick
import QtQuick.Effects

Item {
    id: root
    property color cardColor: theme.surface
    property color borderColor: theme.border
    property real radius: theme.radiusLg
    property real shadowOpacity: 0.55
    default property alias content: contentItem.data

    // Inset so the drop shadow stays inside the item bounds.
    readonly property int shadowPad: 8

    Rectangle {
        id: bg
        anchors.fill: parent
        anchors.margins: root.shadowPad
        radius: root.radius
        color: root.cardColor
        border.width: 1
        border.color: root.borderColor
        visible: false
        Behavior on color { ColorAnimation { duration: theme.durFast } }
        Behavior on border.color { ColorAnimation { duration: theme.durFast } }
    }

    MultiEffect {
        source: bg
        anchors.fill: bg
        shadowEnabled: true
        shadowColor: "#000000"
        shadowBlur: 0.55
        shadowVerticalOffset: 3
        shadowOpacity: root.shadowOpacity
        autoPaddingEnabled: false
    }

    Item {
        id: contentItem
        anchors.fill: bg
    }
}
