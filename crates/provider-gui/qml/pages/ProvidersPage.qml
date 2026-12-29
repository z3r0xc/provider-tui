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
    readonly property int dockWidth: Math.max(300, Math.min(380, Math.round(page.width * 0.42)))
    readonly property bool compact: page.width < 850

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

    // Правая док-панель формы
    ProviderDialog {
        id: providerDialog
        z: 10
        anchors.top: parent.top
        anchors.right: parent.right
        anchors.bottom: parent.bottom
        width: page.dockWidth
    }

    // Левая область: список
    ColumnLayout {
        anchors.left: parent.left
        anchors.right: parent.right
        anchors.top: parent.top
        anchors.bottom: parent.bottom
        anchors.leftMargin: 24
        anchors.rightMargin: page.dockWidth + 16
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
                    text: "Провайдеры"
                    color: theme.cream
                    font.family: theme.fontUi
                    font.pixelSize: 32
                    font.weight: Font.Bold
                }
                Text {
                    text: "OpenAI-совместимые API: адрес, ключ и участие в проверке"
                    color: theme.muted
                    font.family: theme.fontBody
                    font.pixelSize: 12
                    wrapMode: Text.WordWrap
                    maximumLineCount: 2
                    elide: Text.ElideRight
                    Layout.fillWidth: true
                }
            }

            AppButton {
                visible: !page.compact
                text: page.allSelected ? "Снять выбор" : "Выбрать все"
                variant: "ghost"
                enabled: page.providers.length > 0
                onClicked: backend.selectAllProviders(!page.allSelected)
            }

            AppButton {
                visible: !page.compact
                text: "Добавить провайдера"
                iconSource: "plus"
                variant: "primary"
                onClicked: page.openAdd()
            }
        }

        RowLayout {
            Layout.fillWidth: true
            visible: page.compact
            spacing: 8

            Item { Layout.fillWidth: true }

            AppButton {
                small: true
                text: page.allSelected ? "Снять выбор" : "Выбрать все"
                variant: "ghost"
                enabled: page.providers.length > 0
                onClicked: backend.selectAllProviders(!page.allSelected)
            }

            AppButton {
                small: true
                text: "Добавить провайдера"
                iconSource: "plus"
                variant: "primary"
                onClicked: page.openAdd()
            }
        }

        RowLayout {
            Layout.fillWidth: true
            spacing: 10
            visible: page.providers.length > 0

            PixelRect {
                Layout.preferredWidth: selectLabel.implicitWidth + 26
                Layout.preferredHeight: 24
                fillColor: theme.surfaceHi
                strokeColor: theme.borderSoft
                strokeWidth: 1
                cut: 4
                step: 2

                RowLayout {
                    anchors.centerIn: parent
                    spacing: 6

                    Rectangle {
                        Layout.preferredWidth: 6
                        Layout.preferredHeight: 6
                        color: page.selectedCount > 0 ? theme.success : theme.warning
                    }
                    Text {
                        id: selectLabel
                        text: "Выбрано " + page.selectedCount + " из " + page.providers.length
                        color: theme.textSoft
                        font.family: theme.fontBody
                        font.pixelSize: 10
                    }
                }
            }

            Text {
                text: "Нажмите на карточку, чтобы включить или исключить провайдера из проверки"
                color: theme.dim
                font.family: theme.fontBody
                font.pixelSize: 11
                wrapMode: Text.WordWrap
                maximumLineCount: 2
                elide: Text.ElideRight
                Layout.fillWidth: true
            }
        }

        Item {
            Layout.fillWidth: true
            Layout.fillHeight: true

            ListView {
                id: providerList
                anchors.fill: parent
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
                        color: theme.borderStrong
                        visible: providerScroll.size < 1.0
                    }
                }

                add: Transition {
                    ParallelAnimation {
                        NumberAnimation { property: "opacity"; from: 0; to: 1; duration: 200; easing.type: Easing.OutCubic }
                        NumberAnimation { property: "y"; from: 12; to: 0; duration: 200; easing.type: Easing.OutCubic }
                    }
                }
                remove: Transition {
                    ParallelAnimation {
                        NumberAnimation { property: "opacity"; from: 1; to: 0; duration: 160; easing.type: Easing.OutCubic }
                        NumberAnimation { property: "scale"; from: 1; to: 0.98; duration: 160; easing.type: Easing.OutCubic }
                    }
                }
                displaced: Transition {
                    NumberAnimation { property: "y"; duration: 180; easing.type: theme.easeOut }
                }

                delegate: GlassCard {
                    id: card
                    required property var modelData
                    required property int index

                    readonly property bool showKey: width >= 470
                    readonly property bool showPill: width >= 390
                    readonly property color storageColor: backend.keyringMode === "keyring"
                        ? theme.success
                        : backend.keyringMode === "keyfile" ? theme.warning : theme.error

                    width: ListView.view.width
                    height: 76
                    cardColor: hover.hovered ? theme.surfaceHi : theme.surface
                    borderColor: hover.hovered ? theme.borderStrong : theme.border

                    HoverHandler { id: hover }

                    RowLayout {
                        anchors.fill: parent
                        anchors.leftMargin: 12
                        anchors.rightMargin: 10
                        spacing: 8

                        RowLayout {
                            Layout.fillWidth: true
                            Layout.fillHeight: true
                            spacing: 10

                            TapHandler {
                                onTapped: backend.toggleProvider(card.index, !card.modelData.selected)
                            }

                            // Кастомный stepped-чекбокс
                            PixelRect {
                                Layout.preferredWidth: 20
                                Layout.preferredHeight: 20
                                Layout.alignment: Qt.AlignVCenter
                                fillColor: card.modelData.selected ? theme.rose : "transparent"
                                strokeColor: card.modelData.selected ? theme.rose : theme.border
                                strokeWidth: 1
                                cut: 4
                                step: 2
                                Behavior on fillColor { ColorAnimation { duration: theme.durFast } }
                                Behavior on strokeColor { ColorAnimation { duration: theme.durFast } }

                                AppIcon {
                                    anchors.centerIn: parent
                                    source: "check"
                                    size: 13
                                    color: theme.creamInk
                                    visible: card.modelData.selected
                                }
                            }

                            // Плитка бренда
                            PixelRect {
                                Layout.preferredWidth: 40
                                Layout.preferredHeight: 40
                                Layout.alignment: Qt.AlignVCenter
                                fillColor: theme.surfaceHi
                                strokeColor: theme.borderSoft
                                strokeWidth: 1
                                cut: 6
                                step: 3

                                AppIcon {
                                    anchors.centerIn: parent
                                    source: theme.brandStem(card.modelData.brand, card.modelData.name)
                                    size: 22
                                    color: theme.cream
                                }
                            }

                            ColumnLayout {
                                Layout.fillWidth: true
                                Layout.minimumWidth: 60
                                Layout.alignment: Qt.AlignVCenter
                                spacing: 1

                                Text {
                                    text: card.modelData.name
                                    color: theme.cream
                                    font.family: theme.fontBody
                                    font.pixelSize: 13
                                    font.weight: Font.DemiBold
                                    elide: Text.ElideRight
                                    Layout.fillWidth: true
                                }
                                Text {
                                    text: card.modelData.baseUrl
                                    color: theme.muted
                                    font.family: theme.fontBody
                                    font.pixelSize: 11
                                    elide: Text.ElideMiddle
                                    Layout.fillWidth: true
                                }
                            }

                            // Маскированный ключ
                            PixelRect {
                                visible: card.showKey
                                Layout.alignment: Qt.AlignVCenter
                                Layout.preferredWidth: keyLabel.implicitWidth + 16
                                Layout.preferredHeight: 24
                                fillColor: theme.surfaceHi
                                strokeColor: theme.borderSoft
                                strokeWidth: 1
                                cut: 4
                                step: 2

                                Text {
                                    id: keyLabel
                                    anchors.centerIn: parent
                                    text: card.modelData.maskedKey && card.modelData.maskedKey.length > 0
                                        ? card.modelData.maskedKey
                                        : "ключ не задан"
                                    color: theme.textSoft
                                    font.family: theme.fontMono
                                    font.pixelSize: 10
                                }
                            }

                            // Статус хранения
                            PixelRect {
                                visible: card.showPill
                                Layout.alignment: Qt.AlignVCenter
                                Layout.preferredWidth: pillLabel.implicitWidth + 16
                                Layout.preferredHeight: 22
                                fillColor: backend.keyringMode === "keyring"
                                    ? theme.successBg
                                    : backend.keyringMode === "keyfile" ? theme.warningBg : theme.errorBg
                                strokeColor: theme.alpha(card.storageColor, 0.45)
                                strokeWidth: 1
                                cut: 4
                                step: 2

                                Text {
                                    id: pillLabel
                                    anchors.centerIn: parent
                                    text: backend.keyringMode === "keyring"
                                        ? "Хранилище ОС"
                                        : backend.keyringMode === "keyfile" ? "Файл ключа" : "Нет ключа"
                                    color: card.storageColor
                                    font.family: theme.fontBody
                                    font.pixelSize: 10
                                    font.weight: Font.DemiBold
                                }
                            }
                        }

                        IconButton {
                            iconSource: "pencil"
                            iconSize: 16
                            Layout.alignment: Qt.AlignVCenter
                            onClicked: page.openEdit(card.index)
                        }

                        IconButton {
                            iconSource: "trash-2"
                            iconSize: 16
                            variant: "danger"
                            Layout.alignment: Qt.AlignVCenter
                            onClicked: page.askDelete(card.index)
                        }
                    }
                }
            }

            // Пустое состояние
            ColumnLayout {
                anchors.centerIn: parent
                width: Math.max(0, Math.min(parent.width - 32, 360))
                visible: page.providers.length === 0
                spacing: 8

                AppIcon {
                    source: "server"
                    size: 28
                    color: theme.muted
                    Layout.alignment: Qt.AlignHCenter
                }
                Text {
                    text: "Провайдеры не добавлены"
                    color: theme.cream
                    font.family: theme.fontUi
                    font.pixelSize: 18
                    font.weight: Font.DemiBold
                    Layout.alignment: Qt.AlignHCenter
                }
                Text {
                    text: "Добавьте OpenAI-совместимый провайдер: имя, Base URL и API-ключ."
                    color: theme.muted
                    font.family: theme.fontBody
                    font.pixelSize: 12
                    horizontalAlignment: Text.AlignHCenter
                    wrapMode: Text.WordWrap
                    Layout.fillWidth: true
                }
                AppButton {
                    text: "Добавить провайдера"
                    iconSource: "plus"
                    variant: "primary"
                    Layout.alignment: Qt.AlignHCenter
                    Layout.topMargin: 4
                    onClicked: page.openAdd()
                }
            }
        }
    }

    ConfirmDialog {
        id: confirmDelete
        x: Math.round((page.width - width) / 2)
        y: Math.round((page.height - height) / 2)
        onConfirmed: {
            var idx = page.deleteIndex
            if (idx >= 0) {
                if (providerDialog.active) {
                    if (providerDialog.editIndex === idx)
                        providerDialog.cancel()
                    else if (providerDialog.editIndex > idx)
                        providerDialog.editIndex -= 1
                }
                backend.deleteProvider(idx)
            }
            page.deleteIndex = -1
        }
    }
}
