import QtQuick
import QtQuick.Layouts
import "../components"

Item {
    id: page

    property string selectedKey: ""
    property bool showError: false
    property string chartMode: "tps"   // tps | ttft

    readonly property var results: backend.results
    readonly property var summary: backend.summary
    readonly property string errorText: showError ? backend.errorMessage : ""
    readonly property real progress: backend.totalCount > 0
        ? (backend.doneCount + backend.errorCount) / backend.totalCount
        : 0

    readonly property var tpsItems: buildChart("tps")
    readonly property var ttftItems: buildChart("ttft")

    readonly property int modelCount: backend.totalCount > 0 ? backend.totalCount : results.length
    readonly property int providerCount: summary.length > 0 ? summary.length : selectedProviderCount()
    readonly property string subtitle: modelCount > 0
        ? modelCount + " " + theme.plural(modelCount, "модель", "модели", "моделей")
          + " · " + providerCount + " " + theme.plural(providerCount, "провайдер", "провайдера", "провайдеров")
        : "Запуск выбранных провайдеров и сравнение моделей по TPS и TTFT"

    readonly property real maxTps: {
        var m = 1
        var arr = results
        for (var i = 0; i < arr.length; i++)
            if (arr[i].tps > m)
                m = arr[i].tps
        return m
    }

    readonly property var selectedResult: {
        if (selectedKey.length === 0)
            return null
        var arr = results
        for (var i = 0; i < arr.length; i++) {
            if (rowKey(arr[i]) === selectedKey)
                return arr[i]
        }
        return null
    }

    function selectedProviderCount() {
        var arr = backend.providers || []
        var n = 0
        for (var i = 0; i < arr.length; i++)
            if (arr[i].selected)
                n++
        return n
    }

    function buildChart(kind) {
        var arr = results
        var out = []
        for (var i = 0; i < arr.length; i++) {
            var r = arr[i]
            if (r.status === "done" && (kind === "tps" ? r.tps > 0 : r.ttftMs >= 0))
                out.push({ label: r.model, value: kind === "tps" ? r.tps : r.ttftMs })
        }
        return out
    }

    function rowKey(r) {
        return (r.provider || "") + "\u0000" + (r.model || "")
    }

    function clearError() {
        showError = false
    }

    function saveForm() {
        showError = false
        var mt = parseInt(maxTokensField.text, 10)
        var cc = parseInt(concurrencyField.text, 10)
        var to = parseFloat(String(timeoutField.text).replace(",", "."))
        if (!isFinite(mt))
            mt = 0
        if (!isFinite(cc))
            cc = 0
        if (!isFinite(to))
            to = 0
        var ok = backend.saveSettings(filtersField.text, promptField.text, mt, cc, to)
        if (!ok)
            showError = true
        return ok
    }

    function runCheck() {
        clearError()
        if (!saveForm())
            return
        if (!backend.startRun())
            showError = true
    }

    Component.onCompleted: {
        var s = backend.settings || ({})
        promptField.text = s.prompt || ""
        filtersField.text = (s.filters || []).join(", ")
        maxTokensField.text = String(s.maxTokens || 128)
        concurrencyField.text = String(s.concurrency || 3)
        timeoutField.text = String(s.timeoutSecs || 120)
    }

    Connections {
        target: backend
        function onRunningChanged() { page.clearError() }
        function onFinishedChanged() { page.clearError() }
    }

    ColumnLayout {
        anchors.fill: parent
        anchors.leftMargin: 24
        anchors.rightMargin: 24
        anchors.topMargin: 18
        anchors.bottomMargin: 18
        spacing: 10

        // ── Шапка ────────────────────────────────────────────────────────────
        RowLayout {
            Layout.fillWidth: true
            spacing: 8

            ColumnLayout {
                Layout.fillWidth: true
                spacing: 1

                Text {
                    text: "Проверка"
                    color: theme.cream
                    font.family: theme.fontUi
                    font.pixelSize: 32
                    font.weight: Font.Bold
                }
                Text {
                    text: page.subtitle
                    color: theme.muted
                    font.family: theme.fontBody
                    font.pixelSize: 12
                    elide: Text.ElideRight
                    Layout.fillWidth: true
                }
            }

            AppButton {
                text: "Сохранить"
                iconSource: "save"
                variant: "ghost"
                onClicked: page.saveForm()
            }
            AppButton {
                visible: !backend.running
                text: "Запустить"
                iconSource: "play"
                variant: "primary"
                onClicked: page.runCheck()
            }
            AppButton {
                visible: backend.running
                text: "Отменить"
                iconSource: "square"
                variant: "ghost"
                onClicked: {
                    page.clearError()
                    backend.cancelRun()
                }
            }
        }

        // ── Полоса настроек ─────────────────────────────────────────────────
        GlassCard {
            Layout.fillWidth: true
            Layout.preferredHeight: 68

            RowLayout {
                anchors.fill: parent
                anchors.leftMargin: 14
                anchors.rightMargin: 14
                anchors.topMargin: 9
                anchors.bottomMargin: 9
                spacing: 12

                ColumnLayout {
                    Layout.fillWidth: true
                    Layout.minimumWidth: 110
                    Layout.preferredWidth: 240
                    spacing: 4

                    Text {
                        text: "Промпт"
                        color: theme.muted
                        font.family: theme.fontBody
                        font.pixelSize: 10
                        font.weight: Font.DemiBold
                        font.letterSpacing: 0.6
                    }
                    StyledTextField {
                        id: promptField
                        Layout.fillWidth: true
                        placeholderText: "Текст запроса к моделям"
                        invalid: page.errorText.length > 0 && promptField.text.trim().length === 0
                    }
                }

                ColumnLayout {
                    Layout.fillWidth: true
                    Layout.minimumWidth: 100
                    Layout.preferredWidth: 170
                    spacing: 4

                    Text {
                        text: "Фильтры моделей"
                        color: theme.muted
                        font.family: theme.fontBody
                        font.pixelSize: 10
                        font.weight: Font.DemiBold
                        font.letterSpacing: 0.6
                    }
                    StyledTextField {
                        id: filtersField
                        Layout.fillWidth: true
                        placeholderText: "gpt-4o, claude, llama"
                    }
                }

                ColumnLayout {
                    spacing: 4
                    Text {
                        text: "Max tokens"
                        color: theme.muted
                        font.family: theme.fontBody
                        font.pixelSize: 10
                        font.weight: Font.DemiBold
                        font.letterSpacing: 0.6
                    }
                    StyledTextField {
                        id: maxTokensField
                        Layout.preferredWidth: 76
                        placeholderText: "128"
                        inputMethodHints: Qt.ImhDigitsOnly
                        horizontalAlignment: TextInput.AlignLeft
                    }
                }

                ColumnLayout {
                    spacing: 4
                    Text {
                        text: "Concurrency"
                        color: theme.muted
                        font.family: theme.fontBody
                        font.pixelSize: 10
                        font.weight: Font.DemiBold
                        font.letterSpacing: 0.6
                    }
                    StyledTextField {
                        id: concurrencyField
                        Layout.preferredWidth: 76
                        placeholderText: "3"
                        inputMethodHints: Qt.ImhDigitsOnly
                    }
                }

                ColumnLayout {
                    spacing: 4
                    Text {
                        text: "Таймаут, с"
                        color: theme.muted
                        font.family: theme.fontBody
                        font.pixelSize: 10
                        font.weight: Font.DemiBold
                        font.letterSpacing: 0.6
                    }
                    StyledTextField {
                        id: timeoutField
                        Layout.preferredWidth: 66
                        placeholderText: "120"
                    }
                }
            }
        }

        // ── Ошибка формы ────────────────────────────────────────────────────
        PixelRect {
            visible: page.errorText.length > 0
            Layout.fillWidth: true
            Layout.preferredHeight: formError.implicitHeight + 14
            fillColor: theme.errorBg
            strokeColor: theme.error
            strokeWidth: 1
            cut: 6
            step: 3

            RowLayout {
                anchors.fill: parent
                anchors.leftMargin: 10
                anchors.rightMargin: 10
                anchors.topMargin: 6
                anchors.bottomMargin: 6
                spacing: 8

                AppIcon {
                    source: "circle-alert"
                    size: 15
                    color: theme.error
                    Layout.alignment: Qt.AlignVCenter
                }
                Text {
                    id: formError
                    text: page.errorText
                    color: theme.error
                    font.family: theme.fontBody
                    font.pixelSize: 12
                    wrapMode: Text.WordWrap
                    Layout.fillWidth: true
                }
            }
        }

        // ── Прогресс + KPI ──────────────────────────────────────────────────
        RowLayout {
            Layout.fillWidth: true
            spacing: 14

            AppProgress {
                Layout.fillWidth: true
                Layout.minimumWidth: 100
                Layout.preferredHeight: 12
                value: page.progress
                indeterminate: backend.running && backend.totalCount === 0
                fillColor: theme.rose
            }

            Text {
                text: Math.round(page.progress * 100) + "%"
                color: theme.cream
                font.family: theme.fontUi
                font.pixelSize: 15
                font.weight: Font.DemiBold
                Layout.preferredWidth: 40
                horizontalAlignment: Text.AlignRight
            }

            Rectangle {
                Layout.preferredWidth: 1
                Layout.preferredHeight: 30
                color: theme.borderSoft
            }

            StatCard {
                Layout.preferredWidth: 92
                Layout.alignment: Qt.AlignVCenter
                label: "Готово"
                value: backend.doneCount
                suffix: " / " + backend.totalCount
            }
            StatCard {
                Layout.preferredWidth: 58
                Layout.alignment: Qt.AlignVCenter
                label: "Ошибки"
                labelColor: theme.rose
                valueColor: backend.errorCount > 0 ? theme.rose : theme.cream
                value: backend.errorCount
            }
            StatCard {
                Layout.preferredWidth: 78
                Layout.alignment: Qt.AlignVCenter
                label: "В очереди"
                value: backend.pendingCount
            }
            StatCard {
                Layout.preferredWidth: 82
                Layout.alignment: Qt.AlignVCenter
                label: "Время"
                value: backend.elapsedMs / 1000
                decimals: 1
                suffix: " с"
            }
        }

        // ── Основная область: сводка + таблица слева, детали справа ─────────
        RowLayout {
            Layout.fillWidth: true
            Layout.fillHeight: true
            spacing: 12

            ColumnLayout {
                Layout.fillWidth: true
                Layout.fillHeight: true
                Layout.minimumWidth: 260
                spacing: 8

                // Сводка по провайдерам
                Flow {
                    id: summaryFlow
                    readonly property int columns: Math.max(1, Math.min(page.summary.length, Math.floor((width + spacing) / 128)))
                    Layout.fillWidth: true
                    Layout.preferredHeight: implicitHeight
                    visible: page.summary.length > 0
                    spacing: 8

                    Repeater {
                        model: page.summary
                        GlassCard {
                            id: sumCard
                            required property var modelData

                            width: Math.floor((summaryFlow.width - (summaryFlow.columns - 1) * summaryFlow.spacing) / summaryFlow.columns)
                            height: 52
                            cardColor: sumHover.hovered ? theme.surfaceHi : theme.surface

                            HoverHandler { id: sumHover }

                            ColumnLayout {
                                anchors.fill: parent
                                anchors.leftMargin: 10
                                anchors.rightMargin: 10
                                anchors.topMargin: 6
                                anchors.bottomMargin: 6
                                spacing: 1

                                RowLayout {
                                    Layout.fillWidth: true
                                    spacing: 6

                                    Text {
                                        text: sumCard.modelData.name
                                        color: theme.cream
                                        font.family: theme.fontBody
                                        font.pixelSize: 12
                                        font.weight: Font.DemiBold
                                        elide: Text.ElideRight
                                        Layout.fillWidth: true
                                    }
                                    Text {
                                        text: "ср. " + theme.fmtTps(sumCard.modelData.avgTps)
                                        color: theme.textSoft
                                        font.family: theme.fontMono
                                        font.pixelSize: 10
                                    }
                                }

                                RowLayout {
                                    Layout.fillWidth: true
                                    spacing: 6

                                    Text {
                                        text: sumCard.modelData.total + " " + theme.plural(sumCard.modelData.total, "модель", "модели", "моделей")
                                            + (sumCard.modelData.errors > 0 ? " · ошибок " + sumCard.modelData.errors : "")
                                        color: sumCard.modelData.errors > 0 ? theme.error : theme.muted
                                        font.family: theme.fontBody
                                        font.pixelSize: 10
                                        elide: Text.ElideRight
                                        Layout.minimumWidth: 0
                                    }
                                    Text {
                                        text: sumCard.modelData.bestModel && sumCard.modelData.bestModel.length > 0
                                            ? sumCard.modelData.bestModel + " · " + theme.fmtTps(sumCard.modelData.bestTps)
                                            : "—"
                                        color: theme.muted
                                        font.family: theme.fontMono
                                        font.pixelSize: 10
                                        horizontalAlignment: Text.AlignRight
                                        elide: Text.ElideMiddle
                                        Layout.fillWidth: true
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
                        text: page.results.length > 0 ? (page.results.length + " мод.") : ""
                        color: theme.muted
                        font.family: theme.fontBody
                        font.pixelSize: 11
                    }
                    Item { Layout.fillWidth: true }
                    Text {
                        visible: backend.running
                        text: backend.doneCount + backend.errorCount + " из " + backend.totalCount + " · " + theme.fmtElapsed(backend.elapsedMs)
                        color: theme.rose
                        font.family: theme.fontMono
                        font.pixelSize: 10
                    }
                }

                ResultsTable {
                    Layout.fillWidth: true
                    Layout.fillHeight: true
                    Layout.minimumHeight: 110
                    results: page.results
                    selectedKey: page.selectedKey
                    maxTps: page.maxTps
                    emptyTitle: backend.running ? "Ожидание первых событий…" : "Результатов пока нет"
                    emptyText: backend.running
                        ? "Модели появятся по мере загрузки списков провайдеров."
                        : "Выберите провайдеров на вкладке «Провайдеры» и нажмите «Запустить»."
                    onActivated: function(key) {
                        page.selectedKey = page.selectedKey === key ? "" : key
                    }
                }
            }

            ResultDetail {
                Layout.fillWidth: false
                Layout.preferredWidth: 340
                Layout.minimumWidth: 340
                Layout.maximumWidth: 340
                Layout.fillHeight: true
                Layout.minimumHeight: 110
                result: page.selectedResult
                maxTps: page.maxTps
            }
        }

        // ── Диаграмма ────────────────────────────────────────────────────────
        BarChart {
            Layout.fillWidth: true
            Layout.preferredHeight: 168
            title: page.chartMode === "tps" ? "TPS по моделям" : "TTFT по моделям"
            unit: page.chartMode === "tps" ? " tok/s" : " мс"
            decimals: page.chartMode === "tps" ? 1 : 0
            items: page.chartMode === "tps" ? page.tpsItems : page.ttftItems
            barColor: theme.cream
            modes: ["TPS", "TTFT"]
            modeIndex: page.chartMode === "tps" ? 0 : 1
            onModeSelected: function(index) { page.chartMode = index === 0 ? "tps" : "ttft" }
            emptyText: backend.running ? "Появятся после первых ответов" : "Нет завершённых моделей"
        }
    }
}
