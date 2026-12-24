// The language of the texts. Quickshell loads no translations, and this sets the person's before any QML file is read, so qsTr()
// works in the apps and on the desktop. The texts in the code are in English; languages/es.json turns them into Spanish, and so on for
// the others. The Rust side reads the same file (rust/language). See docs/languages.md.
// `nakar` turns it on with QT_QPA_GENERIC_PLUGINS=nakarlanguage. Without this module, or without that language, everything shows in English.
#include "texts.h"
#include <QGenericPlugin>

class Language : public QGenericPlugin {
    Q_OBJECT
    Q_PLUGIN_METADATA(IID QGenericPluginFactoryInterface_iid FILE "language.json")
public:
    QObject *create(const QString &name, const QString &) override {
        if (name.compare(QLatin1String("nakarlanguage"), Qt::CaseInsensitive) != 0) return nullptr;
        qunsetenv("QT_QPA_GENERIC_PLUGINS");      // internal to us: do not let child processes inherit it
        // no parent: Qt owns what we return and deletes it on exit; with a parent it would be deleted twice
        auto *texts = new Texts;
        texts->search(qEnvironmentVariable("NAKAR_LANGUAGES"));
        return texts;
    }
};
#include "language.moc"
