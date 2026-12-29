#include <QGuiApplication>
#include <QIcon>

// QGuiApplication has no QIcon wrapper in cxx-qt-lib 0.10, so set the window/taskbar icon from C++.
extern "C" void provider_tui_set_window_icon()
{
    QGuiApplication::setWindowIcon(
        QIcon(QStringLiteral(":/qt/qml/ProviderTui/assets/icon.ico")));
}
