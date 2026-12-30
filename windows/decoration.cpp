// The frame of all windows: the curve, the shadow, and if the program does not bring its own, a title bar with NakarOS strokes.
// It is drawn once and KWin saves the image: when idle it costs nothing. KWin clips the curve while compositing, with no extra effects.
// Colors come from the program's color scheme; shape comes from kwinrc, group [Nakar], written by the theme (`nakar desktop frame`).
#include <KConfigGroup>
#include <KDecoration3/DecoratedWindow>
#include <KDecoration3/Decoration>
#include <KDecoration3/DecorationButton>
#include <KDecoration3/DecorationButtonGroup>
#include <KDecoration3/DecorationSettings>
#include <KDecoration3/DecorationShadow>
#include <KPluginFactory>
#include <KSharedConfig>
#include <QPainter>
#include <QPainterPath>
#include <cmath>
#include <map>
#include <tuple>

using namespace KDecoration3;

namespace {
constexpr qreal button = 30, margin = 8, shore = 8;

// What the theme says about windows (docs/create-a-theme.md, "Windows"). With nothing set, NakarOS's defaults
struct Shape {
    QList<qreal> radius;         // top-left, top-right, bottom-right, bottom-left
    qreal height, shadow, edge, buttons;
    QColor color, off;      // of the edge; with no color, the usual nearly invisible one
    QColor bar, barOff, ink;   // of the title bar; with no color, those of the program
    bool left;             // the title, next to the buttons
    bool light;            // windows/light.cpp draws around it
    static Shape reads() {
        const auto g = KSharedConfig::openConfig(QStringLiteral("kwinrc"))->group(QStringLiteral("Nakar"));
        Shape f;
        f.radius = g.readEntry("Radius", QList<qreal>{20});
        if (f.radius.size() != 4) f.radius = QList<qreal>(4, f.radius.isEmpty() ? 20 : f.radius.first());
        for (auto &r : f.radius) r = std::clamp(r, 0.0, 40.0);
        f.height = std::clamp(g.readEntry("Height", 42.0), 34.0, 56.0);
        f.shadow = std::clamp(g.readEntry("Shadow", 1.0), 0.0, 2.0);
        f.edge = std::clamp(g.readEntry("Edge", 1.0), 0.0, 4.0);
        f.buttons = std::clamp(g.readEntry("Buttons", 10.0), 0.0, button / 2);
        f.color = QColor(g.readEntry("EdgeColor", QString()));
        f.off = QColor(g.readEntry("EdgeColorOff", QString()));
        f.bar = QColor(g.readEntry("BarColor", QString()));
        f.barOff = QColor(g.readEntry("BarColorOff", QString()));
        f.ink = QColor(g.readEntry("BarText", QString()));
        f.left = g.readEntry("Title", QString()) == QLatin1String("left");
        f.light = g.hasKey("Light");
        return f;
    }
    qreal greater() const { return *std::max_element(radius.begin(), radius.end()); }
};

QColor veil(QColor c, qreal a) { c.setAlphaF(a); return c; }

// Shadow of a rounded window, in a small image KWin stretches. One for the front one and another for the rest.
std::shared_ptr<DecorationShadow> cast(qreal radius, bool active, qreal howmany) {
    static std::map<std::tuple<int, bool, int>, std::shared_ptr<DecorationShadow>> all;
    auto &done = all[{qRound(radius * 4), active, qRound(howmany * 20)}];
    if (done) return done;
    constexpr int air = 56;
    const int core = 2 * std::ceil(radius) + 8, side = core + 2 * air;
    const QRectF client(air, air, core, core);
    const auto distance = [](QPointF p, const QRectF &r, qreal radius) {
        const qreal x = std::abs(p.x() - r.center().x()) - r.width() / 2 + radius, y = std::abs(p.y() - r.center().y()) - r.height() / 2 + radius;
        return std::hypot(std::max(x, 0.0), std::max(y, 0.0)) + std::min(std::max(x, y), 0.0) - radius;
    };
    const auto layer = [&](QPointF p, qreal low, qreal diffuse, qreal strength) { return strength * 0.5 * std::erfc(distance(p, client.translated(0, low), radius) / (diffuse * M_SQRT2)); };
    QImage img(side, side, QImage::Format_ARGB32_Premultiplied);
    for (int y = 0; y < side; ++y)
        for (int x = 0; x < side; ++x) {
            const QPointF p(x + 0.5, y + 0.5);
            const qreal outside = std::clamp(distance(p, client, radius) + 1, 0.0, 1.0);        // below the window, nothing
            const qreal a = active ? layer(p, 12, 17, .30) + layer(p, 1, 3, .10) : layer(p, 6, 11, .17) + layer(p, 1, 2.5, .07);
            img.setPixel(x, y, qRgba(0, 0, 0, qRound(255 * std::min(a * howmany, 1.0) * outside)));
        }
    done = std::make_shared<DecorationShadow>();
    done->setPadding(QMarginsF(air, air, air, air));
    done->setInnerShadowRect(QRectF(air + core / 2 - 1, air + core / 2 - 1, 2, 2));
    done->setShadow(img);
    return done;
}
}

