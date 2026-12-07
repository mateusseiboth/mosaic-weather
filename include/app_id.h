#pragma once
#include <QtCore/QString>
#include <QtGui/QGuiApplication>

// O app id Wayland que o shell enxerga (ele casa com o nosso arquivo .desktop).
inline void set_desktop_file_name(const QString &name)
{
    QGuiApplication::setDesktopFileName(name);
}
