// The light of the window in front, when the theme asks for it (docs/create-a-theme.md, "Windows"): a border of several colours that turns, a glow
// outside and another inside, a current of energy that runs along the edge, and the four corners marked. KWin draws it together with the window, so it
// moves with it, nothing gets left behind, and the clicks go through. Without a theme that asks for it, it does not even join the drawing.
//  · What to draw comes already checked from `nakar settings frame` (rust/settings/src/frame.rs), in kwinrc, group [Nakar], key Light.
//  · All of it is worked out by the graphics card for the exact moment of each picture: there are no frames to jump between. It only asks for the next
//    one while that window is in sight, up to 70 a second ("calm", 30); "still" leaves it all quiet.
#include "core/rendertarget.h"
#include "core/renderviewport.h"
#include "effect/effect.h"
#include "effect/effecthandler.h"
#include "effect/effectwindow.h"
#include "opengl/glutils.h"
#include "window.h"

#include <KConfigGroup>
#include <KSharedConfig>
#include <QJsonArray>
#include <QJsonDocument>
#include <QJsonObject>
#include <QPointer>
#include <QTimer>
#include <chrono>
#include <cmath>

using namespace KWin;
using Clock = std::chrono::steady_clock;

namespace {
constexpr int most = 8;                              // colours in one gradient
constexpr double arrives = .5, leaves = .2;          // seconds the light takes to spread over a window that comes to the front, and to go
constexpr double hour = 3600;                        // the clock starts over: a very large number would move in jumps
constexpr auto calm = std::chrono::milliseconds(30), smooth = std::chrono::milliseconds(13);

// Colours travel as OKLab, where halfway between two of them there is no grey
QVector4D lab(const QColor &c) {
    const auto line = [](double v) { return std::pow(v, 2.2); };
    const double r = line(c.redF()), g = line(c.greenF()), b = line(c.blueF());
    const double l = std::cbrt(.4122214708 * r + .5363325363 * g + .0514459929 * b), m = std::cbrt(.2119034982 * r + .6806995451 * g + .1073969566 * b), s = std::cbrt(.0883024619 * r + .2817188376 * g + .6299787005 * b);
    return QVector4D(.2104542553 * l + .7936177850 * m - .0040720468 * s, 1.9779984951 * l - 2.4285922050 * m + .4505937099 * s, .0259040371 * l + .7827717662 * m - .8086757660 * s, c.alphaF());
}
// #rrggbb or #rrggbbaa
QColor colour(const QJsonValue &v) {
    const QString t = v.toString();
    QColor c(t.left(7));
    if (t.size() == 9) c.setAlpha(t.mid(7).toInt(nullptr, 16));
    return c;
}
struct Paint {
    std::array<QVector4D, most> colours;
    int count = 0;
    double range = 0;
    void reads(const QJsonArray &a) { for (const auto &v : a) if (count < most) colours[count++] = lab(colour(v)); }
};
struct Current {
    QVector4D colour, hot;
    double length = 0, swing = 0, lap = 1;       // how much of the edge each one takes, how far it strays from it, and seconds per lap
    int count = 0;
};
struct Corners { QVector4D colour; double length = 0, width = 0, out = 0; };
QVector4D plain(const QColor &c) { return QVector4D(c.redF(), c.greenF(), c.blueF(), c.alphaF()); }
double eased(double t) { const double u = 1 - std::clamp(t, 0., 1.); return 1 - u * u * u; }

const char *const code = R"(#version 140
#include "colormanagement.glsl"
in vec2 texcoord0;
out vec4 fragColor;
uniform vec2 size;            // of the window, in pixels; its corner is at 0, 0
uniform float radius;
uniform float from;           // how far from the edge it begins, and how far it reaches; negative, inwards
uniform float reach;
uniform float angle;
uniform float strength;
uniform float grown;          // the border is drawn from the corners towards the middle of each side
uniform int count;
uniform vec4 colours[8];

vec4 at(vec2 p) {
    float turn = angle;
    if (turn > 4.712389) { p.y = 1.0 - p.y; turn = 6.283185 - turn; }
    else if (turn > 3.141593) { p = 1.0 - p; turn -= 3.141593; }
    else if (turn > 1.570796) { p.x = 1.0 - p.x; turn = 3.141593 - turn; }
    float s = sin(turn), v = clamp(p.y * s + p.x * (1.0 - s), 0.0, 1.0) * float(count - 1);
    vec4 c = colours[0];
    for (int i = 1; i < count; i++) c = mix(c, colours[i], clamp(v - float(i - 1), 0.0, 1.0));
    float l = c.x + c.y * 0.3963377774 + c.z * 0.2158037573, m = c.x - c.y * 0.1055613458 - c.z * 0.0638541728, k = c.x - c.y * 0.0894841775 - c.z * 1.2914855480;
    l = l * l * l; m = m * m * m; k = k * k * k;
    vec3 rgb = vec3(l * 4.0767416621 - m * 3.3077115913 + k * 0.2309699292, l * -1.2684380046 + m * 2.6097574011 - k * 0.3413193965, l * -0.0041960863 - m * 0.7034186147 + k * 1.7076147010);
    return vec4(pow(max(rgb, vec3(0.0)), vec3(1.0 / 2.2)), c.a);
}
float near(float a, float b, float k) { float h = max(k - abs(a - b), 0.0) / k; return min(a, b) - h * h * h * k / 6.0; }
void main() {
    vec2 q = abs(texcoord0 - size * 0.5) - size * 0.5 + radius;
    float d = length(max(q, vec2(0.0))) + min(max(q.x, q.y), 0.0) - radius;           // from the edge of the window
    float a, wide = 0.0;
    if (reach < 0.0) {              // inside: it fades towards the middle, with the corners rounded
        float r = -reach;
        vec2 e = size - texcoord0;
        a = d > 0.0 ? 0.0 : pow(clamp(1.0 - near(near(texcoord0.y, e.y, r), near(texcoord0.x, e.x, r), r) / r, 0.0, 1.0), 3.0);
    } else if (from == 0.0) {       // the border itself
        a = clamp(d + 0.5, 0.0, 1.0) * clamp(reach - d + 0.5, 0.0, 1.0); wide = reach;
        vec2 e = min(texcoord0, size - texcoord0);
        a *= grown >= 1.0 ? 1.0 : clamp((grown * 0.5 - (e.x < e.y ? e.y / size.y : e.x / size.x)) * 24.0 + 1.0, 0.0, 1.0);
    } else {                        // outside
        a = d <= from ? 0.0 : pow(clamp(1.0 - (d - from) / reach, 0.0, 1.0), 3.0); wide = from + reach;
    }
    vec4 c = at((texcoord0 + wide) / (size + 2.0 * wide));
    a *= c.a * strength;
    // It fades as light does, not as paint: that is why it glows instead of clouding what is behind
    vec3 lit = mix(c.rgb / 12.92, pow((c.rgb + 0.055) / 1.055, vec3(2.4)), step(0.04045, c.rgb)) * a;
    lit = mix(lit * 12.92, 1.055 * pow(lit, vec3(1.0 / 2.4)) - 0.055, step(0.0031308, lit));
    fragColor = vec4(nitsToDestinationEncoding(sourceEncodingToNitsInDestinationColorspace(vec4(lit, 1.0))).rgb, a);
}
)";

