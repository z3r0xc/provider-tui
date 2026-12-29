import QtQuick

// Дизайн-токены по docs/design/DESIGN.md. Старые имена сохранены для совместимости.
QtObject {
    // Palette
    readonly property color bg: "#000000"
    readonly property color bgGlow: "#0b0a0a"
    readonly property color surface: "#0e0e0e"
    readonly property color surfaceAlt: "#121111"
    readonly property color surfaceHi: "#141313"
    readonly property color surfaceHigh: "#1b1919"
    readonly property color surfaceRose: "#3c2430"
    readonly property color border: "#3a3434"
    readonly property color borderSoft: "#2a2525"
    readonly property color borderStrong: "#4a4242"

    readonly property color text: "#f1e9e1"
    readonly property color textSoft: "#d9cfc7"
    readonly property color textMuted: "#8e8381"
    readonly property color muted: "#8e8381"
    readonly property color textDim: "#58534f"
    readonly property color dim: "#58534f"

    readonly property color rose: "#c58b9b"
    readonly property color roseBright: "#d8909c"
    readonly property color roseDim: "#7a4c58"
    readonly property color accent: "#c58b9b"
    readonly property color accentHover: "#d8909c"
    readonly property color accentPress: "#a8707f"
    readonly property color cream: "#f0e4d8"
    // onCream из DESIGN: QML резервирует имена on<A-Z> под обработчики сигналов.
    readonly property color creamInk: "#191616"

    readonly property color success: "#7fa37f"
    readonly property color successBg: "#262f26"
    readonly property color warning: "#c9a25e"
    readonly property color warningBg: "#3e301c"
    readonly property color error: "#d98b84"
    readonly property color errorBg: "#3a2323"
    readonly property color running: "#c58b9b"
    readonly property color overlay: "#b3000000"

    // Fonts (кириллица проверена: Bahnschrift, Segoe UI, Cascadia Mono, Consolas)
    readonly property string fontUi: "Bahnschrift"
    readonly property string fontBody: "Segoe UI"
    readonly property string fontMono: "Cascadia Mono"

    // Geometry
    readonly property int radiusSm: 4
    readonly property int radiusMd: 6
    readonly property int radiusLg: 8
    readonly property int radiusXl: 10

    // Spacing
    readonly property int gapXs: 6
    readonly property int gapSm: 10
    readonly property int gapMd: 16
    readonly property int gapLg: 24

    // Motion
    readonly property int durFast: 120
    readonly property int durNormal: 220
    readonly property int durSlow: 340
    readonly property int easeOut: Easing.OutCubic
    readonly property int easeInOut: Easing.InOutCubic

    function alpha(c, a) {
        return Qt.rgba(c.r, c.g, c.b, a)
    }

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

    function plural(n, one, few, many) {
        var n10 = n % 10
        var n100 = n % 100
        if (n10 === 1 && n100 !== 11)
            return one
        if (n10 >= 2 && n10 <= 4 && (n100 < 12 || n100 > 14))
            return few
        return many
    }

    function statusColor(status) {
        if (status === "done")
            return success
        if (status === "error")
            return error
        if (status === "running")
            return rose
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

    // Имя SVG-иконки бренда: поле brand из backend (если есть), иначе по имени провайдера.
    function brandStem(brand, name) {
        var b = String(brand || "").toLowerCase()
        if (b.length > 0 && b !== "server")
            return "brand-" + b
        var n = String(name || "").toLowerCase()
        var table = [
            ["gemini", "googlegemini"],
            ["openai", "openai"],
            ["gpt", "openai"],
            ["anthropic", "anthropic"],
            ["claude", "anthropic"],
            ["google", "google"],
            ["llama", "meta"],
            ["meta", "meta"],
            ["mistral", "mistralai"],
            ["mixtral", "mistralai"],
            ["groq", "groq"],
            ["ollama", "ollama"],
            ["hugging", "huggingface"],
            ["deepseek", "deepseek"],
            ["grok", "xai"],
            ["xai", "xai"],
            ["qwen", "qwen"],
            ["dashscope", "qwen"],
            ["alibaba", "qwen"],
            ["kimi", "kimi"],
            ["moonshot", "kimi"],
            ["zhipu", "zhipu"],
            ["glm", "zhipu"],
            ["openrouter", "openrouter"]
        ]
        for (var i = 0; i < table.length; i++)
            if (n.indexOf(table[i][0]) >= 0)
                return "brand-" + table[i][1]
        return "server"
    }

    function brandForProvider(providers, name) {
        var arr = providers || []
        for (var i = 0; i < arr.length; i++)
            if (arr[i].name === name)
                return brandStem(arr[i].brand, arr[i].name)
        return brandStem("", name)
    }
}
