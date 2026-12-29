#include <QCoreApplication>
#include <QDateTime>
#include <QDir>
#include <QFile>
#include <QFileInfo>
#include <QMutex>
#include <QString>

namespace {

constexpr qint64 kMaxLogBytes = 1024 * 1024;

QString logPath()
{
    return QDir::homePath() + QStringLiteral("/.providertui/logs/app.log");
}

QMutex &logMutex()
{
    static QMutex mutex;
    return mutex;
}

void rotateIfNeeded(const QString &path)
{
    QFileInfo info(path);
    if (!info.exists() || info.size() <= kMaxLogBytes)
        return;
    const QString rotated = path + QStringLiteral(".1");
    QFile::remove(rotated);
    QFile::rename(path, rotated);
}

void writeLine(const QString &line)
{
    const QString path = logPath();
    QDir().mkpath(QFileInfo(path).absolutePath());
    QMutexLocker locker(&logMutex());
    rotateIfNeeded(path);
    QFile file(path);
    if (!file.open(QIODevice::WriteOnly | QIODevice::Append))
        return;
    file.write(line.toUtf8());
}

const char *levelName(QtMsgType type)
{
    switch (type) {
    case QtDebugMsg:
        return "debug";
    case QtInfoMsg:
        return "info";
    case QtWarningMsg:
        return "warn";
    case QtCriticalMsg:
        return "error";
    case QtFatalMsg:
        return "fatal";
    }
    return "log";
}

void messageHandler(QtMsgType type, const QMessageLogContext &context, const QString &message)
{
    const QString timestamp = QDateTime::currentDateTime().toString(Qt::ISODateWithMs);
    const QString category = context.category ? QString::fromLatin1(context.category) : QString();
    QString line = timestamp + QLatin1Char(' ') + QLatin1Char('[') + QLatin1String(levelName(type))
        + QLatin1Char(']');
    if (!category.isEmpty() && category != QLatin1String("default"))
        line += QLatin1Char(' ') + category;
    line += QLatin1Char(' ') + message;
    if (!line.endsWith(QLatin1Char('\n')))
        line += QLatin1Char('\n');
    writeLine(line);
}

} // namespace

// GUI-subsystem builds have no console/stderr, so route Qt/QML diagnostics to a file.
extern "C" void provider_tui_install_message_handler()
{
    qInstallMessageHandler(messageHandler);
    // Ensure the log file exists even if Qt emits nothing during startup.
    writeLine(QDateTime::currentDateTime().toString(Qt::ISODateWithMs)
        + QStringLiteral(" [info] provider-tui started\n"));
}
