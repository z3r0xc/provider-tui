import QtQuick
import QtQuick.Controls.Basic
import QtQuick.Layouts

Dialog {
    id: dialog

    property string heading: "Подтверждение"
    property string message: ""
    property string confirmText: "Удалить"
    signal confirmed()

    function ask(title, text, buttonText) {
        heading = title
        message = text
        confirmText = buttonText || "Удалить"
        open()
    }

    modal: true
    focus: true
    closePolicy: Popup.CloseOnEscape
    width: 420
    padding: 22

    Overlay.modal: Rectangle { color: theme.overlay }

    enter: Transition {
        ParallelAnimation {
            NumberAnimation { property: "opacity"; from: 0; to: 1; duration: 170; easing.type: Easing.OutCubic }
            NumberAnimation { property: "scale"; from: 0.94; to: 1; duration: 190; easing.type: Easing.OutCubic }
        }
    }
    exit: Transition {
        ParallelAnimation {
            NumberAnimation { property: "opacity"; from: 1; to: 0; duration: 130; easing.type: Easing.OutCubic }
            NumberAnimation { property: "scale"; from: 1; to: 0.96; duration: 130; easing.type: Easing.OutCubic }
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

        Text {
            text: dialog.heading
            color: theme.text
            font.pixelSize: 16
            font.weight: Font.DemiBold
            Layout.fillWidth: true
        }

        Text {
            text: dialog.message
            color: theme.textMuted
            font.pixelSize: 13
            wrapMode: Text.WordWrap
            Layout.fillWidth: true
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
                text: dialog.confirmText
                variant: "danger"
                onClicked: {
                    dialog.close()
                    dialog.confirmed()
                }
            }
        }
    }
}
