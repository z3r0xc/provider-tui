import QtQuick
import QtQuick.Layouts

ColumnLayout {
    id: root
    property var record: null
    property string chartMode: "tps"   // tps | ttft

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
    readonly property string filtersText: (options.filters && options.filters.length > 0) ? options.filters.join(", ") : "все модели"
    readonly property var optionChips: [
        "max tokens: " + (options.maxTokens || 0),
        "параллельно: " + (options.concurrency || 0),
        "таймаут: " + (options.timeoutSecs || 0) + " с",
        "фильтры: " + filtersText
    ]

    function buildChart(kind) {
        var out = []
        for (var i = 0; i < results.length; i++) {
            var r = results[i]
            if (r.status === "done" && (kind === "tps" ? r.tps > 0 : r.ttftMs >= 0))
                out.push({ label: r.model, value: kind === "tps" ? r.tps : r.ttftMs })
        }
        return out
    }

    spacing: 10

    // Параметры запуска
    GlassCard {
        Layout.fillWidth: true
        implicitHeight: optCol.implicitHeight + 28

        ColumnLayout {
            id: optCol
            anchors.fill: parent
            anchors.margins: 14
            spacing: 6

            Text {
                text: "Параметры запуска"
                color: theme.muted
                font.family: theme.fontBody
                font.pixelSize: 10
                font.weight: Font.DemiBold
                font.letterSpacing: 0.8
            }

            Text {
                text: root.options.prompt || "—"
                color: theme.cream
                font.family: theme.fontBody
                font.pixelSize: 12
                wrapMode: Text.WordWrap
                maximumLineCount: 2
                elide: Text.ElideRight
                Layout.fillWidth: true
            }

            Flow {
                Layout.fillWidth: true
                Layout.preferredHeight: implicitHeight
                spacing: 6

                Repeater {
                    model: root.optionChips

                    PixelRect {
                        required property var modelData
                        width: Math.min(280, String(modelData).length * 6 + 18)
                        height: 22
                        fillColor: theme.surfaceHi
                        strokeColor: theme.borderSoft
                        strokeWidth: 1
                        cut: 4
                        step: 2

                        Text {
                            anchors.fill: parent
                            anchors.leftMargin: 8
                            anchors.rightMargin: 8
                            verticalAlignment: Text.AlignVCenter
                            text: modelData
                            color: theme.textSoft
                            font.family: theme.fontMono
                            font.pixelSize: 10
                            elide: Text.ElideMiddle
                        }
                    }
                }
            }
        }
    }

    RowLayout {
        Layout.fillWidth: true
        spacing: 8

        Text {
            text: "Результаты"
            color: theme.cream
            font.family: theme.fontUi
            font.pixelSize: 14
            font.weight: Font.DemiBold
        }
        Text {
            text: root.results.length + " мод."
            color: theme.muted
            font.family: theme.fontBody
            font.pixelSize: 11
        }
        Item { Layout.fillWidth: true }
    }

    ResultsTable {
        Layout.fillWidth: true
        Layout.fillHeight: true
        Layout.minimumHeight: 100
        results: root.results
        maxTps: root.maxTps
        emptyTitle: "Нет результатов"
        emptyText: "В этом запуске нет сохранённых результатов."
    }

    BarChart {
        Layout.fillWidth: true
        Layout.preferredHeight: 160
        title: root.chartMode === "tps" ? "TPS по моделям" : "TTFT по моделям"
        unit: root.chartMode === "tps" ? " tok/s" : " мс"
        decimals: root.chartMode === "tps" ? 1 : 0
        items: root.chartMode === "tps" ? root.tpsItems : root.ttftItems
        barColor: theme.cream
        modes: ["TPS", "TTFT"]
        modeIndex: root.chartMode === "tps" ? 0 : 1
        onModeSelected: function(index) { root.chartMode = index === 0 ? "tps" : "ttft" }
        emptyText: "Нет завершённых моделей"
    }
}
