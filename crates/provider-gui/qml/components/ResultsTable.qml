import QtQuick
import QtQuick.Controls.Basic
import QtQuick.Layouts

// Карточка таблицы результатов: заголовок колонок, группы по провайдерам, строки ModelRow.
GlassCard {
    id: root
    property var results: []
    property string selectedKey: ""
    property real maxTps: 1
    property string emptyTitle: "Результатов пока нет"
    property string emptyText: ""
    signal activated(string key)

    // Адаптивные колонки: при сужении скрываем второстепенные метрики.
    readonly property bool showTokens: width >= 440
    readonly property bool showGen: width >= 500
    readonly property bool showReasoning: width >= 600

    readonly property real colStatus: 88
    readonly property real colTtft: 54
    readonly property real colGen: 60
    readonly property real colTokens: 44
    readonly property real colReasoning: 66
    readonly property real colTps: 74

    clip: true

    function rowKey(r) {
        return (r.provider || "") + "\u0000" + (r.model || "")
    }

    function showHeaderFor(index) {
        var arr = results
        return index === 0 || !arr[index - 1] || arr[index - 1].provider !== arr[index].provider
    }

    ColumnLayout {
        anchors.fill: parent
        spacing: 0

        RowLayout {
            Layout.fillWidth: true
            Layout.preferredHeight: 30
            Layout.leftMargin: 12
            Layout.rightMargin: 12
            spacing: 8

            Text {
                text: "Модель"
                color: theme.muted
                font.family: theme.fontBody
                font.pixelSize: 10
                font.weight: Font.DemiBold
                font.letterSpacing: 0.4
                Layout.fillWidth: true
                Layout.minimumWidth: 40
                elide: Text.ElideRight
            }
            Text {
                text: "Статус"
                color: theme.muted
                font.family: theme.fontBody
                font.pixelSize: 10
                font.weight: Font.DemiBold
                font.letterSpacing: 0.4
                Layout.preferredWidth: root.colStatus
                elide: Text.ElideRight
            }
            Text {
                text: "TTFT"
                color: theme.muted
                font.family: theme.fontBody
                font.pixelSize: 10
                font.weight: Font.DemiBold
                font.letterSpacing: 0.4
                Layout.preferredWidth: root.colTtft
                elide: Text.ElideRight
            }
            Text {
                visible: root.showGen
                text: "Генерация"
                color: theme.muted
                font.family: theme.fontBody
                font.pixelSize: 10
                font.weight: Font.DemiBold
                font.letterSpacing: 0.4
                Layout.preferredWidth: root.colGen
                elide: Text.ElideRight
            }
            Text {
                visible: root.showTokens
                text: "Токены"
                color: theme.muted
                font.family: theme.fontBody
                font.pixelSize: 10
                font.weight: Font.DemiBold
                font.letterSpacing: 0.4
                Layout.preferredWidth: root.colTokens
                elide: Text.ElideRight
            }
            Text {
                visible: root.showReasoning
                text: "Рассуждения"
                color: theme.muted
                font.family: theme.fontBody
                font.pixelSize: 10
                font.weight: Font.DemiBold
                font.letterSpacing: 0.4
                Layout.preferredWidth: root.colReasoning
                elide: Text.ElideRight
            }
            Text {
                text: "TPS"
                color: theme.muted
                font.family: theme.fontBody
                font.pixelSize: 10
                font.weight: Font.DemiBold
                font.letterSpacing: 0.4
                Layout.preferredWidth: root.colTps
                elide: Text.ElideRight
            }
        }

        Rectangle {
            Layout.fillWidth: true
            Layout.preferredHeight: 1
            color: theme.borderSoft
        }

        Item {
            Layout.fillWidth: true
            Layout.fillHeight: true

            ListView {
                id: resultsList
                anchors.fill: parent
                visible: root.results.length > 0
                clip: true
                boundsBehavior: Flickable.StopAtBounds
                model: root.results

                ScrollBar.vertical: ScrollBar {
                    id: resultsBar
                    policy: ScrollBar.AsNeeded
                    contentItem: Rectangle {
                        implicitWidth: 6
                        color: theme.borderStrong
                        visible: resultsBar.size < 1.0
                    }
                }

                add: Transition {
                    NumberAnimation { property: "opacity"; from: 0; to: 1; duration: 200; easing.type: Easing.OutCubic }
                }
                remove: Transition {
                    NumberAnimation { property: "opacity"; from: 1; to: 0; duration: 140 }
                }
                displaced: Transition {
                    NumberAnimation { property: "y"; duration: 180; easing.type: theme.easeOut }
                }

                delegate: Column {
                    id: delegateCol
                    required property var modelData
                    required property int index

                    readonly property bool showHeader: root.showHeaderFor(index)
                    readonly property string key: root.rowKey(modelData)

                    width: ListView.view.width

                    Item {
                        visible: delegateCol.showHeader
                        width: parent.width
                        height: delegateCol.showHeader ? 26 : 0

                        RowLayout {
                            anchors.fill: parent
                            anchors.leftMargin: 12
                            anchors.rightMargin: 12
                            spacing: 6

                            AppIcon {
                                source: theme.brandForProvider(backend.providers, delegateCol.modelData.provider || "")
                                size: 13
                                color: theme.muted
                            }
                            Text {
                                text: delegateCol.modelData.provider || "—"
                                color: theme.muted
                                font.family: theme.fontBody
                                font.pixelSize: 10
                                font.weight: Font.DemiBold
                                font.letterSpacing: 0.5
                                elide: Text.ElideRight
                                Layout.fillWidth: true
                            }
                        }
                    }

                    ModelRow {
                        width: parent.width
                        result: delegateCol.modelData
                        selected: root.selectedKey === delegateCol.key
                        maxTps: root.maxTps
                        showGen: root.showGen
                        showTokens: root.showTokens
                        showReasoning: root.showReasoning
                        colStatus: root.colStatus
                        colTtft: root.colTtft
                        colGen: root.colGen
                        colTokens: root.colTokens
                        colReasoning: root.colReasoning
                        colTps: root.colTps
                        onActivated: root.activated(delegateCol.key)
                    }
                }
            }

            ColumnLayout {
                anchors.centerIn: parent
                width: Math.max(0, Math.min(parent.width - 32, 420))
                visible: root.results.length === 0
                spacing: 6

                AppIcon {
                    source: "activity"
                    size: 22
                    color: theme.muted
                    Layout.alignment: Qt.AlignHCenter
                }
                Text {
                    text: root.emptyTitle
                    color: theme.textSoft
                    font.family: theme.fontBody
                    font.pixelSize: 13
                    font.weight: Font.DemiBold
                    horizontalAlignment: Text.AlignHCenter
                    wrapMode: Text.WordWrap
                    Layout.fillWidth: true
                }
                Text {
                    visible: root.emptyText.length > 0
                    text: root.emptyText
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
