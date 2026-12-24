// Changes the language of what is already on screen. Apart, so that the installer opens even without this module.
import QtQuick
import Nakar.Language

Item {
    function speak(code) { words.speak(code); }
    Language { id: words }
}
