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
    padding: 20

    Overlay.modal: Rectangle {
        color: theme.overlay
    }

    enter: Transition {
        ParallelAnimation {
            NumberAnimation { property: "opacity"; from: 0; to: 1; duration: 180; easing.type: Easing.OutCubic }
            NumberAnimation { property: "scale"; from: 0.96; to: 1; duration: 180; easing.type: Easing.OutCubic }
        }
    }
    exit: Transition {
        ParallelAnimation {
            NumberAnimation { property: "opacity"; from: 1; to: 0; duration: 140; easing.type: Easing.OutCubic }
            NumberAnimation { property: "scale"; from: 1; to: 0.97; duration: 140; easing.type: Easing.OutCubic }
        }
    }

    background: PixelRect {
        fillColor: theme.surface
        strokeColor: theme.borderStrong
        strokeWidth: 1
        cut: 10
        step: 5
    }

    contentItem: ColumnLayout {
        spacing: 12

        RowLayout {
            Layout.fillWidth: true
            spacing: 8

            AppIcon {
                source: "circle-alert"
                size: 18
                color: theme.error
                Layout.alignment: Qt.AlignTop
            }
            Text {
                text: dialog.heading
                color: theme.cream
                font.family: theme.fontUi
                font.pixelSize: 17
                font.weight: Font.DemiBold
                wrapMode: Text.WordWrap
                Layout.fillWidth: true
            }
        }

        Text {
            text: dialog.message
            color: theme.textSoft
            font.family: theme.fontBody
            font.pixelSize: 12
            wrapMode: Text.WordWrap
            Layout.fillWidth: true
            Layout.leftMargin: 26
        }

        RowLayout {
            Layout.fillWidth: true
            Layout.topMargin: 6
            spacing: 8

            Item { Layout.fillWidth: true }

            AppButton {
                text: "Отмена"
                variant: "ghost"
                onClicked: dialog.close()
            }

            AppButton {
                text: dialog.confirmText
                iconSource: "trash-2"
                variant: "danger"
                onClicked: {
                    dialog.close()
                    dialog.confirmed()
                }
            }
        }
    }
}
