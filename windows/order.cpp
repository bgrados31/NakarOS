// Breathing room and curves for all windows, inside KWin.
//  · Programs that bring their own bar (Firefox, GNOME ones) also get our curve and shadow.
//  · A new window never spawns beneath the dock or pressed against the edges: if it does not fit, it shrinks.
//  · When tiling half-and-half, the same gap remains between them and the edges.
//  · On the screens whose bar carries the title and the buttons of the maximized window (it asks for it here: org.nakar.Windows), that window has none.
//    If the desktop goes away, they come back by themselves.
#include "config-kwin.h"
#include "core/output.h"
#include "plugin.h"
#include "rules.h"
#include "window.h"
#include "cursor.h"
#include "workspace.h"
#include <KDecoration3/Decoration>
#include <QDBusConnection>
#include <QDBusServiceWatcher>

using namespace KWin;

class Order : public Plugin {
    Q_OBJECT
    Q_CLASSINFO("D-Bus Interface", "org.nakar.Windows")
public:
    Order() {
        connect(workspace(), &Workspace::windowAdded, this, &Order::arrives);
        for (Window *v : workspace()->windows()) watches(v);
        auto bus = QDBusConnection::sessionBus();
        bus.registerObject(QStringLiteral("/org/nakar/Windows"), this, QDBusConnection::ExportScriptableSlots);
        // The name our desktop holds while it lives
        auto *life = new QDBusServiceWatcher(QStringLiteral("org.freedesktop.Notifications"), bus, QDBusServiceWatcher::WatchForUnregistration, this);
        connect(life, &QDBusServiceWatcher::serviceUnregistered, this, [this] { fold({}); });
    }
public Q_SLOTS:
    /** The screens whose bar carries the title of the window that fills them. */
    Q_SCRIPTABLE void fold(const QStringList &names) {
        if (names == screens) return;
        screens = names;
        for (Window *v : workspace()->windows()) folds(v);
    }
    /** Whether the bar has to carry the title of this window: it is not one that brings its own. */
    Q_SCRIPTABLE bool titled(const QString &id) { const auto *v = find(id); return v && !v->isFullScreen() && !v->noBorder() && v->decoration() && v->decoration()->property("nakarTitle").toBool(); }
    /** The bar takes more room again: what was left under it comes down. */
    Q_SCRIPTABLE void settle() {
        for (Window *v : workspace()->windows()) {
            if (!v->isNormalWindow() || !v->isResizable() || !v->isMovable() || v->isFullScreen() || v->isMinimized() || v->isInteractiveMove() || v->isInteractiveResize() || v->tile() || v->requestedMaximizeMode() != MaximizeRestore) continue;
            const RectF r = v->moveResizeGeometry(), place = workspace()->clientArea(PlacementArea, v);
            if (r.y() < place.top() && r.y() > place.top() - 60) places(v);
        }
    }
    /** The menu of a window, where the pointer is. */
    Q_SCRIPTABLE void menu(const QString &id) { if (auto *v = find(id)) workspace()->showWindowMenu(Rect(Cursors::self()->mouse()->pos().toPoint(), QSize(1, 1)), v); }
private:
    static constexpr qreal gap = 8;
    QStringList screens;

    static Window *find(const QString &id) { return workspace()->findWindow(QUuid(id)); }
    void folds(Window *v) {
        auto *d = v->decoration();
        if (!d) return;
        const bool on = v->output() && screens.contains(v->output()->name());
        if (d->property("nakarFold").toBool() == on) return;
        d->setProperty("nakarFold", on);
        if (v->maximizeMode() == MaximizeFull) QMetaObject::invokeMethod(d, "folds");
    }

    static bool ours(const Window *v) { return v->isNormalWindow() || v->isDialog(); }
    void arrives(Window *v) {
        if (!ours(v)) return;
        watches(v);
        if (v->isNormalWindow() && v->isResizable() && !v->isFullScreen() && v->requestedMaximizeMode() == MaximizeRestore) places(v);
    }
    void watches(Window *v) {
        if (!ours(v)) return;
        wears(v);
        folds(v);
        connect(v, &Window::decorationChanged, this, [this, v] { folds(v); });
        connect(v, &Window::outputChanged, this, [this, v] { folds(v); });
        connect(v, &Window::maximizedChanged, this, [this, v] { folds(v); });
        connect(v, &Window::fullScreenChanged, this, [this, v] { wears(v); });
        connect(v, &Window::tileChanged, this, [v] {
            if (auto *hollow = v->property("tile").value<QObject *>(); hollow && hollow->property("padding").toReal() != gap) hollow->setProperty("padding", gap);
        });
    }
    // Without a system bar: KWin gives it only the curve and shadow. Borderless X11 programs (games, notifications) are left as they are.
    void wears(Window *v) {
        if (v->inherits("KWin::XdgToplevelWindow") && !v->isDecorated() && !v->isFullScreen() && v->decorationPolicy() == DecorationPolicy::ClientPreference)
            v->setDecorationPolicy(DecorationPolicy::Shadow);
    }
    void places(Window *v) {
        const RectF place = workspace()->clientArea(PlacementArea, v).adjusted(gap, gap, -gap, -gap);
        RectF r = v->moveResizeGeometry();
        const QSizeF size(std::min(r.width(), place.width()), std::min(r.height(), place.height()));
        if (size != r.size()) r = RectF(QPointF(place.x() + (place.width() - size.width()) / 2, place.y() + (place.height() - size.height()) / 2).toPoint(), size);
        r.moveLeft(std::clamp(r.x(), place.left(), std::max(place.left(), place.right() - r.width())));
        r.moveTop(std::clamp(r.y(), place.top(), std::max(place.top(), place.bottom() - r.height())));
        if (r != v->moveResizeGeometry()) v->moveResize(r);
    }
};

class Factory : public PluginFactory {
    Q_OBJECT
    Q_PLUGIN_METADATA(IID PluginFactory_iid FILE "order.json")
    Q_INTERFACES(KWin::PluginFactory)
public:
    std::unique_ptr<Plugin> create() const override { return std::make_unique<Order>(); }
};
#include "order.moc"
