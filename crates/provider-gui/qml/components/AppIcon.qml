import QtQuick
import QtQuick.Effects

// SVG-иконка из qrc:/qt/qml/ProviderTui/assets/icons/<source>.svg, тонируется colorization.
Item {
    id: root
    property string source: ""
    property color color: theme.text
    property int size: 18
    implicitWidth: size
    implicitHeight: size

    Image {
        id: img
        anchors.fill: parent
        source: root.source.length > 0
            ? "qrc:/qt/qml/ProviderTui/assets/icons/" + root.source + ".svg"
            : ""
        sourceSize.width: Math.max(1, Math.ceil(root.width * 2))
        sourceSize.height: Math.max(1, Math.ceil(root.height * 2))
        fillMode: Image.PreserveAspectFit
        smooth: true
        cache: true
        visible: false
    }

    MultiEffect {
        anchors.fill: img
        source: img
        visible: img.status === Image.Ready
        colorization: 1.0
        colorizationColor: root.color
    }
}
