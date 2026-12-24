// The same as language.cpp for the lock screen: KDE opens it, not `nakar`, and there is nowhere to set variables for it.
// LockScreen.qml loads it with `import Nakar.Language`; if it were missing, it stays in English and everything else works the same.
// The installer also uses it, to change language while it is open: Language { id: tongue } … tongue.speak("es")
#include "texts.h"
#include <QQmlEngine>
#include <QQmlExtensionPlugin>
#include <QStandardPaths>

static QString folder() {
    const QString given = qEnvironmentVariable("NAKAR_LANGUAGES");
    return given.isEmpty() ? QStandardPaths::locate(QStandardPaths::GenericDataLocation, "nakar/languages", QStandardPaths::LocateDirectory) : given;
}

class Language : public QObject {
    Q_OBJECT
public:
    using QObject::QObject;
    // The last one installed is asked first, so whatever was there before can stay
    Q_INVOKABLE void speak(const QString &code) {
        QQmlEngine *engine = qmlEngine(this);
        static Texts *spoken = nullptr;
        delete spoken;      // removes itself
        spoken = new Texts(engine);
        spoken->plain = code == QLatin1String("en") || !spoken->read(folder() + '/' + code + ".json");
        QCoreApplication::installTranslator(spoken);
        if (engine) engine->retranslate();
    }
};

class Lock : public QQmlExtensionPlugin {
    Q_OBJECT
    Q_PLUGIN_METADATA(IID QQmlExtensionInterface_iid)
public:
    void registerTypes(const char *uri) override { qmlRegisterType<Language>(uri, 1, 0, "Language"); }
    void initializeEngine(QQmlEngine *engine, const char *) override {
        auto *texts = new Texts(engine);
        texts->search(folder());
        QMetaObject::invokeMethod(engine, &QQmlEngine::retranslate, Qt::QueuedConnection);      // whatever is already on screen
    }
};
#include "lock.moc"