const char *const energy = R"(#version 140
#include "colormanagement.glsl"
in vec2 texcoord0;
out vec4 fragColor;
uniform vec2 size;            // of the window, in pixels; its corner is at 0, 0
uniform float scale;
uniform float clock;
uniform float strength;
uniform float grown;
uniform int heads;
uniform vec4 current;         // where the first one goes (0 to 1 around the edge), how much of the edge it takes, how far it strays
uniform vec4 colour;
uniform vec4 hot;
uniform vec4 corner;          // length, width and distance to the window
uniform vec4 cornerColour;

float hash(float n) { return fract(sin(n * 127.1) * 43758.5453); }
// How much current passes through a point of the edge: a soft front and a long tail
float passes(float s) {
    float e = 0.0;
    for (int i = 0; i < heads; i++) {
        float behind = fract(current.x + float(i) / float(heads) - s);
        float tail = clamp(1.0 - behind / current.y, 0.0, 1.0), front = clamp(1.0 - (1.0 - behind) / (current.y * 0.12), 0.0, 1.0);
        e = max(e, max(tail * tail * (3.0 - 2.0 * tail), front * front * (3.0 - 2.0 * front)));
    }
    return e;
}
void over(inout vec4 under, vec3 c, float a, float veil) { under = vec4(c * a + under.rgb * (1.0 - a * veil), a * veil + under.a * (1.0 - a * veil)); }
void main() {
    vec2 p = texcoord0 / scale, area = size / scale, e = area - p;
    float n = -min(min(p.x, p.y), min(e.x, e.y)), whole = 2.0 * (area.x + area.y);          // outwards from the edge, and all the way around
    float s, u, side;                                                                         // clockwise from the top left; along its own side
    if (-n == p.y) { side = area.x; u = clamp(p.x, 0.0, side); s = u; }
    else if (-n == e.x) { side = area.y; u = clamp(p.y, 0.0, side); s = area.x + u; }
    else if (-n == e.y) { side = area.x; u = clamp(e.x, 0.0, side); s = area.x + area.y + u; }
    else { side = area.y; u = clamp(e.y, 0.0, side); s = 2.0 * area.x + area.y + u; }
    vec4 drawn = vec4(0.0);
    float power = heads > 0 ? passes(s / whole) * grown : 0.0;
    if (power > 0.002) {
        // it does not stray at the corners, so it turns them without breaking
        float free = smoothstep(0.0, 46.0, min(u, side - u)) * current.z * (0.35 + 0.65 * power);
        float one = free * (sin(s * 0.023 - clock * 2.1) * 0.56 + sin(s * 0.051 + clock * 1.3 + 1.7) * 0.30 + sin(s * 0.117 - clock * 3.7) * 0.14);
        float two = free * (sin(s * 0.031 + clock * 1.7 + 2.4) * 0.60 + sin(s * 0.067 - clock * 2.6) * 0.40);
        float a = abs(n - 1.0 - one), b = abs(n - 1.0 - two);
        over(drawn, colour.rgb, exp(-min(a, b) * 0.24) * 0.42 * power * colour.a, 0.55);
        over(drawn, colour.rgb, exp(-b * b * 1.5) * 0.85 * power * colour.a, 1.0);
        over(drawn, mix(colour.rgb, hot.rgb, power), exp(-a * a * 0.62) * smoothstep(0.0, 0.35, power) * hot.a, 1.0);
        // sparks that come off it and go out
        float cell = floor(s / 40.0), h = hash(cell), g = hash(cell + 71.0), life = fract(clock * (0.30 + 0.25 * h) + g);
        vec2 off = vec2(s - (cell + 0.15 + 0.45 * h) * 40.0 - life * 10.0, n - 1.0 - (g < 0.62 ? 1.0 : -1.0) * (2.0 + life * (9.0 + 8.0 * h)));
        over(drawn, mix(colour.rgb, hot.rgb, 0.6), exp(-dot(off, off) * mix(0.30, 1.4, life)) * sin(3.14159 * life) * power, 1.0);
    }
    if (corner.x > 0.0) {
        vec2 q = abs(p - area * 0.5) - area * 0.5;
        float away = corner.z + 9.0 * (1.0 - grown), d = max(q.x, q.y);
        float line = clamp((d - away) * scale + 0.5, 0.0, 1.0) * clamp((away + corner.y - d) * scale + 0.5, 0.0, 1.0);
        over(drawn, cornerColour.rgb, line * clamp((min(q.x, q.y) + corner.x) * scale + 0.5, 0.0, 1.0) * grown * cornerColour.a, 1.0);
    }
    drawn *= strength;
    fragColor = vec4(nitsToDestinationEncoding(sourceEncodingToNitsInDestinationColorspace(vec4(drawn.rgb, 1.0))).rgb, drawn.a);
}
)";
}