class Frame : public Decoration {
    Q_OBJECT
public:
    explicit Frame(QObject *parent = nullptr, const QVariantList &args = {}) : Decoration(parent, args) {}
    bool init() override;
    void paint(QPainter *p, const QRectF &zone) override;
    QColor background() const {
        const bool front = window()->isActive();
        if (shape.bar.isValid()) return front || !shape.barOff.isValid() ? shape.bar : shape.barOff;
        return window()->color(front ? ColorGroup::Active : ColorGroup::Inactive, ColorRole::TitleBar);
    }
    QColor foreground() const { return shape.bar.isValid() && shape.ink.isValid() ? shape.ink : window()->color(window()->isActive() ? ColorGroup::Active : ColorGroup::Inactive, ColorRole::Foreground); }
    bool withBar() const { return style() == Style::Titled && !window()->windowClass().contains(QLatin1String("org.nakar.")); }
    // Whole pixels at any scale: half of one would leave a line between the bar and the window
    qreal high() const { const qreal s = window()->scale(); return folded() ? 0 : std::round(shape.height * s) / s; }
    // Maximized, and the bar of the desktop carries its title and its buttons (windows/order.cpp says so): one strip instead of two
    bool folded() const { return window()->isMaximized() && property("nakarFold").toBool(); }
    Q_INVOKABLE void folds() { wears(); measures(); update(); }
    Shape shape = Shape::reads();
private:
    void measures();
    void wears();
    std::unique_ptr<DecorationButtonGroup> left, right;
};

