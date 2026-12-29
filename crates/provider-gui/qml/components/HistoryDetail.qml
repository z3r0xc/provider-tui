import QtQuick
import QtQuick.Controls.Basic
import QtQuick.Layouts

ColumnLayout {
    id: root
    property var record: null
    property string selectedKey: ""

    readonly property var rec: record || ({})
    readonly property var results: rec.results || []
    readonly property var options: rec.options || ({})

    readonly property var tpsItems: buildChart("tps")
    readonly property var ttftItems: buildChart("ttft")
    readonly property real maxTps: {
        var m = 1
        for (var i = 0; i < results.length; i++)
            if (results[i].tps > m)
                m = results[i].tps
        return m
    }
    readonly property var selectedResult: {
        if (selectedKey.length === 0)
            return null
        for (var i = 0; i < results.length; i++) {
            if (rowKey(results[i]) === selectedKey)
                return results[i]
        }
        return null
    }
    readonly property string filtersText: (options.filters && options.filters.length > 0) ? options.filters.join(", ") : "все модели"

    function buildChart(kind) {
        var out = []
        for (var i = 0; i < results.length; i++) {
            var r = results[i]
            if (r.status === "done" && (kind === "tps" ? r.tps > 0 : r.ttftMs >= 0))
                out.push({ label: r.model, value: kind === "tps" ? r.tps : r.ttftMs })
        }
        return out
    }

    function rowKey(r) {
        return (r.provider || "") + "\u0000" + (r.model || "")
    }

    function showHeaderFor(index) {
        return index === 0 || results[index - 1].provider !== results[index].provider
    }

    spacing: 12

    // Run options
    GlassCard {
        Layout.fillWidth: true
        implicitHeight: optCol.implicitHeight + 38

        ColumnLayout {
            id: optCol
            anchors.fill: parent
            anchors.margins: 11
            spacing: 6

            Text {
                text: "Параметры запуска"
                color: theme.textMuted
                font.pixelSize: 11
                font.weight: Font.DemiBold
            }

            Text {
                text: root.options.prompt || "—"
                color: theme.text
                font.pixelSize: 12
                wrapMode: Text.WordWrap
                maximumLineCount: 2
                elide: Text.ElideRight
                Layout.fillWidth: true
            }

            RowLayout {
                Layout.fillWidth: true
                spacing: 14

                Text {
                    text: "max tokens: " + (root.options.maxTokens || 0)
                    color: theme.textDim
                    font.pixelSize: 11
                }
                Text {
                    text: "параллельно: " + (root.options.concurrency || 0)
                    color: theme.textDim
                    font.pixelSize: 11
                }
                Text {
                    text: "таймаут: " + (root.options.timeoutSecs || 0) + " с"
                    color: theme.textDim
                    font.pixelSize: 11
                }
                Text {
                    text: "фильтры: " + root.filtersText
                    color: theme.textDim
                    font.pixelSize: 11
                    elide: Text.ElideRight
                    Layout.fillWidth: true
                }
            }
        }
    }

    RowLayout {
        Layout.fillWidth: true
        spacing: 8
        Text {
            text: "Результаты"
            color: theme.text
            font.pixelSize: 14
            font.weight: Font.DemiBold
        }
        Text {
            text: root.results.length + " мод."
            color: theme.textDim
            font.pixelSize: 12
        }
        Text {
            visible: root.selectedResult !== null
            text: "нажмите на строку ещё раз, чтобы скрыть детали"
            color: theme.textDim
            font.pixelSize: 11
            horizontalAlignment: Text.AlignRight
            elide: Text.ElideRight
            Layout.fillWidth: true
        }
    }

    ListView {
        id: resultsList
        Layout.fillWidth: true
        Layout.fillHeight: true
        Layout.minimumHeight: 90
        clip: true
        spacing: 6
        bottomMargin: 4
        boundsBehavior: Flickable.StopAtBounds
        model: root.results
        ScrollBar.vertical: ScrollBar {
            id: detailScroll
            policy: ScrollBar.AsNeeded
            contentItem: Rectangle {
                implicitWidth: 6
                radius: 3
                color: theme.borderStrong
                visible: detailScroll.size < 1.0
            }
        }

        delegate: Item {
            id: delegateItem
            required property var modelData
            required property int index

            readonly property bool showHeader: root.showHeaderFor(index)
            readonly property string key: root.rowKey(modelData)

            width: ListView.view.width
            height: col.implicitHeight

            Column {
                id: col
                width: parent.width
                spacing: 6

                Item {
                    width: parent.width
                    height: delegateItem.showHeader ? providerLabel.implicitHeight + 8 : 0
                    visible: delegateItem.showHeader

                    RowLayout {
                        id: providerLabel
                        anchors.left: parent.left
                        anchors.right: parent.right
                        anchors.bottom: parent.bottom
                        spacing: 8

                        Rectangle {
                            Layout.preferredWidth: 6
                            Layout.preferredHeight: 6
                            radius: 3
                            color: theme.accent
                        }
                        Text {
                            text: delegateItem.modelData.provider || "—"
                            color: theme.textMuted
                            font.pixelSize: 12
                            font.weight: Font.DemiBold
                            Layout.fillWidth: true
                            elide: Text.ElideRight
                        }
                    }
                }

                ModelRow {
                    width: parent.width
                    result: delegateItem.modelData
                    maxTps: root.maxTps
                    selected: root.selectedKey === delegateItem.key
                    onActivated: root.selectedKey = root.selectedKey === delegateItem.key ? "" : delegateItem.key
                }
            }
        }
    }

    ResultDetail {
        Layout.fillWidth: true
        Layout.preferredHeight: Math.min(190, implicitHeight)
        result: root.selectedResult
    }

    RowLayout {
        Layout.fillWidth: true
        Layout.preferredHeight: 156
        Layout.fillHeight: false
        spacing: 12

        BarChart {
            Layout.fillWidth: true
            Layout.fillHeight: true
            title: "Скорость (TPS)"
            unit: " tok/s"
            decimals: 1
            items: root.tpsItems
            emptyText: "Нет данных TPS"
        }

        BarChart {
            Layout.fillWidth: true
            Layout.fillHeight: true
            title: "Время до первого токена"
            unit: " мс"
            decimals: 0
            items: root.ttftItems
            barColor: theme.running
            emptyText: "Нет данных TTFT"
        }
    }
}