class Light : public Effect {
    Q_OBJECT
public:
    Light() {
        clock.setSingleShot(true);
        clock.setTimerType(Qt::PreciseTimer);
        connect(&clock, &QTimer::timeout, this, [this] { spreads(front); spreads(before); });
        connect(effects, &EffectsHandler::windowActivated, this, &Light::changes);
        connect(effects, &EffectsHandler::windowDeleted, this, [this](EffectWindow *w) { if (front == w) front = nullptr; if (before == w) before = nullptr; });
        front = effects->activeWindow();
        reconfigure(ReconfigureAll);
    }
    static bool supported() { return effects->isOpenGLCompositing(); }

    void reconfigure(ReconfigureFlags) override {
        const auto config = KSharedConfig::openConfig(QStringLiteral("kwinrc"));
        config->reparseConfiguration();
        const QByteArray said = config->group(QStringLiteral("Nakar")).readEntry("Light", QString()).toUtf8();
        if (said == told) return;
        told = said;
        const QJsonObject o = QJsonDocument::fromJson(said).object();
        effects->makeOpenGLContextCurrent();
        border = {}; around = {}; within = {}; off = {}; current = {}; corners = {};
        still = o[u"still"].toBool(); quiet = o[u"calm"].toBool();
        turn = o[u"turn"].toDouble();
        border.reads(o[u"border"].toArray()); border.range = o[u"width"].toDouble();
        around.reads(o[u"around"].toArray()); around.range = o[u"range"].toDouble();
        if (o.contains(u"off")) { off.reads({o[u"off"]}); off.range = around.range; }
        within.reads(o[u"within"].toArray()); within.range = o[u"depth"].toDouble();
        if (const QJsonObject c = o[u"current"].toObject(); !c.isEmpty())
            current = {plain(colour(c[u"color"])), plain(colour(c[u"hot"])), c[u"length"].toDouble(), c[u"swing"].toDouble(), std::max(1., c[u"lap"].toDouble(9)), c[u"count"].toInt(1)};
        if (const QJsonObject c = o[u"corners"].toObject(); !c.isEmpty())
            corners = {plain(colour(c[u"color"])), c[u"length"].toDouble(), c[u"width"].toDouble(), c[u"out"].toDouble()};
        since = Clock::now();
        effects->addRepaintFull();
    }
    bool isActive() const override { return (border.count || around.count || within.count || off.count || current.count || corners.length > 0) && !effects->isScreenLocked(); }
    bool blocksDirectScanout() const override { return false; }
    int requestedEffectChainPosition() const override { return 99; }          // right next to the window: whoever fades or moves it takes the light along