class Button : public DecorationButton {
    Q_OBJECT
public:
    Button(DecorationButtonType kind, Decoration *frame, QObject *parent) : DecorationButton(kind, frame, parent) {
        setGeometry(QRectF(0, 0, button, button));
        connect(this, &DecorationButton::hoveredChanged, this, [this] { update(); });
        auto *v = frame->window();
        const auto follows = [this](bool can) { if (hidden) was = can; else setVisible(can); static_cast<Frame *>(decoration())->update(); };
        if (kind == DecorationButtonType::Maximize) { setVisible(v->isMaximizeable()); connect(v, &DecoratedWindow::maximizeableChanged, this, follows); }
        if (kind == DecorationButtonType::Minimize) { setVisible(v->isMinimizeable()); connect(v, &DecoratedWindow::minimizeableChanged, this, follows); }
        if (kind == DecorationButtonType::Close) { setVisible(v->isCloseable()); connect(v, &DecoratedWindow::closeableChanged, this, follows); }
        if (kind == DecorationButtonType::Menu) connect(v, &DecoratedWindow::iconChanged, this, [this] { update(); });
    }
    // Folded, what is not seen cannot be pressed
    void hides(bool on) { if (on == hidden) return; hidden = on; if (on) { was = isVisible(); setVisible(false); } else setVisible(was); }
    bool hidden = false, was = true;
    static DecorationButton *act(DecorationButtonType kind, Decoration *frame, QObject *parent) {
        switch (kind) {
        case DecorationButtonType::Menu: case DecorationButtonType::Close: case DecorationButtonType::Maximize: case DecorationButtonType::Minimize:
        case DecorationButtonType::KeepAbove: case DecorationButtonType::OnAllDesktops: return new Button(kind, frame, parent);
        default: return nullptr;
        }
    }
    void paint(QPainter *p, const QRectF &) override {
        if (!isVisible()) return;
        const auto *frame = static_cast<Frame *>(decoration());
        const QRectF g = geometry();
        p->save();
        p->setRenderHint(QPainter::Antialiasing);
        p->translate(g.topLeft());
        if (type() == DecorationButtonType::Menu) { frame->window()->icon().paint(p, QRect(6, 6, 18, 18)); p->restore(); return; }
        const bool closes = type() == DecorationButtonType::Close, atop = isHovered() || isPressed();
        QColor ink = veil(frame->foreground(), frame->window()->isActive() ? .82 : .5);
        if (atop || (isChecked() && type() != DecorationButtonType::Maximize)) {
            p->setPen(Qt::NoPen);
            p->setBrush(closes ? QColor(isPressed() ? 0xa82323 : 0xc93a34) : veil(frame->foreground(), isPressed() ? .18 : .10));
            p->drawRoundedRect(QRectF(0, 0, button, button), frame->shape.buttons, frame->shape.buttons);
            ink = closes ? QColor(Qt::white) : frame->foreground();
        }
        p->translate(button / 2, button / 2);
        p->setPen(QPen(ink, 1.7, Qt::SolidLine, Qt::RoundCap, Qt::RoundJoin));
        p->setBrush(Qt::NoBrush);
        switch (type()) {
        case DecorationButtonType::Close: p->drawLine(QPointF(-4.5, -4.5), QPointF(4.5, 4.5)); p->drawLine(QPointF(4.5, -4.5), QPointF(-4.5, 4.5)); break;
        case DecorationButtonType::Minimize: p->drawLine(QPointF(-5, 0), QPointF(5, 0)); break;
        case DecorationButtonType::Maximize:
            if (isChecked()) {      // two sheets: restore size
                p->drawRoundedRect(QRectF(-5, -2, 7, 7), 2.2, 2.2);
                QPainterPath behind; behind.moveTo(-2, -5); behind.lineTo(3, -5); behind.quadTo(5, -5, 5, -3); behind.lineTo(5, 2); p->drawPath(behind);
            } else p->drawRoundedRect(QRectF(-4.75, -4.75, 9.5, 9.5), 2.8, 2.8);
            break;
        case DecorationButtonType::KeepAbove: p->drawPolyline(QPolygonF{{-4.5, 2}, {0, -2.5}, {4.5, 2}}); break;
        default: p->setBrush(isChecked() ? ink : QColor(Qt::transparent)); p->drawEllipse(QPointF(0, 0), 3.4, 3.4);
        }
        p->restore();
    }
};

bool Frame::init() {
    auto *v = window();
    setProperty("nakarTitle", withBar());
    if (withBar()) {
        left = std::make_unique<DecorationButtonGroup>(DecorationButtonGroup::Position::Left, this, &Button::act);
        right = std::make_unique<DecorationButtonGroup>(DecorationButtonGroup::Position::Right, this, &Button::act);
        for (auto *g : {left.get(), right.get()}) g->setSpacing(4);
    }
    connect(v, &DecoratedWindow::sizeChanged, this, &Frame::measures);
    connect(v, &DecoratedWindow::maximizedChanged, this, [this] { wears(); measures(); update(); });
    connect(v, &DecoratedWindow::scaleChanged, this, [this] { wears(); measures(); });
    connect(v, &DecoratedWindow::activeChanged, this, [this] { wears(); update(); });
    connect(v, &DecoratedWindow::paletteChanged, this, [this] { wears(); update(); });
    connect(v, &DecoratedWindow::captionChanged, this, [this] { update(titleBar()); });
    connect(settings().get(), &DecorationSettings::reconfigured, this, [this] { shape = Shape::reads(); wears(); measures(); update(); });
    connect(settings().get(), &DecorationSettings::decorationButtonsLeftChanged, this, &Frame::measures);
    connect(settings().get(), &DecorationSettings::decorationButtonsRightChanged, this, &Frame::measures);
    wears();
    measures();
    return true;
}

