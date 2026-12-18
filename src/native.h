#ifndef OTACON_NATIVE_H
#define OTACON_NATIVE_H
#include <QClipboard>
#include <QGuiApplication>
#include <QImageReader>

inline bool copyCapture(const QString& path) {
    QImageReader reader(path, "png");
    const auto size = reader.size();
    if (!size.isValid() || qint64(size.width()) * size.height() > 64000000) return false;
    const auto image = reader.read();
    if (image.isNull()) return false;
    QGuiApplication::clipboard()->setImage(image);
    return true;
}
#endif