    bool drawWindow(const RenderTarget &target, const RenderViewport &viewport, EffectWindow *w, int mask, const Region &region, WindowPaintData &data) override {
        const double lit = wears(w) ? strength(w) : -1;
        if (lit >= 0) {
            Brush b{target, viewport, w, region, data};
            if (off.count && lit < 1) glows(b, off, border.range, off.range, 1 - lit);
            if (around.count && lit > 0) glows(b, around, border.range, around.range, lit * breath());
        }
        if (!effects->drawWindow(target, viewport, w, mask, region, data)) return false;
        if (lit > 0) {
            Brush b{target, viewport, w, region, data};
            if (within.count) glows(b, within, 0, -within.range, lit);
            if (border.count) glows(b, border, 0, border.range, lit);
            if (current.count || corners.length > 0) runs(b, lit);
            seen = true;
        }
        return true;
    }
    void postPaintScreen() override {
        effects->postPaintScreen();
        // The next step is only asked for if this one was seen
        if (seen && !still && !clock.isActive()) clock.start(quiet && age() > arrives ? calm : smooth);
        seen = false;
    }

private:
    struct Brush {
        const RenderTarget &target;
        const RenderViewport &viewport;
        EffectWindow *w;
        const Region &region;
        const WindowPaintData &data;
        QMatrix4x4 place() const {
            QMatrix4x4 m = viewport.projectionMatrix();
            m.translate(std::round(w->x() * viewport.scale()), std::round(w->y() * viewport.scale()));
            return m * data.toMatrix(viewport.scale());
        }
        // Only where KWin is drawing: what is above that window has already been taken away
        void draws(GLVertexBuffer *vbo) const {
            const Region here = viewport.transform().map(region & target.transformedRect(), target.transformedSize());
            glEnable(GL_BLEND);
            glBlendFunc(GL_ONE, GL_ONE_MINUS_SRC_ALPHA);
            glEnable(GL_SCISSOR_TEST);
            vbo->render(here, GL_TRIANGLES, true);
            glDisable(GL_SCISSOR_TEST);
            glDisable(GL_BLEND);
        }
    };

