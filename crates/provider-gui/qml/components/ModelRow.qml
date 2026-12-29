import QtQuick
import QtQuick.Layouts

Rectangle {
    id: root
    property var result: null
    property bool selected: false
    property real maxTps: 100
    signal activated()

    readonly property var r: result || ({})
    readonly property string status: r.status || "waiting"
    readonly property string errorText: r.error || ""
    readonly property bool isDone: status === "done"

    function caption() {
        if (errorText.length > 0)
            return ""
        if (status === "waiting")
            return "ожидает запуска"
        var parts = []
        if (r.ttftMs >= 0)
            parts.push("TTFT " + theme.fmtMs(r.ttftMs))
        if (r.generationMs >= 0)
            parts.push("ген " + theme.fmtMs(r.generationMs))
        if (r.tokens > 0)
            parts.push("токенов " + r.tokens + (r.reasoning > 0 ? " (+" + r.reasoning + " reasoning)" : ""))
        if (r.promptTokens > 0)
            parts.push("prompt " + r.promptTokens)
        if (status === "running" && r.chunks > 0)
            parts.push("чанков " + r.chunks)
        return parts.join(" · ")
    }

    implicitHeight: 58
    radius: theme.radiusSm + 2
    color: selected ? theme.surfaceHigh : hover.hovered ? theme.surfaceAlt : theme.surface
    border.width: 1
    border.color: selected ? theme.accent : hover.hovered ? theme.borderStrong : theme.border

    Behavior on color { ColorAnimation { duration: theme.durFast } }
    Behavior on border.color { ColorAnimation { duration: theme.durFast } }

    HoverHandler { id: hover }
    TapHandler { onTapped: root.activated() }

    RowLayout {
        anchors.fill: parent
        anchors.leftMargin: 12
        anchors.rightMargin: 12
        spacing: 10

        StatusPill {
            status: root.status
            label: root.r.statusText || ""
            Layout.preferredWidth: 112
            Layout.maximumWidth: 112
            Layout.alignment: Qt.AlignVCenter
        }

        ColumnLayout {
            Layout.fillWidth: true
            Layout.minimumWidth: 70
            Layout.alignment: Qt.AlignVCenter
            spacing: 1

            Text {
                text: root.r.model || "—"
                color: theme.text
                font.pixelSize: 13
                font.weight: Font.DemiBold
                elide: Text.ElideRight
                Layout.fillWidth: true
            }

            Text {
                visible: root.errorText.length > 0
                text: root.errorText
                color: theme.error
                font.pixelSize: 11
                elide: Text.ElideRight
                Layout.fillWidth: true
            }

            Text {
                visible: root.errorText.length === 0 && caption().length > 0
                text: caption()
                color: theme.textMuted
                font.pixelSize: 11
                elide: Text.ElideRight
                Layout.fillWidth: true
            }
        }

        ColumnLayout {
            Layout.preferredWidth: 92
            Layout.alignment: Qt.AlignVCenter
            spacing: 4

            RowLayout {
                Layout.fillWidth: true
                spacing: 4
                Text {
                    text: "TPS"
                    color: theme.textDim
                    font.pixelSize: 10
                }
                Item { Layout.fillWidth: true }
                Text {
                    text: theme.fmtTps(root.r.tps)
                    color: root.isDone ? theme.accent : theme.textMuted
                    font.pixelSize: 12
                    font.weight: Font.DemiBold
                }
            }

            Rectangle {
                Layout.preferredWidth: 92
                Layout.preferredHeight: 5
                radius: 2.5
                color: theme.surfaceHigh

                Rectangle {
                    height: parent.height
                    radius: 2.5
                    color: root.isDone ? theme.accent : theme.running
                    width: parent.width * Math.max(0, Math.min(1, (root.r.tps > 0 ? root.r.tps : 0) / Math.max(1, root.maxTps)))
                    Behavior on width { NumberAnimation { duration: 360; easing.type: Easing.OutCubic } }
                    Behavior on color { ColorAnimation { duration: theme.durFast } }
                }
            }
        }
    }
}
