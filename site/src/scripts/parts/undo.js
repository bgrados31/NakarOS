// The computer that went wrong
import { $, $$, calm, lines as say, tell } from "../dom.js";
export default part => {
  const screen = $("#undo", part), told = $("#undo-says", part), again = $("#undo-again", part); let boot = 0;
  const at = (where, text) => { screen.dataset.at = where; if (text) told.textContent = text };
  $$("[data-boot]", screen).forEach(b => b.addEventListener("click", () => {
    const where = b.dataset.boot; clearTimeout(boot); at("turning"); again.hidden = false; again.focus({ preventScroll: true });
    boot = setTimeout(() => { at(where, say.boot[where]); tell("nako", where === "today" ? { play: "scare" } : { play: "celebrate", say: say.saved }) }, calm ? 0 : 1300);
  }));
  again.addEventListener("click", () => { clearTimeout(boot); at("menu", say.boot.menu); $("[data-boot=yesterday]", screen).focus({ preventScroll: true }); again.hidden = true });
};