    static bool wears(EffectWindow *w) {
        if (w->isDeleted() || !(w->isNormalWindow() || w->isDialog()) || w->isFullScreen()) return false;
        const Window *v = w->window();
        return v && v->isDecorated() && v->maximizeMode() != MaximizeFull;
    }
    double age() const { return std::chrono::duration<double>(Clock::now() - since).count(); }
    double now() const { return still ? 0 : std::fmod(std::chrono::duration<double>(Clock::now().time_since_epoch()).count(), hour); }
    double breath() const { return still ? 1 : .86 + .14 * std::sin(now() * 2 * M_PI / 6); }
    double grown(EffectWindow *w) const { return still || w != front ? 1 : eased(age() / arrives); }
    double strength(EffectWindow *w) const {
        const double t = still ? 1 : std::min(1., age() / leaves);
        return w == front ? t : w == before ? 1 - t : 0;
    }
    void changes(EffectWindow *w) {
        if (w == front) return;
        spreads(before);
        before = front; front = w; since = Clock::now();
        spreads(front); spreads(before);
        // whoever is behind stays lit until its light goes out, even if nothing else moves
        if (!still) QTimer::singleShot(220, this, [this] { spreads(before); });
    }
    // What changes from one moment to the next: the ring around the edge, not the whole window
    void spreads(EffectWindow *w) {
        if (!w || !isActive()) return;
        const RectF f = w->frameGeometry();
        double out = border.range + around.range, in = within.range;
        if (current.count) { out = std::max(out, stray()); in = std::max(in, stray()); }
        if (corners.length > 0) out = std::max(out, corners.out + corners.width + 10);
        const Rect whole = f.adjusted(-out - 1, -out - 1, out + 1, out + 1).toAlignedRect();
        const RectF empty = f.adjusted(in + 1, in + 1, -in - 1, -in - 1);
        Region ring(whole);
        if (empty.width() > 1 && empty.height() > 1) ring -= Region(Rect(std::ceil(empty.left()), std::ceil(empty.top()), std::floor(empty.width()) - 1, std::floor(empty.height()) - 1));
        effects->addRepaint(ring);
    }

