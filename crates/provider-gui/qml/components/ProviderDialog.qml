import QtQuick
import QtQuick.Controls.Basic
import QtQuick.Layouts

Dialog {
    id: dialog

    // Caller sets editIndex to the provider index when editing; -1 for a new provider.
    property int editIndex: -1
    property bool attempted: false
    readonly property bool editMode: editIndex >= 0
    readonly property string errorText: attempted ? backend.errorMessage : ""

    function openForEdit(index, name, baseUrl) {
        editIndex = index
        attempted = false
        nameField.text = name || ""
        urlField.text = baseUrl || ""
        keyField.text = ""
        open()
    }

    function openForAdd() {
        editIndex = -1
        attempted = false
        nameField.text = ""
        urlField.text = ""
        keyField.text = ""
        open()
    }

    function submit() {
        var ok = editMode
            ? backend.updateProvider(editIndex, nameField.text, urlField.text, keyField.text)
            : backend.addProvider(nameField.text, urlField.text, keyField.text)
        attempted = true
        if (ok)
            close()
    }

    title: editMode ? "Изменить провайдера" : "Новый провайдер"
    modal: true
    focus: true
    closePolicy: Popup.CloseOnEscape
    width: 470
    padding: 22

    Overlay.modal: Rectangle { color: theme.overlay }

    enter: Transition {
        ParallelAnimation {
            NumberAnimation { property: "opacity"; from: 0; to: 1; duration: 180; easing.type: Easing.OutCubic }
            NumberAnimation { property: "scale"; from: 0.94; to: 1; duration: 200; easing.type: Easing.OutCubic }
        }
    }
    exit: Transition {
        ParallelAnimation {
            NumberAnimation { property: "opacity"; from: 1; to: 0; duration: 140; easing.type: Easing.OutCubic }
            NumberAnimation { property: "scale"; from: 1; to: 0.96; duration: 140; easing.type: Easing.OutCubic }
        }
    }

    background: Rectangle {
        radius: theme.radiusXl
        color: theme.surface
        border.width: 1
        border.color: theme.borderStrong
    }

    contentItem: ColumnLayout {
        spacing: 12

        RowLayout {
            Layout.fillWidth: true
            spacing: 8

            Text {
                text: dialog.title
                color: theme.text
                font.pixelSize: 17
                font.weight: Font.DemiBold
                Layout.fillWidth: true
            }

            AppButton {
                text: "✕"
                variant: "ghost"
                small: true
                implicitWidth: 32
                onClicked: dialog.close()
            }
        }

        Text {
            text: dialog.editMode ? "Оставьте поле API-ключа пустым, чтобы сохранить текущий ключ." : "Ключ будет сохранён в выбранном хранилище (JSON или keyring)."
            color: theme.textDim
            font.pixelSize: 12
            wrapMode: Text.WordWrap
            Layout.fillWidth: true
        }

        ColumnLayout {
            Layout.fillWidth: true
            Layout.topMargin: 2
            spacing: 5

            Text { text: "Имя"; color: theme.textMuted; font.pixelSize: 12 }
            StyledTextField {
                id: nameField
                placeholderText: "например, openrouter"
                Layout.fillWidth: true
                onAccepted: dialog.submit()
            }
        }

        ColumnLayout {
            Layout.fillWidth: true
            spacing: 5

            Text { text: "Base URL"; color: theme.textMuted; font.pixelSize: 12 }
            StyledTextField {
                id: urlField
                placeholderText: "https://api.example.com/v1"
                Layout.fillWidth: true
                onAccepted: dialog.submit()
            }
        }

        ColumnLayout {
            Layout.fillWidth: true
            spacing: 5

            Text {
                text: dialog.editMode ? "API-ключ (необязательно)" : "API-ключ"
                color: theme.textMuted
                font.pixelSize: 12
            }
            StyledTextField {
                id: keyField
                placeholderText: dialog.editMode ? "оставить прежний" : "sk-..."
                echoMode: TextInput.Password
                Layout.fillWidth: true
                invalid: dialog.errorText.length > 0
                onAccepted: dialog.submit()
            }
        }

        Rectangle {
            visible: dialog.errorText.length > 0
            Layout.fillWidth: true
            implicitHeight: errorLabel.implicitHeight + 18
            radius: theme.radiusSm
            color: Qt.rgba(theme.error.r, theme.error.g, theme.error.b, 0.1)
            border.width: 1
            border.color: Qt.rgba(theme.error.r, theme.error.g, theme.error.b, 0.4)

            Text {
                id: errorLabel
                anchors.fill: parent
                anchors.margins: 9
                text: dialog.errorText
                color: theme.error
                font.pixelSize: 12
                wrapMode: Text.WordWrap
            }
        }

        RowLayout {
            Layout.fillWidth: true
            Layout.topMargin: 6
            spacing: 10

            Item { Layout.fillWidth: true }

            AppButton {
                text: "Отмена"
                variant: "secondary"
                onClicked: dialog.close()
            }

            AppButton {
                text: dialog.editMode ? "Сохранить" : "Добавить"
                variant: "primary"
                onClicked: dialog.submit()
            }
        }
    }
}
