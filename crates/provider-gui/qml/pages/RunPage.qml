import QtQuick
import QtQuick.Controls.Basic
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

    function showHeaderFor(index) {
        var arr = results
        return index === 0 || arr[index - 1].provider !== arr[index].provider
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
        anchors.margins: 16
        spacing: 10

        // Header
        RowLayout {
            Layout.fillWidth: true
            spacing: 10

            ColumnLayout {
                Layout.fillWidth: true
                spacing: 1

                Text {
                    text: "Проверка"
                    color: theme.text
                    font.pixelSize: 24
                    font.weight: Font.Bold
                }
                Text {
                    text: "Запуск выбранных провайдеров и сравнение моделей по TPS и TTFT"
                    color: theme.textMuted
                    font.pixelSize: 13
                    elide: Text.ElideRight
                    Layout.fillWidth: true
                }
            }

            StatusPill {
                visible: backend.running || backend.finished
                status: backend.running ? "running" : (backend.errorCount > 0 ? "error" : "done")
                label: backend.running ? "Идёт проверка" : "Проверка завершена"
            }
        }

        // Launch settings
        GlassCard {
            Layout.fillWidth: true
            implicitHeight: formCol.implicitHeight + 34

            ColumnLayout {
                id: formCol
                anchors.fill: parent
                anchors.margins: 9
                spacing: 6

                RowLayout {
                    Layout.fillWidth: true
                    spacing: 12

                    ColumnLayout {
                        Layout.fillWidth: true
                        Layout.preferredWidth: 200
                        spacing: 4

                        Text {
                            text: "Промпт"
                            color: theme.textMuted
                            font.pixelSize: 11
                        }
                        StyledTextArea {
                            id: promptField
                            Layout.fillWidth: true
                            implicitHeight: 52
                            placeholderText: "Текст запроса к моделям"
                            invalid: page.errorText.length > 0 && promptField.text.trim().length === 0
                        }
                    }

                    ColumnLayout {
                        Layout.fillWidth: true
                        Layout.preferredWidth: 180
                        spacing: 4

                        Text {
                            text: "Фильтры моделей (через запятую или с новой строки)"
                            color: theme.textMuted
                            font.pixelSize: 11
                            elide: Text.ElideRight
                            Layout.fillWidth: true
                        }
                        StyledTextArea {
                            id: filtersField
                            Layout.fillWidth: true
                            implicitHeight: 52
                            placeholderText: "например: gpt-4o, claude, llama"
                        }
                    }
                }

                RowLayout {
                    Layout.fillWidth: true
                    spacing: 10

                    ColumnLayout {
                        spacing: 4
                        Text { text: "Макс. токенов"; color: theme.textMuted; font.pixelSize: 11 }
                        StyledTextField {
                            id: maxTokensField
                            Layout.preferredWidth: 120
                            placeholderText: "128"
                            inputMethodHints: Qt.ImhDigitsOnly
                        }
                    }

                    ColumnLayout {
                        spacing: 4
                        Text { text: "Параллельно"; color: theme.textMuted; font.pixelSize: 11 }
                        StyledTextField {
                            id: concurrencyField
                            Layout.preferredWidth: 110
                            placeholderText: "3"
                            inputMethodHints: Qt.ImhDigitsOnly
                        }
                    }

                    ColumnLayout {
                        spacing: 4
                        Text { text: "Таймаут, с"; color: theme.textMuted; font.pixelSize: 11 }
                        StyledTextField {
                            id: timeoutField
                            Layout.preferredWidth: 110
                            placeholderText: "120"
                        }
                    }

                    Item { Layout.fillWidth: true }

                    AppButton {
                        text: "Сохранить"
                        variant: "secondary"
                        Layout.alignment: Qt.AlignBottom
                        onClicked: page.saveForm()
                    }

                    AppButton {
                        text: "Запустить"
                        variant: "primary"
                        enabled: !backend.running
                        Layout.alignment: Qt.AlignBottom
                        onClicked: page.runCheck()
                    }

                    AppButton {
                        text: "Отменить"
                        variant: "danger"
                        enabled: backend.running
                        Layout.alignment: Qt.AlignBottom
                        onClicked: {
                            page.clearError()
                            backend.cancelRun()
                        }
                    }
                }

                Rectangle {
                    visible: page.errorText.length > 0
                    Layout.fillWidth: true
                    implicitHeight: formError.implicitHeight + 14
                    radius: theme.radiusSm
                    color: Qt.rgba(theme.error.r, theme.error.g, theme.error.b, 0.1)
                    border.width: 1
                    border.color: Qt.rgba(theme.error.r, theme.error.g, theme.error.b, 0.4)

                    Text {
                        id: formError
                        anchors.fill: parent
                        anchors.margins: 7
                        text: page.errorText
                        color: theme.error
                        font.pixelSize: 12
                        wrapMode: Text.WordWrap
                    }
                }
            }
        }

        // Progress + counters
        AppProgress {
            Layout.fillWidth: true
            Layout.preferredHeight: 8
            value: page.progress
            indeterminate: backend.running && backend.totalCount === 0
            fillColor: backend.errorCount > 0 && !backend.running ? theme.warning : theme.accent
        }

        RowLayout {
            Layout.fillWidth: true
            spacing: 10

            StatCard {
                Layout.fillWidth: true
                label: "Готово"
                value: backend.doneCount
                decimals: 0
                accentColor: theme.success
                hint: "из " + backend.totalCount
            }
            StatCard {
                Layout.fillWidth: true
                label: "Ошибки"
                value: backend.errorCount
                decimals: 0
                accentColor: theme.error
                hint: backend.errorCount > 0 ? "есть проблемные модели" : "без ошибок"
            }
            StatCard {
                Layout.fillWidth: true
                label: "Ожидают"
                value: backend.pendingCount
                decimals: 0
                accentColor: theme.running
                hint: backend.running ? "в очереди и в работе" : "очередь пуста"
            }
            StatCard {
                Layout.fillWidth: true
                label: "Время"
                value: backend.elapsedMs / 1000
                decimals: 1
                suffix: " с"
                accentColor: theme.warning
                hint: backend.running ? "таймер идёт" : (backend.finished ? "последний прогон" : "прогон не запущен")
            }
        }

        // Results + details/chart
        RowLayout {
            Layout.fillWidth: true
            Layout.fillHeight: true
            spacing: 12

            ColumnLayout {
                Layout.fillWidth: true
                Layout.minimumWidth: 320
                Layout.fillHeight: true
                spacing: 8

                // Per-provider summary cards
                Flow {
                    id: summaryFlow
                    readonly property int columns: Math.max(1, Math.min(page.summary.length, Math.floor(width / 240)))
                    Layout.fillWidth: true
                    Layout.preferredHeight: implicitHeight
                    visible: page.summary.length > 0
                    spacing: 8

                    Repeater {
                        model: page.summary
                        Rectangle {
                            required property var modelData

                            width: Math.floor((summaryFlow.width - (summaryFlow.columns - 1) * summaryFlow.spacing) / summaryFlow.columns)
                            height: 50
                            radius: theme.radiusMd
                            color: theme.surface
                            border.width: 1
                            border.color: theme.border

                            ColumnLayout {
                                id: sumCol
                                anchors.left: parent.left
                                anchors.right: parent.right
                                anchors.verticalCenter: parent.verticalCenter
                                anchors.leftMargin: 12
                                anchors.rightMargin: 12
                                spacing: 2

                                RowLayout {
                                    Layout.fillWidth: true
                                    spacing: 8
                                    Text {
                                        text: modelData.name
                                        color: theme.text
                                        font.pixelSize: 12
                                        font.weight: Font.DemiBold
                                        elide: Text.ElideRight
                                        Layout.fillWidth: true
                                    }
                                    Text {
                                        text: modelData.done + "/" + modelData.total + " готово"
                                        color: theme.textMuted
                                        font.pixelSize: 11
                                    }
                                    Text {
                                        visible: modelData.errors > 0
                                        text: "ошибок " + modelData.errors
                                        color: theme.error
                                        font.pixelSize: 11
                                    }
                                }

                                Text {
                                    text: "ср. TPS " + theme.fmtTps(modelData.avgTps)
                                        + (modelData.bestModel && modelData.bestModel.length > 0
                                            ? " · лучшая: " + modelData.bestModel + " (" + theme.fmtTps(modelData.bestTps) + ")"
                                            : "")
                                    color: theme.textDim
                                    font.pixelSize: 11
                                    elide: Text.ElideRight
                                    Layout.fillWidth: true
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
                        color: theme.text
                        font.pixelSize: 14
                        font.weight: Font.DemiBold
                    }
                    Text {
                        text: page.results.length > 0 ? (page.results.length + " мод.") : ""
                        color: theme.textDim
                        font.pixelSize: 12
                    }
                    Item { Layout.fillWidth: true }
                    Text {
                        visible: backend.running
                        text: backend.doneCount + backend.errorCount + " из " + backend.totalCount + " · " + theme.fmtElapsed(backend.elapsedMs)
                        color: theme.running
                        font.pixelSize: 12
                    }
                }

                Item {
                    Layout.fillWidth: true
                    Layout.fillHeight: true

                    ListView {
                        id: resultsList
                        anchors.fill: parent
                        visible: page.results.length > 0
                        clip: true
                        spacing: 6
                        boundsBehavior: Flickable.StopAtBounds
                        model: page.results

                        ScrollBar.vertical: ScrollBar {
                            id: resultsScroll
                            policy: ScrollBar.AsNeeded
                            contentItem: Rectangle {
                                implicitWidth: 6
                                radius: 3
                                color: theme.borderStrong
                                visible: resultsScroll.size < 1.0
                            }
                        }

                        add: Transition {
                            NumberAnimation { property: "opacity"; from: 0; to: 1; duration: 200 }
                        }
                        remove: Transition {
                            NumberAnimation { property: "opacity"; from: 1; to: 0; duration: 140 }
                        }
                        displaced: Transition {
                            NumberAnimation { property: "y"; duration: 200; easing.type: Easing.OutCubic }
                        }

                        delegate: Item {
                            id: resultItem
                            required property var modelData
                            required property int index

                            readonly property bool showHeader: page.showHeaderFor(index)
                            readonly property string key: page.rowKey(modelData)

                            width: ListView.view.width
                            height: col.implicitHeight

                            Column {
                                id: col
                                width: parent.width
                                spacing: 6

                                Item {
                                    width: parent.width
                                    height: resultItem.showHeader ? providerLabel.implicitHeight + 8 : 0
                                    visible: resultItem.showHeader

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
                                            text: resultItem.modelData.provider || "—"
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
                                    result: resultItem.modelData
                                    maxTps: page.maxTps
                                    selected: page.selectedKey === resultItem.key
                                    onActivated: page.selectedKey = page.selectedKey === resultItem.key ? "" : resultItem.key
                                }
                            }
                        }
                    }

                    ColumnLayout {
                        anchors.centerIn: parent
                        width: Math.max(0, Math.min(parent.width - 32, 420))
                        visible: page.results.length === 0
                        spacing: 6

                        Text {
                            text: backend.running ? "Ожидание первых событий…" : "Результатов пока нет"
                            color: theme.textMuted
                            font.pixelSize: 14
                            font.weight: Font.DemiBold
                            horizontalAlignment: Text.AlignHCenter
                            wrapMode: Text.WordWrap
                            Layout.fillWidth: true
                        }
                        Text {
                            text: backend.running
                                ? "Модели появятся по мере загрузки списков провайдеров."
                                : "Выберите провайдеров на вкладке «Провайдеры» и нажмите «Запустить»."
                            color: theme.textDim
                            font.pixelSize: 12
                            horizontalAlignment: Text.AlignHCenter
                            wrapMode: Text.WordWrap
                            Layout.fillWidth: true
                        }
                    }
                }
            }

            ColumnLayout {
                Layout.fillWidth: false
                Layout.minimumWidth: 300
                Layout.preferredWidth: 340
                Layout.maximumWidth: 360
                Layout.fillHeight: true
                spacing: 8

                RowLayout {
                    Layout.fillWidth: true
                    Layout.fillHeight: false
                    spacing: 6

                    Text {
                        text: "Графики"
                        color: theme.text
                        font.pixelSize: 14
                        font.weight: Font.DemiBold
                        Layout.fillWidth: true
                    }

                    AppButton {
                        text: "TPS"
                        small: true
                        variant: page.chartMode === "tps" ? "primary" : "secondary"
                        onClicked: page.chartMode = "tps"
                    }
                    AppButton {
                        text: "TTFT"
                        small: true
                        variant: page.chartMode === "ttft" ? "primary" : "secondary"
                        onClicked: page.chartMode = "ttft"
                    }
                }

                BarChart {
                    Layout.fillWidth: true
                    Layout.preferredHeight: 150
                    title: page.chartMode === "tps" ? "Скорость (TPS)" : "TTFT"
                    unit: page.chartMode === "tps" ? " tok/s" : " мс"
                    decimals: page.chartMode === "tps" ? 1 : 0
                    items: page.chartMode === "tps" ? page.tpsItems : page.ttftItems
                    barColor: page.chartMode === "tps" ? theme.accent : theme.running
                    emptyText: backend.running ? "Появятся после первых ответов" : "Нет завершённых моделей"
                }

                ResultDetail {
                    Layout.fillWidth: true
                    Layout.fillHeight: true
                    Layout.minimumHeight: 100
                    result: page.selectedResult
                }

                GlassCard {
                    visible: page.selectedResult === null
                    Layout.fillWidth: true
                    Layout.fillHeight: true
                    Layout.minimumHeight: 100

                    ColumnLayout {
                        anchors.centerIn: parent
                        spacing: 6

                        Text {
                            text: "Детали модели"
                            color: theme.textMuted
                            font.pixelSize: 13
                            font.weight: Font.DemiBold
                            Layout.alignment: Qt.AlignHCenter
                        }
                        Text {
                            text: "Нажмите на строку результата, чтобы увидеть\nполные метрики и текст ошибки"
                            color: theme.textDim
                            font.pixelSize: 12
                            horizontalAlignment: Text.AlignHCenter
                        }
                    }
                }
            }
        }
    }
}
