// Breathing room and curves for all windows, inside KWin.
//  · Programs that bring their own bar (Firefox, GNOME ones) also get our curve and shadow.
//  · A new window never spawns beneath the dock or pressed against the edges: if it does not fit, it shrinks.
//  · When tiling half-and-half, the same gap remains between them and the edges.
#include "config-kwin.h"
#include "plugin.h"
#include "rules.h"
#include "window.h"
#include "workspace.h"

using namespace KWin;

class Order : public Plugin {
    Q_OBJECT
public:
    Order() {
        connect(workspace(), &Workspace::windowAdded, this, &Order::arrives);
        for (Window *v : workspace()->windows()) watches(v);
    }
private:
    static constexpr qreal gap = 8;

    static bool ours(const Window *v) { return v->isNormalWindow() || v->isDialog(); }
    void arrives(Window *v) {
        if (!ours(v)) return;
        watches(v);
        if (v->isNormalWindow() && v->isResizable() && !v->isFullScreen() && v->requestedMaximizeMode() == MaximizeRestore) places(v);
    }
    void watches(Window *v) {
        if (!ours(v)) return;
        wears(v);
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
