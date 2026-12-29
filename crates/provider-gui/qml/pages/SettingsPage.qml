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

            // ── Хранилище ───────────────────────────────────────────────────
            GlassCard {
                Layout.fillWidth: true
                implicitHeight: storageCol.implicitHeight + 32

                ColumnLayout {
                    id: storageCol
                    anchors.fill: parent
                    anchors.margins: 16
                    spacing: 10

                    RowLayout {
                        Layout.fillWidth: true
                        spacing: 10

                        Text {
                            text: "Хранилище"
                            color: theme.cream
                            font.family: theme.fontUi
                            font.pixelSize: 15
                            font.weight: Font.DemiBold
                            Layout.fillWidth: true
                        }

                        PixelRect {
                            id: keyModeBadge
                            readonly property bool inKeyring: backend.keyringMode === "keyring"
                            readonly property bool inKeyfile: backend.keyringMode === "keyfile"
                            readonly property color modeColor: inKeyring
                                ? theme.success
                                : inKeyfile ? theme.warning : theme.error

                            Layout.preferredWidth: keyModeRow.implicitWidth + 20
                            Layout.preferredHeight: 22
                            fillColor: inKeyring
                                ? theme.successBg
                                : inKeyfile ? theme.warningBg : theme.errorBg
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
                                    color: keyModeBadge.modeColor
                                }
                                Text {
                                    text: keyModeBadge.inKeyring
                                        ? "Хранилище ОС"
                                        : keyModeBadge.inKeyfile ? "Файл ключа" : "Недоступно"
                                    color: keyModeBadge.modeColor
                                    font.family: theme.fontBody
                                    font.pixelSize: 10
                                    font.weight: Font.DemiBold
                                }
                            }
                        }
                    }

                    Text {
                        text: backend.keyringMode === "keyring"
                            ? "Провайдеры, API-ключи, настройки и история хранятся в одном зашифрованном файле SQLite. Ключ шифрования — в системном хранилище ОС."
                            : backend.keyringMode === "keyfile"
                                ? "Провайдеры, API-ключи, настройки и история хранятся в одном зашифрованном файле SQLite. Ключ шифрования лежит в файле рядом с БД: ключ рядом с БД не защищает от доступа к диску — перенесите его в хранилище ОС."
                                : "Не удалось получить доступ к ключу шифрования базы данных."
                        color: theme.muted
                        font.family: theme.fontBody
                        font.pixelSize: 12
                        wrapMode: Text.WordWrap
                        Layout.fillWidth: true
                    }

                    ColumnLayout {
                        Layout.fillWidth: true
                        spacing: 4

                        Text {
                            text: "База данных (зашифрованный SQLite)"
                            color: theme.muted
                            font.family: theme.fontBody
                            font.pixelSize: 10
                            font.weight: Font.DemiBold
                            font.letterSpacing: 0.6
                        }
                        PixelRect {
                            Layout.fillWidth: true
                            Layout.preferredHeight: dbEdit.contentHeight + 16
                            fillColor: theme.surfaceHi
                            strokeColor: theme.borderSoft
                            strokeWidth: 1
                            cut: 6
                            step: 3

                            TextEdit {
                                id: dbEdit
                                anchors.left: parent.left
                                anchors.right: parent.right
                                anchors.top: parent.top
                                anchors.margins: 8
                                text: backend.dbPath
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
                        visible: backend.keyringMode === "keyfile" && backend.keyLocation.length > 0
                        Layout.fillWidth: true
                        spacing: 4

                        Text {
                            text: "Файл ключа шифрования"
                            color: theme.muted
                            font.family: theme.fontBody
                            font.pixelSize: 10
                            font.weight: Font.DemiBold
                            font.letterSpacing: 0.6
                        }
                        PixelRect {
                            Layout.fillWidth: true
                            Layout.preferredHeight: keyEdit.contentHeight + 16
                            fillColor: theme.surfaceHi
                            strokeColor: theme.borderSoft
                            strokeWidth: 1
                            cut: 6
                            step: 3

                            TextEdit {
                                id: keyEdit
                                anchors.left: parent.left
                                anchors.right: parent.right
                                anchors.top: parent.top
                                anchors.margins: 8
                                text: backend.keyLocation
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

                    RowLayout {
                        visible: backend.keyringMode === "keyfile"
                        Layout.fillWidth: true
                        spacing: 10

                        AppButton {
                            text: "Перенести ключ в хранилище ОС"
                            iconSource: "key-round"
                            variant: "secondary"
                            enabled: backend.keyringMode === "keyfile"
                            onClicked: backend.promoteKeysToKeyring()
                        }

                        Text {
                            text: "Тот же ключ сохраняется в хранилище ОС, файл db.key удаляется."
                            color: theme.dim
                            font.family: theme.fontBody
                            font.pixelSize: 11
                            elide: Text.ElideRight
                            Layout.fillWidth: true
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
