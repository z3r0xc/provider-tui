import QtQuick
import QtQuick.Controls.Basic
import QtQuick.Layouts
import "../components"

Item {
    id: page

    property string selectedId: ""
    property string deleteId: ""
    property string deleteLabel: ""

    readonly property var history: backend.history
    readonly property var selectedRecord: {
        var arr = history
        if (selectedId.length === 0)
            return null
        for (var i = 0; i < arr.length; i++) {
            if (arr[i].id === selectedId)
                return arr[i]
        }
        return null
    }

    function countErrors(results) {
        var n = 0
        if (!results)
            return 0
        for (var i = 0; i < results.length; i++)
            if (results[i].status === "error")
                n++
        return n
    }

    function selectFirstIfNeeded() {
        var arr = backend.history
        if (selectedRecord === null && arr.length > 0)
            selectedId = arr[0].id
    }

    function askDelete(id, startedAtMs) {
        deleteId = id
        deleteLabel = theme.fmtDateTimeShort(startedAtMs)
        confirmDelete.ask("Удалить запуск из истории?",
                          "Запись от " + deleteLabel + " будет удалена без возможности восстановления.",
                          "Удалить")
    }

    Component.onCompleted: {
        backend.refreshHistory()
        selectFirstIfNeeded()
    }

    Connections {
        target: backend
        function onHistoryChanged() {
            page.selectFirstIfNeeded()
        }
    }

    ColumnLayout {
        anchors.fill: parent
        anchors.leftMargin: 24
        anchors.rightMargin: 24
        anchors.topMargin: 18
        anchors.bottomMargin: 18
        spacing: 12

        RowLayout {
            Layout.fillWidth: true
            spacing: 8

            ColumnLayout {
                Layout.fillWidth: true
                spacing: 1

                Text {
                    text: "История"
                    color: theme.cream
                    font.family: theme.fontUi
                    font.pixelSize: 32
                    font.weight: Font.Bold
                }
                Text {
                    text: "Сохранённые прогоны: сводка, результаты и экспорт"
                    color: theme.muted
                    font.family: theme.fontBody
                    font.pixelSize: 12
                    elide: Text.ElideRight
                    Layout.fillWidth: true
                }
            }

            AppButton {
                text: "Обновить"
                iconSource: "refresh-cw"
                variant: "ghost"
                onClicked: {
                    backend.refreshHistory()
                    page.selectFirstIfNeeded()
                }
            }
        }

        RowLayout {
            Layout.fillWidth: true
            Layout.fillHeight: true
            spacing: 12

            // ── Список запусков ─────────────────────────────────────────────
            Item {
                Layout.preferredWidth: 284
                Layout.minimumWidth: 240
                Layout.fillHeight: true

                ListView {
                    id: historyList
                    anchors.fill: parent
                    visible: page.history.length > 0
                    clip: true
                    spacing: 8
                    boundsBehavior: Flickable.StopAtBounds
                    model: page.history

                    ScrollBar.vertical: ScrollBar {
                        id: historyScroll
                        policy: ScrollBar.AsNeeded
                        contentItem: Rectangle {
                            implicitWidth: 6
                            color: theme.borderStrong
                            visible: historyScroll.size < 1.0
                        }
                    }

                    add: Transition {
                        NumberAnimation { property: "opacity"; from: 0; to: 1; duration: 200; easing.type: Easing.OutCubic }
                    }
                    remove: Transition {
                        NumberAnimation { property: "opacity"; from: 1; to: 0; duration: 160; easing.type: Easing.OutCubic }
                    }
                    displaced: Transition {
                        NumberAnimation { property: "y"; duration: 180; easing.type: theme.easeOut }
                    }

                    delegate: GlassCard {
                        id: runItem
                        required property var modelData
                        required property int index

                        readonly property bool active: page.selectedId === modelData.id
                        readonly property int errCount: page.countErrors(modelData.results)
                        readonly property int modelCount: modelData.results ? modelData.results.length : 0

                        width: ListView.view.width
                        height: 76
                        cardColor: active ? theme.surfaceRose : hover.hovered ? theme.surfaceHi : theme.surface
                        borderColor: active ? theme.alpha(theme.rose, 0.7) : hover.hovered ? theme.borderStrong : theme.border

                        HoverHandler { id: hover }
                        TapHandler {
                            onTapped: page.selectedId = runItem.modelData.id
                        }

                        Rectangle {
                            anchors.left: parent.left
                            anchors.top: parent.top
                            anchors.bottom: parent.bottom
                            width: 3
                            color: theme.rose
                            visible: runItem.active
                        }

                        ColumnLayout {
                            anchors.fill: parent
                            anchors.leftMargin: 12
                            anchors.rightMargin: 12
                            anchors.topMargin: 8
                            anchors.bottomMargin: 8
                            spacing: 2

                            RowLayout {
                                Layout.fillWidth: true
                                spacing: 6

                                Text {
                                    text: theme.fmtDateTimeShort(runItem.modelData.startedAtMs)
                                    color: runItem.active ? theme.cream : theme.text
                                    font.family: theme.fontBody
                                    font.pixelSize: 12
                                    font.weight: Font.DemiBold
                                    elide: Text.ElideRight
                                    Layout.fillWidth: true
                                }
                                Text {
                                    text: theme.fmtDuration(runItem.modelData.durationMs)
                                    color: theme.muted
                                    font.family: theme.fontMono
                                    font.pixelSize: 10
                                }
                            }

                            RowLayout {
                                Layout.fillWidth: true
                                spacing: 8

                                Text {
                                    text: runItem.modelCount + " " + theme.plural(runItem.modelCount, "модель", "модели", "моделей")
                                    color: theme.textSoft
                                    font.family: theme.fontBody
                                    font.pixelSize: 10
                                }
                                Text {
                                    text: runItem.errCount > 0 ? "ошибок: " + runItem.errCount : "без ошибок"
                                    color: runItem.errCount > 0 ? theme.error : theme.muted
                                    font.family: theme.fontBody
                                    font.pixelSize: 10
                                }
                            }

                            Text {
                                text: runItem.modelData.options ? (runItem.modelData.options.prompt || "") : ""
                                color: theme.muted
                                font.family: theme.fontBody
                                font.pixelSize: 10
                                elide: Text.ElideRight
                                Layout.fillWidth: true
                            }
                        }
                    }
                }

                ColumnLayout {
                    anchors.centerIn: parent
                    width: Math.max(0, Math.min(parent.width - 24, 260))
                    visible: page.history.length === 0
                    spacing: 6

                    AppIcon {
                        source: "history"
                        size: 24
                        color: theme.muted
                        Layout.alignment: Qt.AlignHCenter
                    }
                    Text {
                        text: "История пуста"
                        color: theme.textSoft
                        font.family: theme.fontBody
                        font.pixelSize: 13
                        font.weight: Font.DemiBold
                        Layout.alignment: Qt.AlignHCenter
                    }
                    Text {
                        text: "Завершённые проверки появятся здесь"
                        color: theme.muted
                        font.family: theme.fontBody
                        font.pixelSize: 11
                        Layout.alignment: Qt.AlignHCenter
                    }
                }
            }

            // ── Детали выбранного запуска ───────────────────────────────────
            Item {
                Layout.fillWidth: true
                Layout.fillHeight: true

                ColumnLayout {
                    anchors.fill: parent
                    visible: page.selectedRecord !== null
                    spacing: 10

                    GlassCard {
                        Layout.fillWidth: true
                        implicitHeight: headCol.implicitHeight + 28

                        ColumnLayout {
                            id: headCol
                            anchors.fill: parent
                            anchors.margins: 14
                            spacing: 7

                            RowLayout {
                                Layout.fillWidth: true
                                spacing: 6

                                Text {
                                    text: page.selectedRecord ? theme.fmtDateTime(page.selectedRecord.startedAtMs) : ""
                                    color: theme.cream
                                    font.family: theme.fontUi
                                    font.pixelSize: 17
                                    font.weight: Font.DemiBold
                                    elide: Text.ElideRight
                                    Layout.fillWidth: true
                                }

                                AppButton {
                                    text: "Экспорт JSON"
                                    variant: "ghost"
                                    small: true
                                    onClicked: root.requestExport(page.selectedId, "json")
                                }
                                AppButton {
                                    text: "Экспорт CSV"
                                    variant: "ghost"
                                    small: true
                                    onClicked: root.requestExport(page.selectedId, "csv")
                                }
                                AppButton {
                                    text: "Удалить"
                                    iconSource: "trash-2"
                                    variant: "danger"
                                    small: true
                                    onClicked: page.askDelete(page.selectedRecord.id, page.selectedRecord.startedAtMs)
                                }
                            }

                            Text {
                                text: page.selectedRecord
                                    ? ("Длительность: " + theme.fmtDuration(page.selectedRecord.durationMs)
                                       + " · моделей: " + (page.selectedRecord.results ? page.selectedRecord.results.length : 0)
                                       + " · ошибок: " + page.countErrors(page.selectedRecord.results))
                                    : ""
                                color: theme.muted
                                font.family: theme.fontBody
                                font.pixelSize: 11
                                wrapMode: Text.WordWrap
                                Layout.fillWidth: true
                            }
                        }
                    }

                    HistoryDetail {
                        Layout.fillWidth: true
                        Layout.fillHeight: true
                        record: page.selectedRecord
                    }
                }

                GlassCard {
                    anchors.fill: parent
                    visible: page.selectedRecord === null

                    ColumnLayout {
                        anchors.centerIn: parent
                        width: Math.max(0, Math.min(parent.width - 40, 340))
                        spacing: 8

                        AppIcon {
                            source: "history"
                            size: 26
                            color: theme.muted
                            Layout.alignment: Qt.AlignHCenter
                        }
                        Text {
                            text: page.history.length === 0 ? "Нет сохранённых запусков" : "Выберите запуск из списка"
                            color: theme.textSoft
                            font.family: theme.fontBody
                            font.pixelSize: 14
                            font.weight: Font.DemiBold
                            Layout.alignment: Qt.AlignHCenter
                        }
                        Text {
                            text: page.history.length === 0
                                ? "Запустите проверку на вкладке «Проверка» — результат сохранится автоматически."
                                : "Здесь появятся параметры, результаты, графики и экспорт."
                            color: theme.muted
                            font.family: theme.fontBody
                            font.pixelSize: 11
                            horizontalAlignment: Text.AlignHCenter
                            wrapMode: Text.WordWrap
                            Layout.fillWidth: true
                        }
                    }
                }
            }
        }
    }

    ConfirmDialog {
        id: confirmDelete
        x: Math.round((page.width - width) / 2)
        y: Math.round((page.height - height) / 2)
        onConfirmed: {
            if (page.deleteId.length > 0) {
                if (page.selectedId === page.deleteId)
                    page.selectedId = ""
                backend.deleteHistory(page.deleteId)
            }
            page.deleteId = ""
        }
    }
}