void Frame::wears() {
    setProperty("nakarTitle", withBar());
    const bool full = window()->isMaximized();
    const auto &r = shape.radius;
    const BorderRadius curve = full ? BorderRadius() : BorderRadius(r[0], r[1], r[2], r[3]);
    // without a theme color, a nearly invisible edge: separates two same-colored windows
    const bool night = background().lightnessF() < .5;
    const QColor its = window()->isActive() || !shape.off.isValid() ? shape.color : shape.off;
    const QColor ink = its.isValid() ? its : night ? QColor(255, 255, 255, 38) : QColor(7, 38, 47, 34);
    const BorderOutline edge = full || shape.edge <= 0 ? BorderOutline() : BorderOutline(shape.edge, ink, curve);
    setBorders(QMarginsF(0, withBar() ? high() : 0, 0, 0));
    setBorderRadius(curve);
    setBorderOutline(edge);
    setResizeOnlyBorders(full || !window()->isResizeable() ? QMarginsF() : QMarginsF(shore, shore, shore, shore));
    // Even without a shadow, the room of one: KWin only draws the light of the theme within it
    setShadow(full || (shape.shadow <= 0 && !shape.light) ? nullptr : cast(shape.greater(), window()->isActive(), shape.shadow));
    setOpaque(full);
}

void Frame::measures() {
    if (!withBar()) return;
    const qreal height = high();
    for (auto *g : {left.get(), right.get()})
        for (const auto &b : g->buttons()) if (auto *own = qobject_cast<Button *>(b)) own->hides(folded());
    const qreal width = window()->width();
    setTitleBar(QRectF(0, 0, width, height));
    left->setPos(QPointF(margin, (height - button) / 2));
    right->setPos(QPointF(width - right->geometry().width() - margin, (height - button) / 2));
    update();
}

void Frame::paint(QPainter *p, const QRectF &zone) {
    if (!withBar() || folded()) return;
    const qreal height = high();
    const QRectF bar(0, 0, size().width(), height);
    if (!zone.intersects(bar)) return;
    // the top curve is drawn here: KWin only clips the content's
    p->save();
    p->setRenderHint(QPainter::Antialiasing);
    p->setClipRect(bar);
    p->setPen(Qt::NoPen);
    p->setBrush(background());
    const qreal a = borderRadius().topLeft(), b = borderRadius().topRight(), w = bar.width();
    QPainterPath sheet;
    sheet.moveTo(0, height);
    sheet.lineTo(0, a);
    sheet.arcTo(QRectF(0, 0, 2 * a, 2 * a), 180, -90);
    sheet.lineTo(w - b, 0);
    sheet.arcTo(QRectF(w - 2 * b, 0, 2 * b, 2 * b), 90, -90);
    sheet.lineTo(w, height);
    sheet.closeSubpath();
    p->drawPath(sheet);
    p->restore();
    // the title is centered on the window; if it does not fit, between the buttons
    const qreal side = std::max(left->geometry().right(), size().width() - right->geometry().left()) + margin;
    QRectF gap = bar.adjusted(side, 0, -side, 0);
    QFont f = settings()->font();
    f.setWeight(QFont::DemiBold);
    const QFontMetricsF measures(f);
    if (shape.left || measures.horizontalAdvance(window()->caption()) > gap.width()) gap = QRectF(left->geometry().right() + margin, 0, right->geometry().left() - left->geometry().right() - 2 * margin, height);
    if (gap.width() > 24) {
        p->setFont(f);
        p->setPen(veil(foreground(), window()->isActive() ? 1 : .6));
        p->drawText(gap, (shape.left ? Qt::AlignVCenter | Qt::AlignLeft : Qt::AlignCenter) | Qt::TextSingleLine, measures.elidedText(window()->caption(), Qt::ElideRight, gap.width()));
    }
    left->paint(p, zone);
    right->paint(p, zone);
}

K_PLUGIN_FACTORY_WITH_JSON(FrameFactory, "decoration.json", registerPlugin<Frame>();)
#include "decoration.moc"
