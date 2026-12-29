#include <QCoreApplication>
#include <QEvent>
#include <QGuiApplication>
#include <QIcon>
#include <QMargins>
#include <QTimer>
#include <QWindow>

#ifdef Q_OS_WIN
#include <windows.h>
#include <dwmapi.h>
#pragma comment(lib, "user32.lib")
#pragma comment(lib, "dwmapi.lib")
#endif

// QGuiApplication has no QIcon wrapper in cxx-qt-lib 0.10, so set the window/taskbar icon from C++.
extern "C" void provider_tui_set_window_icon()
{
    QGuiApplication::setWindowIcon(
        QIcon(QStringLiteral(":/qt/qml/ProviderTui/assets/icon.ico")));
}

#ifdef Q_OS_WIN
namespace {

struct SubclassEntry {
    HWND hwnd = nullptr;
    WNDPROC original = nullptr;
};

constexpr int kMaxWindows = 16;
SubclassEntry g_subclassed[kMaxWindows];
int g_frameW = 0; // горизонтальные поля рамки, которые Qt добавляет к клиентскому размеру
int g_frameH = 0; // вертикальные поля (заголовок + рамка)
QSize g_desiredSize; // размер окна, запрошенный QML (до добавления полей системной рамки)

WNDPROC original_proc(HWND hwnd)
{
    for (const auto &entry : g_subclassed)
        if (entry.hwnd == hwnd)
            return entry.original;
    return nullptr;
}

void remember_proc(HWND hwnd, WNDPROC original)
{
    for (auto &entry : g_subclassed) {
        if (entry.hwnd == hwnd) {
            entry.original = original;
            return;
        }
    }
    for (auto &entry : g_subclassed) {
        if (entry.hwnd == nullptr) {
            entry.hwnd = hwnd;
            entry.original = original;
            return;
        }
    }
}

void forget_proc(HWND hwnd)
{
    for (auto &entry : g_subclassed) {
        if (entry.hwnd == hwnd) {
            entry.hwnd = nullptr;
            entry.original = nullptr;
            return;
        }
    }
}

LRESULT CALLBACK frame_proc(HWND hwnd, UINT msg, WPARAM wp, LPARAM lp)
{
    WNDPROC original = original_proc(hwnd);
    switch (msg) {
    case WM_NCCALCSIZE: {
        if (wp) {
            auto *params = reinterpret_cast<NCCALCSIZE_PARAMS *>(lp);
            // rgrc[0] — предлагаемый прямоугольник ОКНА; возвращаем 0 и оставляем его как клиентскую
            // область, тем самым убирая системный заголовок/рамку (окно остаётся WS_OVERLAPPEDWINDOW).
            if (IsZoomed(hwnd)) {
                const int bx = GetSystemMetrics(SM_CXSIZEFRAME) + GetSystemMetrics(SM_CXPADDEDBORDER);
                const int by = GetSystemMetrics(SM_CYSIZEFRAME) + GetSystemMetrics(SM_CXPADDEDBORDER);
                InflateRect(&params->rgrc[0], -bx, -by);
            }
            return 0;
        }
        break;
    }
    case WM_GETMINMAXINFO: {
        if (original)
            CallWindowProcW(original, hwnd, msg, wp, lp);
        if (g_frameW > 0 || g_frameH > 0) {
            auto *info = reinterpret_cast<MINMAXINFO *>(lp);
            info->ptMinTrackSize.x = (info->ptMinTrackSize.x > g_frameW)
                ? info->ptMinTrackSize.x - g_frameW : info->ptMinTrackSize.x;
            info->ptMinTrackSize.y = (info->ptMinTrackSize.y > g_frameH)
                ? info->ptMinTrackSize.y - g_frameH : info->ptMinTrackSize.y;
        }
        return 0;
    }
    case WM_NCHITTEST:
        // Вся обработка мыши — в QML (кастомный title bar, startSystemMove/Resize).
        return HTCLIENT;
    case WM_NCDESTROY:
        forget_proc(hwnd);
        if (original)
            return CallWindowProcW(original, hwnd, msg, wp, lp);
        return DefWindowProcW(hwnd, msg, wp, lp);
    default:
        break;
    }
    return original ? CallWindowProcW(original, hwnd, msg, wp, lp)
                    : DefWindowProcW(hwnd, msg, wp, lp);
}

void apply_native_frame(QWindow *window, bool fixSize)
{
    if (!window)
        return;
    HWND hwnd = reinterpret_cast<HWND>(window->winId());
    if (!hwnd || !IsWindow(hwnd))
        return;

    // Оставляем обычный WS_OVERLAPPEDWINDOW-стиль (WS_CAPTION|WS_THICKFRAME|MINBOX|MAXBOX|SYSMENU),
    // невидимый благодаря WM_NCCALCSIZE: Windows/DWM применяют штатные анимации
    // minimize/maximize/restore и Aero Snap.
    LONG_PTR style = GetWindowLongPtrW(hwnd, GWL_STYLE);
    LONG_PTR newStyle = style
        | WS_CAPTION | WS_THICKFRAME | WS_MINIMIZEBOX | WS_MAXIMIZEBOX | WS_SYSMENU
        | WS_CLIPSIBLINGS | WS_CLIPCHILDREN;
    newStyle &= ~static_cast<LONG_PTR>(WS_POPUP);
    const bool styleChanged = newStyle != style;

    if (GetPropW(hwnd, L"ProviderTuiFrame") == nullptr) {
        SetPropW(hwnd, L"ProviderTuiFrame", reinterpret_cast<HANDLE>(1));
        WNDPROC prev = reinterpret_cast<WNDPROC>(
            SetWindowLongPtrW(hwnd, GWLP_WNDPROC, reinterpret_cast<LONG_PTR>(frame_proc)));
        if (prev)
            remember_proc(hwnd, prev);
        // Квадратные углы (Win11) и тёмная тема рамки/тени.
        const DWORD corner = 1; // DWMWCP_DONOTROUND
        DwmSetWindowAttribute(hwnd, 33, &corner, sizeof(corner));
        const BOOL dark = TRUE;
        DwmSetWindowAttribute(hwnd, 20, &dark, sizeof(dark));
    }

    if (styleChanged) {
        SetWindowLongPtrW(hwnd, GWL_STYLE, newStyle);
        SetWindowPos(hwnd, nullptr, 0, 0, 0, 0,
                     SWP_NOMOVE | SWP_NOSIZE | SWP_NOZORDER | SWP_NOACTIVATE | SWP_FRAMECHANGED);
    }

    // Клиентская область теперь равна окну целиком, а Qt считает, что есть рамка/заголовок
    // и добавляет их к запрошенному размеру. Компенсируем: уменьшаем внешний размер окна
    // на поля рамки, чтобы QML-размер (1100×740) совпадал с фактическим размером окна.
    if (fixSize && GetPropW(hwnd, L"ProviderTuiSizeFixed") == nullptr) {
        SetPropW(hwnd, L"ProviderTuiSizeFixed", reinterpret_cast<HANDLE>(1));
        const QMargins margins = window->frameMargins();
        g_frameW = margins.left() + margins.right();
        g_frameH = margins.top() + margins.bottom();
        // Клиент = всё окно, а Qt уже добавил к QML-размеру поля рамки (frameMargins).
        // Возвращаем внешний размер к запрошенному QML (после того как окно показано/разложено).
        const QSize wanted = g_desiredSize.isValid() && !g_desiredSize.isEmpty()
            ? g_desiredSize : QSize(window->width(), window->height());
        QTimer::singleShot(0, window, [hwnd, wanted]() {
            if (!IsWindow(hwnd) || IsZoomed(hwnd) || IsIconic(hwnd))
                return;
            SetWindowPos(hwnd, nullptr, 0, 0, wanted.width(), wanted.height(),
                         SWP_NOMOVE | SWP_NOZORDER | SWP_NOACTIVATE);
        });
    }
}

class NativeFrameFilter : public QObject
{
public:
    bool eventFilter(QObject *watched, QEvent *event) override
    {
        auto *window = qobject_cast<QWindow *>(watched);
        if (!window)
            return false;
        switch (event->type()) {
        case QEvent::Polish:
            if (window->width() > 0 && window->height() > 0 && !g_desiredSize.isValid())
                g_desiredSize = QSize(window->width(), window->height());
            apply_native_frame(window, false);
            break;
        case QEvent::WinIdChange:
            apply_native_frame(window, false);
            break;
        case QEvent::Show:
            apply_native_frame(window, true);
            break;
        default:
            break;
        }
        return false;
    }
};

} // namespace
#endif

extern "C" void provider_tui_enable_native_frame()
{
#ifdef Q_OS_WIN
    if (!QCoreApplication::instance())
        return;
    static NativeFrameFilter filter;
    static bool installed = false;
    if (!installed) {
        QCoreApplication::instance()->installEventFilter(&filter);
        installed = true;
    }
#endif
}
