// Texts for a language, read from languages/*.json. See docs/languages.md.
#pragma once
#include <QCoreApplication>
#include <QFile>
#include <QHash>
#include <QJsonDocument>
#include <QJsonObject>
#include <QLocale>
#include <QTranslator>

// {"Cancel": "Cancelar", "Open": {"": "Abrir", "state": "Abierto"}}: one word with two meanings carries a note, the one in
// qsTr("Open", "state").
class Texts : public QTranslator {
public:
    using QTranslator::QTranslator;
    bool read(const QString &path) {
        QFile f(path);
        if (!f.open(QIODevice::ReadOnly)) return false;
        QJsonParseError failure;
        const QJsonObject all = QJsonDocument::fromJson(f.readAll(), &failure).object();
        if (failure.error != QJsonParseError::NoError) { qWarning("%s: %s", qUtf8Printable(path), qUtf8Printable(failure.errorString())); return false; }
        for (auto it = all.begin(); it != all.end(); ++it) {
            if (it.value().isString()) put(it.key(), {}, it.value().toString());
            const QJsonObject notes = it.value().toObject();
            for (auto n = notes.begin(); n != notes.end(); ++n) put(it.key(), n.key(), n.value().toString());
        }
        return true;
    }
    bool isEmpty() const override { return table.isEmpty() && !plain; }
    bool plain = false;      // English chosen over another language: the texts in the code, as they are
    QString translate(const char *, const char *text, const char *note, int) const override {
        if (plain) return QString::fromUtf8(text);
        if (note && *note) if (const auto it = table.constFind(QByteArray(text) + '\4' + note); it != table.constEnd()) return *it;
        return table.value(QByteArray::fromRawData(text, qstrlen(text)));      // null: the English in the code stays
    }
    // The person's language, from a folder with one file each: "pt-BR" and, failing that, "pt". English is the one in the code
    void search(const QString &folder) {
        for (const QString &which : QLocale::system().uiLanguages()) {
            const QString base = which.section(QLatin1Char('-'), 0, 0);
            if (folder.isEmpty() || base == QLatin1String("en")) return;
            if (read(folder + '/' + which + ".json") || read(folder + '/' + base + ".json")) { QCoreApplication::installTranslator(this); return; }
        }
    }
private:
    void put(const QString &text, const QString &note, const QString &said) {
        if (!said.isEmpty()) table.insert(text.toUtf8() + (note.isEmpty() ? QByteArray() : '\4' + note.toUtf8()), said);
    }
    QHash<QByteArray, QString> table;
};
