import QtQuick
import QtQuick.Controls.Basic
import QtQuick.Layouts
import "../components"

Item {
    id: page

    property int deleteIndex: -1
    property string deleteName: ""

    readonly property var providers: backend.providers
    readonly property int selectedCount: {
        var n = 0
        for (var i = 0; i < providers.length; i++)
            if (providers[i].selected)
                n++
        return n
    }
    readonly property bool allSelected: providers.length > 0 && selectedCount === providers.length

    function openAdd() {
        providerDialog.openForAdd()
    }

    function openEdit(index) {
        if (index < 0 || index >= providers.length)
            return
        var p = providers[index]
        providerDialog.openForEdit(index, p.name, p.baseUrl)
    }

    function askDelete(index) {
        if (index < 0 || index >= providers.length)
            return
        deleteIndex = index
        deleteName = providers[index].name
        confirmDelete.ask("Удалить провайдера?",
                          "Провайдер «" + deleteName + "» будет удалён вместе с сохранённым API-ключом.",
                          "Удалить")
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
                    text: "Провайдеры"
                    color: theme.text
                    font.pixelSize: 24
                    font.weight: Font.Bold
                }
                Text {
                    text: "OpenAI-совместимые API: адрес, ключ и участие в проверке"
                    color: theme.textMuted
                    font.pixelSize: 13
                }
            }

            AppButton {
                text: page.allSelected ? "Снять выбор" : "Выбрать все"
                variant: "secondary"
                enabled: page.providers.length > 0
                onClicked: backend.selectAllProviders(!page.allSelected)
            }

            AppButton {
                text: "+ Добавить провайдера"
                variant: "primary"
                onClicked: page.openAdd()
            }
        }

        RowLayout {
            Layout.fillWidth: true
            spacing: 8

            Rectangle {
                visible: page.providers.length > 0
                Layout.preferredWidth: statusDot.width + statusText.implicitWidth + 22
                Layout.preferredHeight: 26
                radius: 13
                color: theme.surfaceAlt
                border.width: 1
                border.color: theme.border

                RowLayout {
                    anchors.centerIn: parent
                    spacing: 6
                    Rectangle {
                        id: statusDot
                        Layout.preferredWidth: 7
                        Layout.preferredHeight: 7
                        radius: 3.5
                        color: page.selectedCount > 0 ? theme.success : theme.warning
                    }
                    Text {
                        id: statusText
                        text: "Выбрано " + page.selectedCount + " из " + page.providers.length
                        color: theme.textMuted
                        font.pixelSize: 12
                    }
                }
            }

            Text {
                visible: page.providers.length > 0
                text: "Нажмите на карточку, чтобы включить или исключить провайдера из проверки"
                color: theme.textDim
                font.pixelSize: 12
                elide: Text.ElideRight
                Layout.fillWidth: true
            }
        }

        ListView {
            id: providerList
            Layout.fillWidth: true
            Layout.fillHeight: true
            clip: true
            spacing: 8
            boundsBehavior: Flickable.StopAtBounds
            visible: page.providers.length > 0
            model: page.providers

            ScrollBar.vertical: ScrollBar {
                id: providerScroll
                policy: ScrollBar.AsNeeded
                contentItem: Rectangle {
                    implicitWidth: 6
                    radius: 3
                    color: theme.borderStrong
                    visible: providerScroll.size < 1.0
                }
            }

            add: Transition {
                ParallelAnimation {
                    NumberAnimation { property: "opacity"; from: 0; to: 1; duration: 220; easing.type: Easing.OutCubic }
                    NumberAnimation { property: "scale"; from: 0.97; to: 1; duration: 220; easing.type: Easing.OutCubic }
                }
            }
            remove: Transition {
                ParallelAnimation {
                    NumberAnimation { property: "opacity"; from: 1; to: 0; duration: 150; easing.type: Easing.OutCubic }
                    NumberAnimation { property: "scale"; from: 1; to: 0.97; duration: 150; easing.type: Easing.OutCubic }
                }
            }
            displaced: Transition {
                NumberAnimation { properties: "y"; duration: 220; easing.type: Easing.OutCubic }
            }

            delegate: GlassCard {
                id: card
                required property var modelData
                required property int index

                width: ListView.view.width
                height: 78
                cardColor: modelData.selected ? theme.surfaceAlt : theme.surface
                borderColor: hover.hovered ? theme.borderStrong : (modelData.selected ? Qt.rgba(theme.accent.r, theme.accent.g, theme.accent.b, 0.45) : theme.border)

                HoverHandler { id: hover }
                TapHandler {
                    onTapped: backend.toggleProvider(card.index, !card.modelData.selected)
                }

                RowLayout {
                    anchors.fill: parent
                    anchors.leftMargin: 14
                    anchors.rightMargin: 14
                    spacing: 12

                    Rectangle {
                        Layout.preferredWidth: 22
                        Layout.preferredHeight: 22
                        Layout.alignment: Qt.AlignVCenter
                        radius: 6
                        color: card.modelData.selected ? theme.accent : "transparent"
                        border.width: 1.5
                        border.color: card.modelData.selected ? theme.accent : theme.borderStrong

                        Behavior on color { ColorAnimation { duration: theme.durFast } }
                        Behavior on border.color { ColorAnimation { duration: theme.durFast } }

                        Text {
                            anchors.centerIn: parent
                            text: "✓"
                            color: "#ffffff"
                            font.pixelSize: 14
                            font.bold: true
                            opacity: card.modelData.selected ? 1 : 0
                            scale: card.modelData.selected ? 1 : 0.5
                            Behavior on opacity { NumberAnimation { duration: theme.durFast } }
                            Behavior on scale { NumberAnimation { duration: theme.durFast; easing.type: theme.easeOut } }
                        }
                    }

                    ColumnLayout {
                        Layout.fillWidth: true
                        Layout.minimumWidth: 100
                        Layout.alignment: Qt.AlignVCenter
                        spacing: 2

                        Text {
                            text: card.modelData.name
                            color: theme.text
                            font.pixelSize: 14
                            font.weight: Font.DemiBold
                            elide: Text.ElideRight
                            Layout.fillWidth: true
                        }
                        Text {
                            text: card.modelData.baseUrl
                            color: theme.textMuted
                            font.pixelSize: 12
                            elide: Text.ElideMiddle
                            Layout.fillWidth: true
                        }
                    }

                    Rectangle {
                        Layout.alignment: Qt.AlignVCenter
                        implicitWidth: keyLabel.implicitWidth + 20
                        implicitHeight: 26
                        radius: 7
                        color: theme.surfaceHigh
                        border.width: 1
                        border.color: theme.border

                        Text {
                            id: keyLabel
                            anchors.centerIn: parent
                            text: card.modelData.maskedKey && card.modelData.maskedKey.length > 0 ? card.modelData.maskedKey : "ключ не задан"
                            color: theme.textMuted
                            font.pixelSize: 11
                            font.family: "Consolas"
                        }
                    }

                    AppButton {
                        text: "Изменить"
                        variant: "secondary"
                        small: true
                        Layout.alignment: Qt.AlignVCenter
                        onClicked: page.openEdit(card.index)
                    }

                    AppButton {
                        text: "Удалить"
                        variant: "danger"
                        small: true
                        Layout.alignment: Qt.AlignVCenter
                        onClicked: page.askDelete(card.index)
                    }
                }
            }
        }

        GlassCard {
            Layout.fillWidth: true
            Layout.fillHeight: true
            visible: page.providers.length === 0
            implicitHeight: 240

            ColumnLayout {
                anchors.centerIn: parent
                spacing: 10

                Text {
                    text: "Провайдеры не добавлены"
                    color: theme.text
                    font.pixelSize: 18
                    font.weight: Font.DemiBold
                    Layout.alignment: Qt.AlignHCenter
                }
                Text {
                    text: "Добавьте OpenAI-совместимый провайдер: имя, Base URL и API-ключ."
                    color: theme.textMuted
                    font.pixelSize: 13
                    Layout.alignment: Qt.AlignHCenter
                }
                AppButton {
                    text: "+ Добавить провайдера"
                    variant: "primary"
                    Layout.alignment: Qt.AlignHCenter
                    Layout.topMargin: 4
                    onClicked: page.openAdd()
                }
            }
        }
    }

    ProviderDialog {
        id: providerDialog
        x: Math.round((page.width - width) / 2)
        y: Math.round((page.height - height) / 2)
    }

    ConfirmDialog {
        id: confirmDelete
        x: Math.round((page.width - width) / 2)
        y: Math.round((page.height - height) / 2)
        onConfirmed: {
            if (page.deleteIndex >= 0)
                backend.deleteProvider(page.deleteIndex)
            page.deleteIndex = -1
        }
    }
}
