import { defineConfig } from "astro/config";
import { gestures, nako, texts } from "./tools.mjs";

export default defineConfig({
  site: "https://nakaros.app",
  trailingSlash: "always",
  build: { assets: "_a", inlineStylesheets: "never" },
  devToolbar: { enabled: false },
  integrations: [gestures(), texts()],
  vite: { plugins: [nako()], worker: { format: "es", plugins: () => [nako()] }, build: { target: "es2022", cssTarget: ["chrome123", "firefox120", "safari17.5"],      // they know light-dark(); rewritten for older ones, the dark parts lose their text
    assetsInlineLimit: 0 } },
});
