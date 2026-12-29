import QtQuick
import QtQuick.Layouts

// Правая док-панель формы провайдера (добавить / изменить), как на ref-providers.
Item {
    id: dialog

    property int editIndex: -1
    property bool active: false
    property bool attempted: false
    property bool showKey: false
    readonly property bool editMode: editIndex >= 0
    readonly property string errorText: attempted ? backend.errorMessage : ""

    function openForEdit(index, name, baseUrl) {
        editIndex = index
        attempted = false
        showKey = false
        nameField.text = name || ""
        urlField.text = baseUrl || ""
        keyField.text = ""
        active = true
        nameField.forceActiveFocus()
    }

    function openForAdd() {
        editIndex = -1
        attempted = false
        showKey = false
        nameField.text = ""
        urlField.text = ""
        keyField.text = ""
        active = true
        nameField.forceActiveFocus()
    }

    function cancel() {
        active = false
        editIndex = -1
        attempted = false
    }

    function submit() {
        var ok = editMode
            ? backend.updateProvider(editIndex, nameField.text, urlField.text, keyField.text)
            : backend.addProvider(nameField.text, urlField.text, keyField.text)
        attempted = true
        if (ok)
            cancel()
    }

    clip: true

    Rectangle {
        anchors.fill: parent
        color: theme.surface
    }

    Rectangle {
        anchors.left: parent.left
        anchors.top: parent.top
        anchors.bottom: parent.bottom
        width: 1
        color: theme.border
    }

    // Пустое состояние
    ColumnLayout {
        anchors.centerIn: parent
        width: Math.max(0, Math.min(parent.width - 48, 260))
        visible: opacity > 0.01
        opacity: dialog.active ? 0 : 1
        spacing: 8

        Behavior on opacity { NumberAnimation { duration: 180; easing.type: Easing.OutCubic } }

        AppIcon {
            source: "server"
            size: 26
            color: theme.muted
            Layout.alignment: Qt.AlignHCenter
        }
        Text {
            text: "Провайдер не выбран"
            color: theme.textSoft
            font.family: theme.fontBody
            font.pixelSize: 13
            font.weight: Font.DemiBold
            Layout.alignment: Qt.AlignHCenter
        }
        Text {
            text: "Выберите провайдера в списке для изменения или нажмите «Добавить провайдера»."
            color: theme.muted
            font.family: theme.fontBody
            font.pixelSize: 11
            horizontalAlignment: Text.AlignHCenter
            wrapMode: Text.WordWrap
            Layout.fillWidth: true
        }
    }

    // Форма
    ColumnLayout {
        anchors.fill: parent
        anchors.margins: 20
        visible: opacity > 0.01
        opacity: dialog.active ? 1 : 0
        spacing: 12

        Behavior on opacity { NumberAnimation { duration: 180; easing.type: Easing.OutCubic } }

        RowLayout {
            Layout.fillWidth: true
            spacing: 8

            Text {
                text: dialog.editMode ? "Изменить провайдера" : "Добавить провайдера"
                color: theme.cream
                font.family: theme.fontUi
                font.pixelSize: 19
                font.weight: Font.DemiBold
                elide: Text.ElideRight
                Layout.fillWidth: true
            }

            IconButton {
                iconSource: "x"
                iconSize: 15
                onClicked: dialog.cancel()
            }
        }

        Text {
            text: dialog.editMode
                ? "Оставьте поле API-ключа пустым, чтобы сохранить текущий ключ."
                : "Ключ будет сохранён в зашифрованной базе данных ~/.providertui/providertui.db."
            color: theme.muted
            font.family: theme.fontBody
            font.pixelSize: 11
            wrapMode: Text.WordWrap
            Layout.fillWidth: true
        }

        ColumnLayout {
            Layout.fillWidth: true
            Layout.topMargin: 2
            spacing: 4

            Text {
                text: "Имя"
                color: theme.muted
                font.family: theme.fontBody
                font.pixelSize: 10
                font.weight: Font.DemiBold
                font.letterSpacing: 0.6
            }
            StyledTextField {
                id: nameField
                placeholderText: "например, openrouter"
                Layout.fillWidth: true
                onAccepted: dialog.submit()
            }
        }

        ColumnLayout {
            Layout.fillWidth: true
            spacing: 4

            Text {
                text: "Base URL"
                color: theme.muted
                font.family: theme.fontBody
                font.pixelSize: 10
                font.weight: Font.DemiBold
                font.letterSpacing: 0.6
            }
            StyledTextField {
                id: urlField
                placeholderText: "https://api.example.com/v1"
                Layout.fillWidth: true
                onAccepted: dialog.submit()
            }
        }

        ColumnLayout {
            Layout.fillWidth: true
            spacing: 4

            Text {
                text: dialog.editMode ? "API-ключ (необязательно)" : "API-ключ"
                color: theme.muted
                font.family: theme.fontBody
                font.pixelSize: 10
                font.weight: Font.DemiBold
                font.letterSpacing: 0.6
            }

            RowLayout {
                Layout.fillWidth: true
                spacing: 6

                StyledTextField {
                    id: keyField
                    placeholderText: dialog.editMode ? "оставить прежний" : "sk-..."
                    echoMode: dialog.showKey ? TextInput.Normal : TextInput.Password
                    Layout.fillWidth: true
                    invalid: dialog.errorText.length > 0
                    onAccepted: dialog.submit()
                }

                IconButton {
                    iconSource: dialog.showKey ? "eye-off" : "eye"
                    iconSize: 16
                    implicitWidth: 34
                    implicitHeight: 34
                    onClicked: dialog.showKey = !dialog.showKey
                }
            }
        }

        PixelRect {
            visible: dialog.errorText.length > 0
            Layout.fillWidth: true
            Layout.preferredHeight: errorRow.implicitHeight + 14
            fillColor: theme.errorBg
            strokeColor: theme.error
            strokeWidth: 1
            cut: 6
            step: 3

            RowLayout {
                id: errorRow
                anchors.fill: parent
                anchors.leftMargin: 9
                anchors.rightMargin: 9
                anchors.topMargin: 6
                anchors.bottomMargin: 6
                spacing: 7

                AppIcon {
                    source: "circle-alert"
                    size: 14
                    color: theme.error
                    Layout.alignment: Qt.AlignVCenter
                }
                Text {
                    text: dialog.errorText
                    color: theme.error
                    font.family: theme.fontBody
                    font.pixelSize: 11
                    wrapMode: Text.WordWrap
                    Layout.fillWidth: true
                }
            }
        }

        Item { Layout.fillHeight: true }

        RowLayout {
            Layout.fillWidth: true
            spacing: 8

            AppButton {
                text: "Отмена"
                variant: "ghost"
                Layout.preferredWidth: 96
                onClicked: dialog.cancel()
            }

            AppButton {
                text: dialog.editMode ? "Сохранить" : "Добавить"
                iconSource: dialog.editMode ? "save" : "plus"
                variant: "primary"
                Layout.fillWidth: true
                onClicked: dialog.submit()
            }
        }
    }
}
