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
        anchors.margins: 22
        spacing: 14

        RowLayout {
            Layout.fillWidth: true
            spacing: 10

            ColumnLayout {
                Layout.fillWidth: true
                spacing: 2

                Text {
                    text: "История"
                    color: theme.text
                    font.pixelSize: 24
                    font.weight: Font.Bold
                }
                Text {
                    text: "Сохранённые прогоны: сводка, результаты и экспорт"
                    color: theme.textMuted
                    font.pixelSize: 13
                }
            }

            AppButton {
                text: "Обновить"
                variant: "secondary"
                onClicked: {
                    backend.refreshHistory()
                    page.selectFirstIfNeeded()
                }
            }
        }

        RowLayout {
            Layout.fillWidth: true
            Layout.fillHeight: true
            spacing: 14

            // Run list
            GlassCard {
                Layout.preferredWidth: 300
                Layout.fillHeight: true
                shadowOpacity: 0.4

                Item {
                    anchors.fill: parent

                    ListView {
                        id: historyList
                        anchors.fill: parent
                        anchors.margins: 6
                        visible: page.history.length > 0
                        clip: true
                        spacing: 6
                        boundsBehavior: Flickable.StopAtBounds
                        model: page.history

                        ScrollBar.vertical: ScrollBar {
                            id: historyScroll
                            policy: ScrollBar.AsNeeded
                            contentItem: Rectangle {
                                implicitWidth: 6
                                radius: 3
                                color: theme.borderStrong
                                visible: historyScroll.size < 1.0
                            }
                        }

                        add: Transition {
                            NumberAnimation { property: "opacity"; from: 0; to: 1; duration: 220 }
                        }
                        remove: Transition {
                            NumberAnimation { property: "opacity"; from: 1; to: 0; duration: 150 }
                        }
                        displaced: Transition {
                            NumberAnimation { property: "y"; duration: 200; easing.type: Easing.OutCubic }
                        }

                        delegate: Rectangle {
                            id: runItem
                            required property var modelData
                            required property int index

                            readonly property bool active: page.selectedId === modelData.id
                            readonly property int errCount: page.countErrors(modelData.results)
                            readonly property int modelCount: modelData.results ? modelData.results.length : 0
                            property bool hovered: hover.hovered

                            width: ListView.view.width
                            height: 74
                            radius: theme.radiusMd
                            color: active ? theme.surfaceHigh : hovered ? theme.surfaceAlt : "transparent"
                            border.width: 1
                            border.color: active ? Qt.rgba(theme.accent.r, theme.accent.g, theme.accent.b, 0.6) : "transparent"

                            Behavior on color { ColorAnimation { duration: theme.durFast } }
                            Behavior on border.color { ColorAnimation { duration: theme.durFast } }

                            HoverHandler { id: hover }
                            TapHandler {
                                onTapped: page.selectedId = runItem.modelData.id
                            }

                            Rectangle {
                                anchors.left: parent.left
                                anchors.verticalCenter: parent.verticalCenter
                                anchors.leftMargin: 4
                                width: 3
                                height: active ? parent.height - 22 : 0
                                radius: 1.5
                                color: theme.accent
                                Behavior on height { NumberAnimation { duration: 200; easing.type: theme.easeOut } }
                            }

                            ColumnLayout {
                                anchors.fill: parent
                                anchors.leftMargin: 14
                                anchors.rightMargin: 10
                                spacing: 3

                                RowLayout {
                                    Layout.fillWidth: true
                                    spacing: 6
                                    Text {
                                        text: theme.fmtDateTimeShort(runItem.modelData.startedAtMs)
                                        color: theme.text
                                        font.pixelSize: 13
                                        font.weight: Font.DemiBold
                                        Layout.fillWidth: true
                                        elide: Text.ElideRight
                                    }
                                    Text {
                                        text: theme.fmtDuration(runItem.modelData.durationMs)
                                        color: theme.textMuted
                                        font.pixelSize: 11
                                    }
                                }

                                Text {
                                    text: "Моделей: " + runItem.modelCount
                                        + (runItem.errCount > 0 ? " · ошибок: " + runItem.errCount : " · без ошибок")
                                    color: runItem.errCount > 0 ? theme.error : theme.textMuted
                                    font.pixelSize: 11
                                    elide: Text.ElideRight
                                    Layout.fillWidth: true
                                }

                                Text {
                                    text: runItem.modelData.options ? (runItem.modelData.options.prompt || "") : ""
                                    color: theme.textDim
                                    font.pixelSize: 11
                                    elide: Text.ElideRight
                                    Layout.fillWidth: true
                                }
                            }
                        }
                    }

                    ColumnLayout {
                        anchors.centerIn: parent
                        visible: page.history.length === 0
                        spacing: 6

                        Text {
                            text: "История пуста"
                            color: theme.textMuted
                            font.pixelSize: 14
                            font.weight: Font.DemiBold
                            Layout.alignment: Qt.AlignHCenter
                        }
                        Text {
                            text: "Завершённые проверки появятся здесь"
                            color: theme.textDim
                            font.pixelSize: 12
                            Layout.alignment: Qt.AlignHCenter
                        }
                    }
                }
            }

            // Selected run details
            Item {
                Layout.fillWidth: true
                Layout.fillHeight: true

                ColumnLayout {
                    anchors.fill: parent
                    visible: page.selectedRecord !== null
                    spacing: 12

                    GlassCard {
                        Layout.fillWidth: true
                        implicitHeight: headCol.implicitHeight + 38

                        ColumnLayout {
                            id: headCol
                            anchors.fill: parent
                            anchors.margins: 11
                            spacing: 8

                            RowLayout {
                                Layout.fillWidth: true
                                spacing: 12

                                Text {
                                    text: page.selectedRecord ? theme.fmtDateTime(page.selectedRecord.startedAtMs) : ""
                                    color: theme.text
                                    font.pixelSize: 16
                                    font.weight: Font.DemiBold
                                    elide: Text.ElideRight
                                    Layout.fillWidth: true
                                }

                                AppButton {
                                    text: "Экспорт JSON"
                                    variant: "secondary"
                                    small: true
                                    onClicked: root.requestExport(page.selectedId, "json")
                                }
                                AppButton {
                                    text: "Экспорт CSV"
                                    variant: "secondary"
                                    small: true
                                    onClicked: root.requestExport(page.selectedId, "csv")
                                }
                            }

                            RowLayout {
                                Layout.fillWidth: true
                                spacing: 12

                                Text {
                                    text: page.selectedRecord
                                        ? ("Длительность: " + theme.fmtDuration(page.selectedRecord.durationMs)
                                           + " · моделей: " + (page.selectedRecord.results ? page.selectedRecord.results.length : 0)
                                           + " · ошибок: " + page.countErrors(page.selectedRecord.results))
                                        : ""
                                    color: theme.textMuted
                                    font.pixelSize: 12
                                    wrapMode: Text.WordWrap
                                    Layout.fillWidth: true
                                }
                                AppButton {
                                    text: "Удалить"
                                    variant: "danger"
                                    small: true
                                    onClicked: page.askDelete(page.selectedRecord.id, page.selectedRecord.startedAtMs)
                                }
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
                        spacing: 8

                        Text {
                            text: page.history.length === 0 ? "Нет сохранённых запусков" : "Выберите запуск из списка"
                            color: theme.textMuted
                            font.pixelSize: 15
                            font.weight: Font.DemiBold
                            Layout.alignment: Qt.AlignHCenter
                        }
                        Text {
                            text: page.history.length === 0
                                ? "Запустите проверку на вкладке «Проверка» — результат сохранится автоматически."
                                : "Здесь появятся параметры, результаты, графики и экспорт."
                            color: theme.textDim
                            font.pixelSize: 12
                            Layout.alignment: Qt.AlignHCenter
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
