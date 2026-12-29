import QtQuick
import QtQuick.Controls.Basic
import QtQuick.Layouts

// Карточка столбчатой диаграммы: ступенчатые столбцы, ось Y, рост со стаггером, тултип.
GlassCard {
    id: root
    property string title: ""
    property string unit: ""
    property string emptyText: "Нет данных"
    property var items: []           // [{ label, value }]
    property color barColor: theme.cream
    property int decimals: 1
    property var modes: []           // например ["TPS", "TTFT"] — сегментный переключатель
    property int modeIndex: 0
    signal modeSelected(int index)

    readonly property real maxRaw: {
        var m = 0
        for (var i = 0; i < items.length; i++)
            m = Math.max(m, items[i].value)
        return m > 0 ? m : 1
    }
    readonly property real tickStep: {
        var raw = maxRaw / 6
        var exp = Math.pow(10, Math.floor(Math.log(raw) / Math.LN10))
        var f = raw / exp
        return (f <= 1 ? 1 : f <= 2 ? 2 : f <= 5 ? 5 : 10) * exp
    }
    readonly property real maxValue: Math.max(tickStep, Math.ceil(maxRaw / tickStep) * tickStep)
    readonly property int tickCount: Math.max(1, Math.round(maxValue / tickStep))

    implicitHeight: 170

    function axisText(v) {
        return maxValue >= 10 ? String(Math.round(v)) : Number(v).toFixed(1)
    }

    ColumnLayout {
        anchors.fill: parent
        anchors.leftMargin: 14
        anchors.rightMargin: 14
        anchors.topMargin: 10
        anchors.bottomMargin: 10
        spacing: 4

        RowLayout {
            Layout.fillWidth: true
            spacing: 8

            Text {
                text: root.title
                color: theme.cream
                font.family: theme.fontUi
                font.pixelSize: 14
                font.weight: Font.DemiBold
                elide: Text.ElideRight
                Layout.fillWidth: true
            }

            // Сегментный переключатель режима
            Item {
                visible: root.modes.length > 0
                implicitWidth: segRow.implicitWidth + 2
                implicitHeight: 24

                Rectangle {
                    anchors.fill: parent
                    color: theme.surfaceHi
                    border.width: 1
                    border.color: theme.borderSoft
                }

                Row {
                    id: segRow
                    x: 1
                    y: 1
                    spacing: 0

                    Repeater {
                        model: root.modes
                        Rectangle {
                            required property var modelData
                            required property int index

                            width: segLabel.implicitWidth + 20
                            height: 22
                            color: index === root.modeIndex ? theme.surfaceRose : "transparent"

                            Behavior on color { ColorAnimation { duration: theme.durFast } }

                            Text {
                                id: segLabel
                                anchors.centerIn: parent
                                text: modelData
                                color: index === root.modeIndex ? theme.cream : theme.muted
                                font.family: theme.fontBody
                                font.pixelSize: 10
                                font.weight: Font.DemiBold
                            }

                            HoverHandler { id: segHover }
                            TapHandler { onTapped: root.modeSelected(index) }
                        }
                    }
                }
            }

            Text {
                text: root.items.length > 0 ? (root.items.length + " мод.") : ""
                color: theme.muted
                font.family: theme.fontBody
                font.pixelSize: 10
            }
        }

        Item {
            id: plot
            Layout.fillWidth: true
            Layout.fillHeight: true

            readonly property real padTop: 14
            readonly property real padBottom: 22
            readonly property real axisW: 30
            readonly property real plotH: Math.max(10, height - padTop - padBottom)

            Text {
                anchors.centerIn: parent
                visible: root.items.length === 0
                text: root.emptyText
                color: theme.muted
                font.family: theme.fontBody
                font.pixelSize: 11
            }

            Rectangle {
                visible: root.items.length > 0
                x: plot.axisW
                width: Math.max(0, plot.width - plot.axisW)
                y: plot.padTop + plot.plotH
                height: 1
                color: theme.borderSoft
            }

            Repeater {
                model: root.items.length > 0 ? root.tickCount + 1 : 0
                Rectangle {
                    required property int index
                    x: plot.axisW
                    width: Math.max(0, plot.width - plot.axisW)
                    y: plot.padTop + plot.plotH * index / root.tickCount
                    height: 1
                    color: theme.borderSoft
                    opacity: index === root.tickCount ? 0.9 : 0.45
                }
            }

            Repeater {
                model: root.items.length > 0 ? root.tickCount + 1 : 0
                Text {
                    required property int index
                    x: 0
                    width: plot.axisW - 6
                    y: Math.max(0, Math.min(plot.height - height, plot.padTop + plot.plotH * index / root.tickCount - height / 2))
                    horizontalAlignment: Text.AlignRight
                    text: root.axisText(root.maxValue * (1 - index / root.tickCount))
                    color: theme.muted
                    font.family: theme.fontMono
                    font.pixelSize: 9
                }
            }

            Flickable {
                id: flick
                visible: root.items.length > 0
                x: plot.axisW + 6
                width: Math.max(0, plot.width - plot.axisW - 6)
                height: plot.height
                clip: true
                contentWidth: Math.max(width, barsRow.implicitWidth)
                contentHeight: height
                flickableDirection: Flickable.HorizontalFlick
                boundsBehavior: Flickable.StopAtBounds

                ScrollBar.horizontal: ScrollBar {
                    id: hbar
                    policy: flick.contentWidth > flick.width ? ScrollBar.AsNeeded : ScrollBar.AlwaysOff
                    contentItem: Rectangle {
                        implicitHeight: 5
                        color: theme.borderStrong
                        visible: hbar.size < 1.0
                    }
                }

                Row {
                    id: barsRow
                    height: flick.height
                    spacing: 8

                    Repeater {
                        model: root.items

                        Item {
                            id: barItem
                            required property var modelData
                            required property int index

                            readonly property real slotWidth: Math.max(46, Math.min(74, (flick.width - 8 * Math.max(0, root.items.length - 1)) / Math.max(1, root.items.length)))
                            readonly property real barH: Math.max(2, (Math.max(0, modelData.value) / root.maxValue) * plot.plotH * grow)
                            readonly property bool isMax: modelData.value > 0 && modelData.value >= root.maxRaw
                            property real grow: 0
                            property bool hovered: hover.hovered

                            width: slotWidth
                            height: barsRow.height

                            Timer {
                                interval: barItem.index * 15
                                running: true
                                onTriggered: growAnim.start()
                            }

                            NumberAnimation {
                                id: growAnim
                                target: barItem
                                property: "grow"
                                from: 0
                                to: 1
                                duration: 350
                                easing.type: Easing.OutCubic
                            }

                            Text {
                                x: 0
                                width: parent.width
                                y: Math.max(0, plot.padTop + plot.plotH - barItem.barH - 13)
                                text: Number(barItem.modelData.value).toFixed(root.decimals)
                                color: barItem.hovered ? theme.cream : theme.textSoft
                                font.family: theme.fontMono
                                font.pixelSize: 9
                                horizontalAlignment: Text.AlignHCenter
                                elide: Text.ElideRight
                            }

                            PixelRect {
                                x: Math.round((parent.width - width) / 2)
                                y: plot.padTop + plot.plotH - barItem.barH
                                width: Math.min(38, parent.width - 10)
                                height: barItem.barH
                                fillColor: barItem.hovered ? theme.roseBright
                                    : (barItem.isMax ? theme.rose : root.barColor)
                                strokeWidth: 0
                                cut: 4
                                step: 2
                                opacity: barItem.isMax || barItem.hovered ? 1.0 : 0.8
                                Behavior on fillColor { ColorAnimation { duration: theme.durFast } }
                            }

                            // Тултип при наведении
                            PixelRect {
                                visible: barItem.hovered
                                z: 20
                                anchors.horizontalCenter: parent.horizontalCenter
                                y: Math.max(0, plot.padTop + plot.plotH - barItem.barH - 38)
                                width: tipText.implicitWidth + 14
                                height: 20
                                fillColor: theme.surface
                                strokeColor: theme.rose
                                strokeWidth: 1
                                cut: 4
                                step: 2

                                Text {
                                    id: tipText
                                    anchors.centerIn: parent
                                    text: barItem.modelData.label + " · " + Number(barItem.modelData.value).toFixed(root.decimals) + root.unit
                                    color: theme.cream
                                    font.family: theme.fontMono
                                    font.pixelSize: 9
                                }
                            }

                            Text {
                                x: 2
                                width: parent.width - 4
                                y: plot.padTop + plot.plotH + 5
                                text: barItem.modelData.label
                                color: barItem.hovered ? theme.text : theme.muted
                                font.family: theme.fontBody
                                font.pixelSize: 10
                                horizontalAlignment: Text.AlignHCenter
                                elide: Text.ElideMiddle
                            }

                            HoverHandler { id: hover }
                        }
                    }
                }
            }
        }
    }
}
