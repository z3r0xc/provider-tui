import QtQuick
import QtQuick.Controls.Basic
import QtQuick.Layouts

GlassCard {
    id: root
    property string title: ""
    property string unit: ""
    property string emptyText: "Нет данных"
    property var items: []           // [{ label, value }]
    property color barColor: theme.accent
    property int decimals: 1

    readonly property real maxValue: {
        var m = 0
        for (var i = 0; i < items.length; i++)
            m = Math.max(m, items[i].value)
        return m > 0 ? m : 1
    }

    implicitHeight: 170

    ColumnLayout {
        anchors.fill: parent
        anchors.leftMargin: 14
        anchors.rightMargin: 14
        anchors.topMargin: 11
        anchors.bottomMargin: 10
        spacing: 6

        RowLayout {
            Layout.fillWidth: true
            spacing: 8
            Text {
                text: root.title
                color: theme.text
                font.pixelSize: 13
                font.weight: Font.DemiBold
                wrapMode: Text.WordWrap
                maximumLineCount: 2
                elide: Text.ElideRight
                Layout.fillWidth: true
            }
            Text {
                text: root.items.length > 0 ? (root.items.length + " мод.") : ""
                color: theme.textDim
                font.pixelSize: 11
                Layout.alignment: Qt.AlignTop
            }
        }

        Item {
            Layout.fillWidth: true
            Layout.fillHeight: true

            Text {
                anchors.centerIn: parent
                visible: root.items.length === 0
                text: root.emptyText
                color: theme.textDim
                font.pixelSize: 12
            }

            Flickable {
                id: flick
                anchors.fill: parent
                visible: root.items.length > 0
                contentWidth: Math.max(width, row.implicitWidth)
                contentHeight: height
                clip: true
                flickableDirection: Flickable.HorizontalFlick
                boundsBehavior: Flickable.StopAtBounds
                ScrollBar.horizontal: ScrollBar {
                    policy: flick.contentWidth > flick.width ? ScrollBar.AsNeeded : ScrollBar.AlwaysOff
                    contentItem: Rectangle {
                        implicitHeight: 6
                        radius: 3
                        color: theme.borderStrong
                    }
                }

                Row {
                    id: row
                    height: flick.height
                    spacing: 12

                    Repeater {
                        model: root.items
                        Item {
                            id: barItem
                            required property var modelData
                            required property int index

                            readonly property real avail: Math.max(40, (flick.width - 12 * Math.max(0, root.items.length - 1)) / Math.max(1, root.items.length))
                            readonly property real barHeight: Math.max(2, (modelData.value / root.maxValue) * Math.max(10, height - 24 - 26))
                            property bool hovered: hover.hovered

                            width: Math.max(38, Math.min(78, avail))
                            height: row.height

                            Rectangle {
                                id: bar
                                anchors.left: parent.left
                                anchors.right: parent.right
                                anchors.bottom: parent.bottom
                                anchors.bottomMargin: 24
                                height: barItem.barHeight
                                radius: 4
                                color: barItem.hovered ? Qt.lighter(root.barColor, 1.25) : root.barColor
                                opacity: 0.9

                                Behavior on height { NumberAnimation { duration: theme.durSlow; easing.type: theme.easeOut } }
                                Behavior on color { ColorAnimation { duration: theme.durFast } }

                                HoverHandler { id: hover }

                                Rectangle {
                                    visible: barItem.hovered
                                    anchors.horizontalCenter: parent.horizontalCenter
                                    anchors.bottom: parent.top
                                    anchors.bottomMargin: 3
                                    width: tip.implicitWidth + 12
                                    height: 22
                                    radius: 6
                                    color: theme.surfaceHigh
                                    border.width: 1
                                    border.color: theme.borderStrong
                                    z: 10

                                    Text {
                                        id: tip
                                        anchors.centerIn: parent
                                        text: Number(barItem.modelData.value).toFixed(root.decimals) + root.unit
                                        color: theme.text
                                        font.pixelSize: 11
                                    }
                                }
                            }

                            Text {
                                anchors.left: parent.left
                                anchors.right: parent.right
                                anchors.bottom: parent.bottom
                                anchors.bottomMargin: 4
                                text: barItem.modelData.label
                                color: barItem.hovered ? theme.text : theme.textMuted
                                font.pixelSize: 10
                                horizontalAlignment: Text.AlignHCenter
                                elide: Text.ElideMiddle
                                Behavior on color { ColorAnimation { duration: theme.durFast } }
                            }
                        }
                    }
                }
            }
        }
    }
}
