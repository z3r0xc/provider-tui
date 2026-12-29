import QtQuick
import QtQuick.Layouts

// Строка таблицы результатов: модель, статус, метрики, TPS с мини-полосой скорости.
Item {
    id: root
    property var result: null
    property bool selected: false
    property real maxTps: 100
    property bool showGen: true
    property bool showTokens: true
    property bool showReasoning: true
    property real colStatus: 88
    property real colTtft: 54
    property real colGen: 60
    property real colTokens: 44
    property real colReasoning: 64
    property real colTps: 74
    signal activated()

    readonly property var r: result || ({})
    readonly property string status: r.status || "waiting"
    readonly property string errorText: r.error || ""
    readonly property bool isDone: status === "done"
    readonly property bool isError: status === "error"

    implicitHeight: isError && errorText.length > 0 ? 46 : 38

    Rectangle {
        anchors.fill: parent
        color: root.selected ? theme.alpha(theme.surfaceRose, 0.8)
            : root.isError ? theme.alpha(theme.errorBg, 0.55)
            : hover.hovered ? theme.surfaceHi
            : "transparent"
        Behavior on color { ColorAnimation { duration: theme.durFast } }
    }

    Rectangle {
        anchors.left: parent.left
        anchors.top: parent.top
        anchors.bottom: parent.bottom
        width: 3
        color: theme.rose
        visible: root.selected
    }

    Rectangle {
        anchors.left: parent.left
        anchors.right: parent.right
        anchors.bottom: parent.bottom
        height: 1
        color: theme.borderSoft
        opacity: 0.7
    }

    HoverHandler { id: hover }
    TapHandler { onTapped: root.activated() }

    RowLayout {
        anchors.fill: parent
        anchors.leftMargin: 12
        anchors.rightMargin: 12
        spacing: 8

        ColumnLayout {
            Layout.fillWidth: true
            Layout.minimumWidth: 70
            Layout.alignment: Qt.AlignVCenter
            spacing: 0

            RowLayout {
                Layout.fillWidth: true
                spacing: 6

                AppIcon {
                    source: root.r.modelBrand && root.r.modelBrand !== "server"
                        ? "brand-" + root.r.modelBrand
                        : "cpu"
                    size: 16
                    color: root.selected ? theme.cream : root.isError ? theme.error : theme.textSoft
                    Layout.alignment: Qt.AlignVCenter
                }
                Text {
                    text: root.r.model || "—"
                    color: root.isError ? theme.error : theme.text
                    font.family: theme.fontBody
                    font.pixelSize: 12
                    font.weight: Font.DemiBold
                    elide: Text.ElideRight
                    Layout.fillWidth: true
                }
            }
            Text {
                visible: root.errorText.length > 0
                text: root.errorText
                color: theme.alpha(theme.error, 0.85)
                font.family: theme.fontMono
                font.pixelSize: 10
                elide: Text.ElideRight
                Layout.fillWidth: true
            }
        }

        Item {
            Layout.preferredWidth: root.colStatus
            Layout.preferredHeight: 20
            Layout.alignment: Qt.AlignVCenter

            StatusPill {
                anchors.left: parent.left
                anchors.verticalCenter: parent.verticalCenter
                status: root.status
                label: root.r.statusText || ""
                width: Math.min(implicitWidth, root.colStatus)
            }
        }

        Text {
            Layout.preferredWidth: root.colTtft
            Layout.alignment: Qt.AlignVCenter
            text: theme.fmtMs(root.r.ttftMs)
            color: theme.textSoft
            font.family: theme.fontMono
            font.pixelSize: 10
            elide: Text.ElideRight
        }

        Text {
            visible: root.showGen
            Layout.preferredWidth: root.colGen
            Layout.alignment: Qt.AlignVCenter
            text: theme.fmtMs(root.r.generationMs)
            color: theme.textSoft
            font.family: theme.fontMono
            font.pixelSize: 10
            elide: Text.ElideRight
        }

        Text {
            visible: root.showTokens
            Layout.preferredWidth: root.colTokens
            Layout.alignment: Qt.AlignVCenter
            text: root.r.tokens > 0 ? String(root.r.tokens) : "—"
            color: theme.textSoft
            font.family: theme.fontMono
            font.pixelSize: 10
            elide: Text.ElideRight
        }

        Text {
            visible: root.showReasoning
            Layout.preferredWidth: root.colReasoning
            Layout.alignment: Qt.AlignVCenter
            text: root.r.reasoning > 0 ? String(root.r.reasoning) : "—"
            color: theme.textSoft
            font.family: theme.fontMono
            font.pixelSize: 10
            elide: Text.ElideRight
        }

        ColumnLayout {
            Layout.preferredWidth: root.colTps
            Layout.alignment: Qt.AlignVCenter
            spacing: 3

            Text {
                text: theme.fmtTps(root.r.tps)
                color: root.isDone ? theme.cream : theme.muted
                font.family: theme.fontMono
                font.pixelSize: 11
                font.weight: root.isDone ? Font.DemiBold : Font.Normal
                elide: Text.ElideRight
                Layout.fillWidth: true
            }

            Rectangle {
                Layout.preferredWidth: Math.max(24, Math.min(52, root.colTps - 10))
                Layout.preferredHeight: 3
                color: theme.surfaceHi

                Rectangle {
                    height: parent.height
                    color: root.isDone ? theme.rose : theme.roseDim
                    width: parent.width * Math.max(0, Math.min(1, (root.r.tps > 0 ? root.r.tps : 0) / Math.max(1, root.maxTps)))
                    Behavior on width { NumberAnimation { duration: 300; easing.type: theme.easeOut } }
                }
            }
        }
    }
}
