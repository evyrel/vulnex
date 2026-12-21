import { defineConfig } from "vite";

export default defineConfig({
  // Tauri only allows images from the local application origin.
  build: { assetsInlineLimit: 0 },
});