    // Four sides instead of a whole window of transparent pixels; each point carries its place in the window
    static void band(std::vector<GLVertex2D> &v, double w, double h, double out, double in) {
        const auto side = [&](float x, float y, float x2, float y2) {
            const auto p = [](float x, float y) { return GLVertex2D{.position = QVector2D(x, y), .texcoord = QVector2D(x, y)}; };
            v.insert(v.end(), {p(x, y), p(x2, y), p(x2, y2), p(x, y), p(x2, y2), p(x, y2)});
        };
        side(-out, -out, w + out, in); side(-out, h - in, w + out, h + out);
        side(-out, in, in, h - in); side(w - in, in, w + out, h - in);
    }
    void glows(const Brush &b, const Paint &paint, double from, double reach, double lit) {
        if (!shader && !broken) {
            shader = ShaderManager::instance()->generateCustomShader(ShaderTrait::MapTexture | ShaderTrait::TransformColorspace, QByteArray(), QByteArray(code));
            broken = !shader;
            if (shader) at = {shader->uniformLocation("size"), shader->uniformLocation("radius"), shader->uniformLocation("from"), shader->uniformLocation("reach"), shader->uniformLocation("angle"), shader->uniformLocation("strength"), shader->uniformLocation("grown"), shader->uniformLocation("count"), shader->uniformLocation("colours")};
        }
        if (!shader) return;
        const double k = b.viewport.scale(), w = std::round(b.w->width() * k), h = std::round(b.w->height() * k), edge = std::round(border.range * k);
        const double begin = from > 0 ? edge : 0, wide = from > 0 ? reach * k : from == 0 && reach > 0 ? edge : reach * k;
        if (wide == 0) return;
        const double radius = b.w->window()->borderRadius().topLeft() * k;
        const double out = wide > 0 ? begin + wide + 1 : 0, in = std::min({wide > 0 ? radius + 1 : -wide, w / 2, h / 2});
        std::vector<GLVertex2D> v;
        band(v, w, h, out, in);
        ShaderBinder bind(shader.get());
        shader->setUniform(GLShader::Mat4Uniform::ModelViewProjectionMatrix, b.place());
        shader->setColorspaceUniforms(ColorDescription::sRGB, b.target.colorDescription(), RenderingIntent::Perceptual);
        shader->setUniform(at.size, QVector2D(w, h));
        shader->setUniform(at.radius, float(radius));
        shader->setUniform(at.from, float(begin));
        shader->setUniform(at.reach, float(wide));
        shader->setUniform(at.angle, float(turn > 0 ? std::fmod(M_PI / 4 + 2 * M_PI * now() / turn, 2 * M_PI) : M_PI / 4));
        shader->setUniform(at.strength, float(lit * b.data.opacity()));
        shader->setUniform(at.grown, float(grown(b.w)));
        shader->setUniform(at.count, paint.count);
        glUniform4fv(at.colours, paint.count, reinterpret_cast<const GLfloat *>(paint.colours.data()));
        fills(b, v);
    }
    double stray() const { return current.swing + 19; }          // as far as its light reaches
    void runs(const Brush &b, double lit) {
        if (!running && !stuck) {
            running = ShaderManager::instance()->generateCustomShader(ShaderTrait::MapTexture | ShaderTrait::TransformColorspace, QByteArray(), QByteArray(energy));
            stuck = !running;
            if (running) to = {running->uniformLocation("size"), running->uniformLocation("scale"), running->uniformLocation("clock"), running->uniformLocation("strength"), running->uniformLocation("grown"), running->uniformLocation("heads"), running->uniformLocation("current"), running->uniformLocation("colour"), running->uniformLocation("hot"), running->uniformLocation("corner"), running->uniformLocation("cornerColour")};
        }
        if (!running) return;
        const double k = b.viewport.scale(), w = std::round(b.w->width() * k), h = std::round(b.w->height() * k);
        const double out = std::max(current.count ? stray() : 0, corners.length > 0 ? corners.out + corners.width + 10 : 0) * k, in = std::min({(current.count ? stray() : 0) * k, w / 2, h / 2});
        std::vector<GLVertex2D> v;
        band(v, w, h, out, in);
        ShaderBinder bind(running.get());
        // it hurries and slows down along the way, as a round of the game does, and never stops
        const double lap = now() / current.lap, first = std::fmod(lap + .045 * std::sin(2 * M_PI * lap * 2), 1.);
        running->setUniform(GLShader::Mat4Uniform::ModelViewProjectionMatrix, b.place());
        running->setColorspaceUniforms(ColorDescription::sRGB, b.target.colorDescription(), RenderingIntent::Perceptual);
        running->setUniform(to.size, QVector2D(w, h));
        running->setUniform(to.scale, float(k));
        running->setUniform(to.clock, float(now()));
        running->setUniform(to.strength, float(lit * b.data.opacity()));
        running->setUniform(to.grown, float(grown(b.w)));
        running->setUniform(to.heads, current.count);
        running->setUniform(to.current, QVector4D(first < 0 ? first + 1 : first, current.length, current.swing, 0));
        running->setUniform(to.colour, current.colour);
        running->setUniform(to.hot, current.hot);
        running->setUniform(to.corner, QVector4D(corners.length, corners.width, corners.out, 0));
        running->setUniform(to.cornerColour, corners.colour);
        fills(b, v);
    }
    static void fills(const Brush &b, const std::vector<GLVertex2D> &v) {
        auto *vbo = GLVertexBuffer::streamingBuffer();
        vbo->reset();
        vbo->setVertices(v);
        b.draws(vbo);
    }

    QByteArray told;
    Paint border, around, within, off;
    Current current;
    Corners corners;
    double turn = 0;
    bool still = false, quiet = false, seen = false, broken = false, stuck = false;
    QPointer<EffectWindow> front, before;
    Clock::time_point since = Clock::now();
    QTimer clock;
    std::unique_ptr<GLShader> shader, running;
    struct { int size, radius, from, reach, angle, strength, grown, count, colours; } at{};
    struct { int size, scale, clock, strength, grown, heads, current, colour, hot, corner, cornerColour; } to{};
};

KWIN_EFFECT_FACTORY_SUPPORTED(Light, "light.json", return Light::supported();)
#include "light.moc"
