import QtQuick
import QtQuick.Layouts

GlassCard {
    id: root
    property var result: null

    readonly property var r: result || ({})
    readonly property string errorText: r.error || ""
    readonly property var metrics: result === null ? [] : [
        { label: "TTFT", value: theme.fmtMs(r.ttftMs) },
        { label: "Генерация", value: theme.fmtMs(r.generationMs) },
        { label: "Всего", value: theme.fmtMs(r.totalMs) },
        { label: "TPS", value: theme.fmtTps(r.tps) },
        { label: "Токены", value: String(r.tokens || 0) },
        { label: "Reasoning", value: String(r.reasoning || 0) },
        { label: "Prompt", value: String(r.promptTokens || 0) },
        { label: "Чанки", value: String(r.chunks || 0) },
        { label: "Поток", value: r.stream ? "да" : "нет" }
    ]

    visible: result !== null
    implicitHeight: body.implicitHeight + 30
    implicitWidth: 280

    ColumnLayout {
        id: body
        anchors.fill: parent
        anchors.margins: 13
        spacing: 8

        RowLayout {
            Layout.fillWidth: true
            spacing: 8
            Text {
                text: "Детали модели"
                color: theme.textMuted
                font.pixelSize: 11
                font.weight: Font.DemiBold
                Layout.fillWidth: true
            }
            StatusPill {
                status: root.r.status || "waiting"
                label: root.r.statusText || ""
            }
        }

        Text {
            text: (root.r.provider || "—") + " / " + (root.r.model || "—")
            color: theme.text
            font.pixelSize: 14
            font.weight: Font.DemiBold
            elide: Text.ElideRight
            Layout.fillWidth: true
        }

        GridLayout {
            Layout.fillWidth: true
            columns: 3
            columnSpacing: 16
            rowSpacing: 8

            Repeater {
                model: root.metrics
                ColumnLayout {
                    required property var modelData
                    spacing: 0
                    Text {
                        text: modelData.label
                        color: theme.textDim
                        font.pixelSize: 10
                    }
                    Text {
                        text: modelData.value
                        color: theme.text
                        font.pixelSize: 12
                        font.weight: Font.DemiBold
                    }
                }
            }
        }

        Text {
            visible: root.errorText.length > 0
            text: "Ошибка"
            color: theme.error
            font.pixelSize: 11
            font.weight: Font.DemiBold
        }

        StyledTextArea {
            visible: root.errorText.length > 0
            text: root.errorText
            readOnly: true
            selectByMouse: true
            implicitHeight: 80
            Layout.fillWidth: true
            Layout.fillHeight: true
            Layout.minimumHeight: 64
        }

        Item {
            visible: root.errorText.length === 0
            Layout.fillWidth: true
            Layout.fillHeight: true
        }
    }
}
