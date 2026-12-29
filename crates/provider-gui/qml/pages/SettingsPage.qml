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
        contentHeight: contentLayout.implicitHeight + 44
        clip: true
        boundsBehavior: Flickable.StopAtBounds

        ScrollBar.vertical: ScrollBar {
            id: settingsScroll
            policy: ScrollBar.AsNeeded
            contentItem: Rectangle {
                implicitWidth: 6
                radius: 3
                color: theme.borderStrong
                visible: settingsScroll.size < 1.0
            }
        }

        ColumnLayout {
            id: contentLayout
            x: 22
            y: 22
            width: flick.width - 44
            spacing: 14

            ColumnLayout {
                Layout.fillWidth: true
                spacing: 2

                Text {
                    text: "Настройки"
                    color: theme.text
                    font.pixelSize: 24
                    font.weight: Font.Bold
                }
                Text {
                    text: "Значения по умолчанию для запуска и параметры хранения"
                    color: theme.textMuted
                    font.pixelSize: 13
                }
            }

            // Launch defaults
            GlassCard {
                Layout.fillWidth: true
                implicitHeight: defaultsCol.implicitHeight + 34

                ColumnLayout {
                    id: defaultsCol
                    anchors.fill: parent
                    anchors.margins: 9
                    spacing: 8

                    Text {
                        text: "Параметры запуска по умолчанию"
                        color: theme.text
                        font.pixelSize: 14
                        font.weight: Font.DemiBold
                    }

                    RowLayout {
                        Layout.fillWidth: true
                        spacing: 12

                        ColumnLayout {
                            Layout.fillWidth: true
                            spacing: 4

                            Text { text: "Промпт"; color: theme.textMuted; font.pixelSize: 11 }
                            StyledTextArea {
                                id: promptField
                                Layout.fillWidth: true
                                implicitHeight: 62
                                placeholderText: "Текст запроса к моделям"
                            }
                        }

                        ColumnLayout {
                            Layout.fillWidth: true
                            spacing: 4

                            Text {
                                text: "Фильтры моделей (через запятую или с новой строки)"
                                color: theme.textMuted
                                font.pixelSize: 11
                                elide: Text.ElideRight
                                Layout.fillWidth: true
                            }
                            StyledTextArea {
                                id: filtersField
                                Layout.fillWidth: true
                                implicitHeight: 62
                                placeholderText: "например: gpt-4o, claude, llama"
                            }
                        }
                    }

                    RowLayout {
                        Layout.fillWidth: true
                        spacing: 10

                        ColumnLayout {
                            spacing: 4
                            Text { text: "Макс. токенов"; color: theme.textMuted; font.pixelSize: 11 }
                            StyledTextField {
                                id: maxTokensField
                                Layout.preferredWidth: 120
                                placeholderText: "128"
                                inputMethodHints: Qt.ImhDigitsOnly
                            }
                        }

                        ColumnLayout {
                            spacing: 4
                            Text { text: "Параллельно"; color: theme.textMuted; font.pixelSize: 11 }
                            StyledTextField {
                                id: concurrencyField
                                Layout.preferredWidth: 110
                                placeholderText: "3"
                                inputMethodHints: Qt.ImhDigitsOnly
                            }
                        }

                        ColumnLayout {
                            spacing: 4
                            Text { text: "Таймаут, с"; color: theme.textMuted; font.pixelSize: 11 }
                            StyledTextField {
                                id: timeoutField
                                Layout.preferredWidth: 110
                                placeholderText: "120"
                            }
                        }

                        Item { Layout.fillWidth: true }

                        AppButton {
                            text: "Сохранить"
                            variant: "primary"
                            Layout.alignment: Qt.AlignBottom
                            onClicked: page.saveForm()
                        }
                    }

                    Rectangle {
                        visible: page.errorText.length > 0
                        Layout.fillWidth: true
                        implicitHeight: saveError.implicitHeight + 14
                        radius: theme.radiusSm
                        color: Qt.rgba(theme.error.r, theme.error.g, theme.error.b, 0.1)
                        border.width: 1
                        border.color: Qt.rgba(theme.error.r, theme.error.g, theme.error.b, 0.4)

                        Text {
                            id: saveError
                            anchors.fill: parent
                            anchors.margins: 7
                            text: page.errorText
                            color: theme.error
                            font.pixelSize: 12
                            wrapMode: Text.WordWrap
                        }
                    }
                }
            }

            // Keyring
            GlassCard {
                Layout.fillWidth: true
                implicitHeight: keyringCol.implicitHeight + 34

                ColumnLayout {
                    id: keyringCol
                    anchors.fill: parent
                    anchors.margins: 9
                    spacing: 8

                    RowLayout {
                        Layout.fillWidth: true
                        spacing: 10

                        Text {
                            text: "Хранилище ключей"
                            color: theme.text
                            font.pixelSize: 14
                            font.weight: Font.DemiBold
                            Layout.fillWidth: true
                        }

                        Rectangle {
                            readonly property color modeColor: backend.keyringMode ? theme.success : theme.warning

                            implicitWidth: keyModeRow.implicitWidth + 20
                            implicitHeight: 26
                            radius: 13
                            color: Qt.rgba(modeColor.r, modeColor.g, modeColor.b, 0.12)
                            border.width: 1
                            border.color: Qt.rgba(modeColor.r, modeColor.g, modeColor.b, 0.4)

                            RowLayout {
                                id: keyModeRow
                                anchors.centerIn: parent
                                spacing: 6
                                Rectangle {
                                    Layout.preferredWidth: 7
                                    Layout.preferredHeight: 7
                                    radius: 3.5
                                    color: backend.keyringMode ? theme.success : theme.warning
                                }
                                Text {
                                    text: backend.keyringMode ? "Keyring" : "JSON (plaintext)"
                                    color: backend.keyringMode ? theme.success : theme.warning
                                    font.pixelSize: 12
                                    font.weight: Font.DemiBold
                                }
                            }
                        }
                    }

                    Text {
                        text: backend.keyringMode
                            ? "Ключи хранятся в системном хранилище ОС. В JSON-файле провайдеров ключи не сохраняются."
                            : "Ключи хранятся в JSON-файле провайдеров. Перенесите их в системное хранилище ОС."
                        color: theme.textMuted
                        font.pixelSize: 12
                        wrapMode: Text.WordWrap
                        Layout.fillWidth: true
                    }

                    RowLayout {
                        Layout.fillWidth: true
                        spacing: 10

                        AppButton {
                            text: "Перенести ключи в хранилище ОС"
                            variant: "secondary"
                            onClicked: backend.migrateKeys()
                        }

                        Text {
                            text: "После переноса ключи удаляются из JSON-файла."
                            color: theme.textDim
                            font.pixelSize: 11
                            elide: Text.ElideRight
                            Layout.fillWidth: true
                        }
                    }
                }
            }

            // Paths
            GlassCard {
                Layout.fillWidth: true
                implicitHeight: pathsCol.implicitHeight + 34

                ColumnLayout {
                    id: pathsCol
                    anchors.fill: parent
                    anchors.margins: 9
                    spacing: 10

                    Text {
                        text: "Пути к файлам"
                        color: theme.text
                        font.pixelSize: 14
                        font.weight: Font.DemiBold
                    }

                    ColumnLayout {
                        Layout.fillWidth: true
                        spacing: 4
                        Text { text: "Провайдеры (configPath)"; color: theme.textDim; font.pixelSize: 11 }
                        TextEdit {
                            text: backend.configPath
                            readOnly: true
                            selectByMouse: true
                            wrapMode: TextEdit.WrapAnywhere
                            color: theme.textMuted
                            selectionColor: theme.accent
                            selectedTextColor: "#ffffff"
                            font.family: "Consolas"
                            font.pixelSize: 11
                            Layout.fillWidth: true
                            Layout.preferredHeight: contentHeight
                        }
                    }

                    ColumnLayout {
                        Layout.fillWidth: true
                        spacing: 4
                        Text { text: "Настройки (settingsPath)"; color: theme.textDim; font.pixelSize: 11 }
                        TextEdit {
                            text: backend.settingsPath
                            readOnly: true
                            selectByMouse: true
                            wrapMode: TextEdit.WrapAnywhere
                            color: theme.textMuted
                            selectionColor: theme.accent
                            selectedTextColor: "#ffffff"
                            font.family: "Consolas"
                            font.pixelSize: 11
                            Layout.fillWidth: true
                            Layout.preferredHeight: contentHeight
                        }
                    }

                    ColumnLayout {
                        Layout.fillWidth: true
                        spacing: 4
                        Text { text: "История (historyPath)"; color: theme.textDim; font.pixelSize: 11 }
                        TextEdit {
                            text: backend.historyPath
                            readOnly: true
                            selectByMouse: true
                            wrapMode: TextEdit.WrapAnywhere
                            color: theme.textMuted
                            selectionColor: theme.accent
                            selectedTextColor: "#ffffff"
                            font.family: "Consolas"
                            font.pixelSize: 11
                            Layout.fillWidth: true
                            Layout.preferredHeight: contentHeight
                        }
                    }

                    Rectangle {
                        visible: page.latestMessage.length > 0
                        Layout.fillWidth: true
                        implicitHeight: msgText.implicitHeight + 16
                        radius: theme.radiusSm
                        color: backend.errorMessage.length > 0
                            ? Qt.rgba(theme.error.r, theme.error.g, theme.error.b, 0.1)
                            : Qt.rgba(theme.success.r, theme.success.g, theme.success.b, 0.1)
                        border.width: 1
                        border.color: backend.errorMessage.length > 0
                            ? Qt.rgba(theme.error.r, theme.error.g, theme.error.b, 0.4)
                            : Qt.rgba(theme.success.r, theme.success.g, theme.success.b, 0.35)

                        Text {
                            id: msgText
                            anchors.fill: parent
                            anchors.margins: 8
                            text: page.latestMessage
                            color: backend.errorMessage.length > 0 ? theme.error : theme.success
                            font.pixelSize: 12
                            wrapMode: Text.WordWrap
                        }
                    }
                }
            }
        }
    }
}
