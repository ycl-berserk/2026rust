import { defineConfig } from "vite";
import react from "@vitejs/plugin-react";
import tailwindcss from "@tailwindcss/vite";

// Keep the static playground out of the normal Web client served by Rust.
export default defineConfig({
  root: "demo",
  base: "./",
  publicDir: false,
  plugins: [react(), tailwindcss()],
  build: {
    outDir: "../../docs/demo",
    emptyOutDir: true,
    modulePreload: false,
  },
});
