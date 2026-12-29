import QtQuick
import QtQuick.Layouts

// Панель деталей выбранной модели: крупное TPS, сетка метрик, ошибка.
GlassCard {
    id: root
    property var result: null
    property real maxTps: 0

    readonly property var r: result || ({})
    readonly property string errorText: result !== null ? (r.error || "") : ""
    readonly property var metrics: result === null ? [] : [
        { label: "TTFT", value: theme.fmtMs(r.ttftMs) },
        { label: "Генерация", value: theme.fmtMs(r.generationMs) },
        { label: "Всего", value: theme.fmtMs(r.totalMs) },
        { label: "Токены", value: String(r.tokens || 0) },
        { label: "Рассуждения", value: String(r.reasoning || 0) },
        { label: "Prompt", value: String(r.promptTokens || 0) },
        { label: "Чанки", value: String(r.chunks || 0) },
        { label: "Поток", value: r.stream ? "да" : "нет" }
    ]

    implicitHeight: 230
    implicitWidth: 340
    clip: true

    // Пустое состояние
    ColumnLayout {
        anchors.centerIn: parent
        width: Math.max(0, Math.min(parent.width - 40, 260))
        visible: root.result === null
        spacing: 6

        AppIcon {
            source: "activity"
            size: 22
            color: theme.muted
            Layout.alignment: Qt.AlignHCenter
        }
        Text {
            text: "Детали модели"
            color: theme.textSoft
            font.family: theme.fontBody
            font.pixelSize: 13
            font.weight: Font.DemiBold
            Layout.alignment: Qt.AlignHCenter
        }
        Text {
            text: "Нажмите на строку результата, чтобы увидеть полные метрики и текст ошибки"
            color: theme.muted
            font.family: theme.fontBody
            font.pixelSize: 11
            horizontalAlignment: Text.AlignHCenter
            wrapMode: Text.WordWrap
            Layout.fillWidth: true
        }
    }

    ColumnLayout {
        visible: root.result !== null
        anchors.fill: parent
        anchors.leftMargin: 16
        anchors.rightMargin: 16
        anchors.topMargin: 14
        anchors.bottomMargin: 14
        spacing: 6

        RowLayout {
            Layout.fillWidth: true
            spacing: 8

            ColumnLayout {
                Layout.fillWidth: true
                spacing: 1

                RowLayout {
                    Layout.fillWidth: true
                    spacing: 7

                    AppIcon {
                        source: root.r.modelBrand && root.r.modelBrand !== "server"
                            ? "brand-" + root.r.modelBrand
                            : "cpu"
                        size: 18
                        color: theme.cream
                        Layout.alignment: Qt.AlignVCenter
                    }
                    Text {
                        text: root.r.model || "—"
                        color: theme.cream
                        font.family: theme.fontUi
                        font.pixelSize: 16
                        font.weight: Font.DemiBold
                        elide: Text.ElideRight
                        Layout.fillWidth: true
                    }
                }
                RowLayout {
                    spacing: 5
                    AppIcon {
                        source: theme.brandForProvider(backend.providers, root.r.provider || "")
                        size: 12
                        color: theme.muted
                    }
                    Text {
                        text: root.r.provider || "—"
                        color: theme.muted
                        font.family: theme.fontBody
                        font.pixelSize: 10
                        elide: Text.ElideRight
                        Layout.fillWidth: true
                    }
                }
            }

            StatusPill {
                status: root.r.status || "waiting"
                label: root.r.statusText || ""
                Layout.alignment: Qt.AlignTop
            }
        }

        RowLayout {
            spacing: 6
            Layout.topMargin: 2

            Text {
                text: theme.fmtTps(root.r.tps)
                color: theme.cream
                font.family: theme.fontUi
                font.pixelSize: 38
                font.weight: Font.Bold
                Layout.alignment: Qt.AlignBaseline
            }
            Text {
                text: "tok/s"
                color: theme.muted
                font.family: theme.fontBody
                font.pixelSize: 12
                Layout.alignment: Qt.AlignBaseline
            }
        }

        GridLayout {
            Layout.fillWidth: true
            columns: 2
            columnSpacing: 16
            rowSpacing: 5

            Repeater {
                model: root.metrics
                RowLayout {
                    required property var modelData
                    Layout.fillWidth: true
                    Layout.minimumWidth: 100
                    spacing: 4

                    Text {
                        text: modelData.label
                        color: theme.rose
                        font.family: theme.fontBody
                        font.pixelSize: 11
                        elide: Text.ElideRight
                        Layout.fillWidth: true
                    }
                    Text {
                        text: modelData.value
                        color: theme.cream
                        font.family: theme.fontMono
                        font.pixelSize: 11
                        font.weight: Font.DemiBold
                        horizontalAlignment: Text.AlignRight
                    }
                }
            }
        }

        PixelRect {
            visible: root.errorText.length > 0
            Layout.fillWidth: true
            Layout.preferredHeight: errorCol.implicitHeight + 16
            fillColor: theme.errorBg
            strokeColor: theme.error
            strokeWidth: 1
            cut: 6
            step: 3

            ColumnLayout {
                id: errorCol
                anchors.fill: parent
                anchors.margins: 8
                spacing: 3

                Text {
                    text: "Ошибка"
                    color: theme.error
                    font.family: theme.fontBody
                    font.pixelSize: 10
                    font.weight: Font.DemiBold
                    font.letterSpacing: 0.6
                }
                Text {
                    text: root.errorText
                    color: theme.textSoft
                    font.family: theme.fontMono
                    font.pixelSize: 11
                    wrapMode: Text.WrapAnywhere
                    Layout.fillWidth: true
                }
            }
        }

        Text {
            visible: root.errorText.length === 0
            text: root.r.tps > 0 && root.r.tps >= root.maxTps
                ? "Лучший результат. Стабильная выдача."
                : root.r.status === "done" ? "Результат выбранной модели."
                : root.r.status === "running" ? "Модель выполняется…"
                : "Модель ожидает запуска."
            color: theme.muted
            font.family: theme.fontBody
            font.pixelSize: 11
            wrapMode: Text.WordWrap
            Layout.fillWidth: true
        }

        Item { Layout.fillHeight: true }
    }
}
