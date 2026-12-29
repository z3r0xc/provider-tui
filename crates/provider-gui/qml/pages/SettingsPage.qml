import QtQuick
import QtQuick.Controls.Basic
import QtQuick.Layouts
import "../components"

Item {
    id: page

    property bool attemptedSave: false
    readonly property string errorText: attemptedSave ? backend.errorMessage : ""
    readonly property string latestMessage: backend.errorMessage.length > 0 ? backend.errorMessage : backend.statusMessage

    function saveForm() {
        var mt = parseInt(maxTokensField.text, 10)
        var cc = parseInt(concurrencyField.text, 10)
        var to = parseFloat(String(timeoutField.text).replace(",", "."))
        if (!isFinite(mt))
            mt = 0
        if (!isFinite(cc))
            cc = 0
        if (!isFinite(to))
            to = 0
        var ok = backend.saveSettings(filtersField.text, promptField.text, mt, cc, to)
        attemptedSave = !ok
        return ok
    }

    Component.onCompleted: {
        var s = backend.settings || ({})
        promptField.text = s.prompt || ""
        filtersField.text = (s.filters || []).join(", ")
        maxTokensField.text = String(s.maxTokens || 128)
        concurrencyField.text = String(s.concurrency || 3)
        timeoutField.text = String(s.timeoutSecs || 120)
    }

    Flickable {
        id: flick
        anchors.fill: parent
        contentWidth: width
        contentHeight: contentLayout.implicitHeight + 36
        clip: true
        boundsBehavior: Flickable.StopAtBounds

        ScrollBar.vertical: ScrollBar {
            id: settingsScroll
            policy: ScrollBar.AsNeeded
            contentItem: Rectangle {
                implicitWidth: 6
                color: theme.borderStrong
                visible: settingsScroll.size < 1.0
            }
        }

        ColumnLayout {
            id: contentLayout
            x: 24
            y: 18
            width: flick.width - 48
            spacing: 12

            ColumnLayout {
                Layout.fillWidth: true
                spacing: 1

                Text {
                    text: "Настройки"
                    color: theme.cream
                    font.family: theme.fontUi
                    font.pixelSize: 32
                    font.weight: Font.Bold
                }
                Text {
                    text: "Значения по умолчанию для запуска и параметры хранения"
                    color: theme.muted
                    font.family: theme.fontBody
                    font.pixelSize: 12
                    elide: Text.ElideRight
                    Layout.fillWidth: true
                }
            }

            // ── Параметры запуска ───────────────────────────────────────────
            GlassCard {
                Layout.fillWidth: true
                implicitHeight: defaultsCol.implicitHeight + 32

                ColumnLayout {
                    id: defaultsCol
                    anchors.fill: parent
                    anchors.margins: 16
                    spacing: 10

                    Text {
                        text: "Параметры запуска по умолчанию"
                        color: theme.cream
                        font.family: theme.fontUi
                        font.pixelSize: 15
                        font.weight: Font.DemiBold
                    }

                    RowLayout {
                        Layout.fillWidth: true
                        spacing: 12

                        ColumnLayout {
                            Layout.fillWidth: true
                            spacing: 4

                            Text {
                                text: "Промпт"
                                color: theme.muted
                                font.family: theme.fontBody
                                font.pixelSize: 10
                                font.weight: Font.DemiBold
                                font.letterSpacing: 0.6
                            }
                            StyledTextArea {
                                id: promptField
                                Layout.fillWidth: true
                                implicitHeight: 84
                                placeholderText: "Текст запроса к моделям"
                            }
                        }

                        ColumnLayout {
                            Layout.fillWidth: true
                            spacing: 4

                            Text {
                                text: "Фильтры моделей (через запятую или с новой строки)"
                                color: theme.muted
                                font.family: theme.fontBody
                                font.pixelSize: 10
                                font.weight: Font.DemiBold
                                font.letterSpacing: 0.6
                                elide: Text.ElideRight
                                Layout.fillWidth: true
                            }
                            StyledTextArea {
                                id: filtersField
                                Layout.fillWidth: true
                                implicitHeight: 84
                                placeholderText: "например: gpt-4o, claude, llama"
                            }
                        }
                    }

                    RowLayout {
                        Layout.fillWidth: true
                        spacing: 12

                        ColumnLayout {
                            spacing: 4
                            Text {
                                text: "Макс. токенов"
                                color: theme.muted
                                font.family: theme.fontBody
                                font.pixelSize: 10
                                font.weight: Font.DemiBold
                                font.letterSpacing: 0.6
                            }
                            StyledTextField {
                                id: maxTokensField
                                Layout.preferredWidth: 120
                                placeholderText: "128"
                                inputMethodHints: Qt.ImhDigitsOnly
                            }
                        }

                        ColumnLayout {
                            spacing: 4
                            Text {
                                text: "Параллельно"
                                color: theme.muted
                                font.family: theme.fontBody
                                font.pixelSize: 10
                                font.weight: Font.DemiBold
                                font.letterSpacing: 0.6
                            }
                            StyledTextField {
                                id: concurrencyField
                                Layout.preferredWidth: 110
                                placeholderText: "3"
                                inputMethodHints: Qt.ImhDigitsOnly
                            }
                        }

                        ColumnLayout {
                            spacing: 4
                            Text {
                                text: "Таймаут, с"
                                color: theme.muted
                                font.family: theme.fontBody
                                font.pixelSize: 10
                                font.weight: Font.DemiBold
                                font.letterSpacing: 0.6
                            }
                            StyledTextField {
                                id: timeoutField
                                Layout.preferredWidth: 110
                                placeholderText: "120"
                            }
                        }

                        Item { Layout.fillWidth: true }

                        AppButton {
                            text: "Сохранить"
                            iconSource: "save"
                            variant: "primary"
                            Layout.alignment: Qt.AlignBottom
                            onClicked: page.saveForm()
                        }
                    }

                    PixelRect {
                        visible: page.errorText.length > 0
                        Layout.fillWidth: true
                        Layout.preferredHeight: saveError.implicitHeight + 16
                        fillColor: theme.errorBg
                        strokeColor: theme.error
                        strokeWidth: 1
                        cut: 6
                        step: 3

                        Text {
                            id: saveError
                            anchors.fill: parent
                            anchors.margins: 8
                            text: page.errorText
                            color: theme.error
                            font.family: theme.fontBody
                            font.pixelSize: 12
                            wrapMode: Text.WordWrap
                        }
                    }
                }
            }

            // ── Хранилище ключей ────────────────────────────────────────────
            GlassCard {
                Layout.fillWidth: true
                implicitHeight: keyringCol.implicitHeight + 32

                ColumnLayout {
                    id: keyringCol
                    anchors.fill: parent
                    anchors.margins: 16
                    spacing: 9

                    RowLayout {
                        Layout.fillWidth: true
                        spacing: 10

                        Text {
                            text: "Хранилище ключей"
                            color: theme.cream
                            font.family: theme.fontUi
                            font.pixelSize: 15
                            font.weight: Font.DemiBold
                            Layout.fillWidth: true
                        }

                        PixelRect {
                            readonly property color modeColor: backend.keyringMode ? theme.success : theme.warning

                            Layout.preferredWidth: keyModeRow.implicitWidth + 20
                            Layout.preferredHeight: 22
                            fillColor: backend.keyringMode ? theme.successBg : theme.warningBg
                            strokeColor: theme.alpha(modeColor, 0.45)
                            strokeWidth: 1
                            cut: 4
                            step: 2
                            Behavior on fillColor { ColorAnimation { duration: theme.durFast } }

                            RowLayout {
                                id: keyModeRow
                                anchors.centerIn: parent
                                spacing: 6

                                Rectangle {
                                    Layout.preferredWidth: 6
                                    Layout.preferredHeight: 6
                                    color: backend.keyringMode ? theme.success : theme.warning
                                }
                                Text {
                                    text: backend.keyringMode ? "Keyring" : "JSON (plaintext)"
                                    color: backend.keyringMode ? theme.success : theme.warning
                                    font.family: theme.fontBody
                                    font.pixelSize: 10
                                    font.weight: Font.DemiBold
                                }
                            }
                        }
                    }

                    Text {
                        text: backend.keyringMode
                            ? "Ключи хранятся в системном хранилище ОС. В JSON-файле провайдеров ключи не сохраняются."
                            : "Ключи хранятся в JSON-файле провайдеров. Перенесите их в системное хранилище ОС."
                        color: theme.muted
                        font.family: theme.fontBody
                        font.pixelSize: 12
                        wrapMode: Text.WordWrap
                        Layout.fillWidth: true
                    }

                    RowLayout {
                        Layout.fillWidth: true
                        spacing: 10

                        AppButton {
                            text: "Перенести ключи в хранилище ОС"
                            iconSource: "key-round"
                            variant: "secondary"
                            onClicked: backend.migrateKeys()
                        }

                        Text {
                            text: "После переноса ключи удаляются из JSON-файла."
                            color: theme.dim
                            font.family: theme.fontBody
                            font.pixelSize: 11
                            elide: Text.ElideRight
                            Layout.fillWidth: true
                        }
                    }
                }
            }

            // ── Пути к файлам ───────────────────────────────────────────────
            GlassCard {
                Layout.fillWidth: true
                implicitHeight: pathsCol.implicitHeight + 32

                ColumnLayout {
                    id: pathsCol
                    anchors.fill: parent
                    anchors.margins: 16
                    spacing: 10

                    Text {
                        text: "Пути к файлам"
                        color: theme.cream
                        font.family: theme.fontUi
                        font.pixelSize: 15
                        font.weight: Font.DemiBold
                    }

                    ColumnLayout {
                        Layout.fillWidth: true
                        spacing: 4

                        Text {
                            text: "Провайдеры (configPath)"
                            color: theme.muted
                            font.family: theme.fontBody
                            font.pixelSize: 10
                            font.weight: Font.DemiBold
                            font.letterSpacing: 0.6
                        }
                        PixelRect {
                            Layout.fillWidth: true
                            Layout.preferredHeight: configEdit.contentHeight + 16
                            fillColor: theme.surfaceHi
                            strokeColor: theme.borderSoft
                            strokeWidth: 1
                            cut: 6
                            step: 3

                            TextEdit {
                                id: configEdit
                                anchors.left: parent.left
                                anchors.right: parent.right
                                anchors.top: parent.top
                                anchors.margins: 8
                                text: backend.configPath
                                readOnly: true
                                selectByMouse: true
                                wrapMode: TextEdit.WrapAnywhere
                                color: theme.textSoft
                                selectionColor: theme.roseDim
                                selectedTextColor: theme.text
                                font.family: theme.fontMono
                                font.pixelSize: 11
                            }
                        }
                    }

                    ColumnLayout {
                        Layout.fillWidth: true
                        spacing: 4

                        Text {
                            text: "Настройки (settingsPath)"
                            color: theme.muted
                            font.family: theme.fontBody
                            font.pixelSize: 10
                            font.weight: Font.DemiBold
                            font.letterSpacing: 0.6
                        }
                        PixelRect {
                            Layout.fillWidth: true
                            Layout.preferredHeight: settingsEdit.contentHeight + 16
                            fillColor: theme.surfaceHi
                            strokeColor: theme.borderSoft
                            strokeWidth: 1
                            cut: 6
                            step: 3

                            TextEdit {
                                id: settingsEdit
                                anchors.left: parent.left
                                anchors.right: parent.right
                                anchors.top: parent.top
                                anchors.margins: 8
                                text: backend.settingsPath
                                readOnly: true
                                selectByMouse: true
                                wrapMode: TextEdit.WrapAnywhere
                                color: theme.textSoft
                                selectionColor: theme.roseDim
                                selectedTextColor: theme.text
                                font.family: theme.fontMono
                                font.pixelSize: 11
                            }
                        }
                    }

                    ColumnLayout {
                        Layout.fillWidth: true
                        spacing: 4

                        Text {
                            text: "История (historyPath)"
                            color: theme.muted
                            font.family: theme.fontBody
                            font.pixelSize: 10
                            font.weight: Font.DemiBold
                            font.letterSpacing: 0.6
                        }
                        PixelRect {
                            Layout.fillWidth: true
                            Layout.preferredHeight: historyEdit.contentHeight + 16
                            fillColor: theme.surfaceHi
                            strokeColor: theme.borderSoft
                            strokeWidth: 1
                            cut: 6
                            step: 3

                            TextEdit {
                                id: historyEdit
                                anchors.left: parent.left
                                anchors.right: parent.right
                                anchors.top: parent.top
                                anchors.margins: 8
                                text: backend.historyPath
                                readOnly: true
                                selectByMouse: true
                                wrapMode: TextEdit.WrapAnywhere
                                color: theme.textSoft
                                selectionColor: theme.roseDim
                                selectedTextColor: theme.text
                                font.family: theme.fontMono
                                font.pixelSize: 11
                            }
                        }
                    }

                    PixelRect {
                        visible: page.latestMessage.length > 0
                        Layout.fillWidth: true
                        Layout.preferredHeight: msgText.implicitHeight + 16
                        fillColor: backend.errorMessage.length > 0 ? theme.errorBg : theme.successBg
                        strokeColor: theme.alpha(backend.errorMessage.length > 0 ? theme.error : theme.success, 0.6)
                        strokeWidth: 1
                        cut: 6
                        step: 3

                        Text {
                            id: msgText
                            anchors.fill: parent
                            anchors.margins: 8
                            text: page.latestMessage
                            color: backend.errorMessage.length > 0 ? theme.error : theme.success
                            font.family: theme.fontBody
                            font.pixelSize: 12
                            wrapMode: Text.WordWrap
                        }
                    }
                }
            }
        }
    }
}
