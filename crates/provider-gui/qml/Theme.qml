import QtQuick

QtObject {
    // Palette
    readonly property color bg: "#0b0f17"
    readonly property color bgGlow: "#111a2c"
    readonly property color surface: "#121826"
    readonly property color surfaceAlt: "#182032"
    readonly property color surfaceHigh: "#1f2940"
    readonly property color border: "#26314a"
    readonly property color borderStrong: "#364560"
    readonly property color text: "#e8edf7"
    readonly property color textMuted: "#8b98b3"
    readonly property color textDim: "#63708a"
    readonly property color accent: "#5b8cff"
    readonly property color accentHover: "#7aa2ff"
    readonly property color accentPress: "#3f6ad8"
    readonly property color success: "#34d399"
    readonly property color warning: "#fbbf24"
    readonly property color error: "#f87171"
    readonly property color running: "#38bdf8"
    readonly property color overlay: "#99000000"

    // Geometry
    readonly property int radiusSm: 8
    readonly property int radiusMd: 10
    readonly property int radiusLg: 14
    readonly property int radiusXl: 18

    // Spacing
    readonly property int gapXs: 6
    readonly property int gapSm: 10
    readonly property int gapMd: 16
    readonly property int gapLg: 24

    // Motion
    readonly property int durFast: 120
    readonly property int durNormal: 220
    readonly property int durSlow: 420
    readonly property int easeOut: Easing.OutCubic

    function fmtMs(ms) {
        if (ms === undefined || ms === null || ms < 0)
            return "—"
        if (ms >= 1000)
            return (ms / 1000).toFixed(2) + " с"
        return Math.round(ms) + " мс"
    }

    function fmtTps(tps) {
        if (tps === undefined || tps === null || tps < 0)
            return "—"
        return Number(tps).toFixed(1)
    }

    function fmtDuration(ms) {
        if (ms === undefined || ms === null || ms < 0)
            return "—"
        var s = ms / 1000
        if (s < 60)
            return s.toFixed(s < 10 ? 1 : 0) + " с"
        var m = Math.floor(s / 60)
        var r = Math.round(s % 60)
        return m + " мин " + r + " с"
    }

    function fmtElapsed(ms) {
        if (ms === undefined || ms === null || ms < 0)
            return "0:00"
        var total = Math.floor(ms / 1000)
        var m = Math.floor(total / 60)
        var s = total % 60
        return m + ":" + (s < 10 ? "0" : "") + s
    }

    function fmtDateTime(ms) {
        return Qt.formatDateTime(new Date(ms), "dd.MM.yyyy HH:mm:ss")
    }

    function fmtDateTimeShort(ms) {
        return Qt.formatDateTime(new Date(ms), "dd.MM.yyyy HH:mm")
    }

    function statusColor(status) {
        if (status === "done")
            return success
        if (status === "error")
            return error
        if (status === "running")
            return running
        return textMuted
    }

    function statusText(status) {
        if (status === "done")
            return "Готово"
        if (status === "error")
            return "Ошибка"
        if (status === "running")
            return "Выполнение"
        return "Ожидание"
    }
}
