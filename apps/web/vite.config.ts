import { readFileSync } from "node:fs";

import tailwindcss from "@tailwindcss/vite";
import basicSsl from "@vitejs/plugin-basic-ssl";
import react from "@vitejs/plugin-react";
import { defineConfig } from "vite";
import { VitePWA } from "vite-plugin-pwa";

export default defineConfig(({ command }) => {
  const cert = process.env.DEV_TLS_CERT;
  const key = process.env.DEV_TLS_KEY;
  if (command === "serve" && Boolean(cert) !== Boolean(key)) {
    throw new Error("Setel DEV_TLS_CERT dan DEV_TLS_KEY bersama-sama.");
  }

  return {
    plugins: [
      react(),
      tailwindcss(),
      ...(command === "serve" && !cert ? [basicSsl()] : []),
      VitePWA({
        registerType: "autoUpdate",
        injectRegister: "auto",
        manifest: {
          name: "Piutang Reza Putra",
          short_name: "Piutang Toko",
          description: "Aplikasi Buku Piutang & Penjualan Kredit Toko Reza Putra",
          theme_color: "#0f4c3a",
          background_color: "#f8fafc",
          display: "standalone",
          orientation: "portrait",
          start_url: "/",
          icons: [
            {
              src: "/icons/icon-192x192.png",
              sizes: "192x192",
              type: "image/png",
              purpose: "any",
            },
            {
              src: "/icons/icon-512x512.png",
              sizes: "512x512",
              type: "image/png",
              purpose: "any",
            },
            {
              src: "/icons/icon-512x512.png",
              sizes: "512x512",
              type: "image/png",
              purpose: "maskable",
            },
          ],
        },
        workbox: {
          globPatterns: ["**/*.{js,css,html,ico,png,svg,woff,woff2}"],
          navigateFallbackDenylist: [/^\/api/],
        },
      }),
    ],
    server: {
      host: "127.0.0.1",
      https: command === "serve" && cert && key
        ? { cert: readFileSync(cert), key: readFileSync(key) }
        : undefined,
      proxy: {
        "/api": {
          target: process.env.DEV_API_ORIGIN ?? "http://127.0.0.1:3000",
          changeOrigin: true,
          secure: false,
        },
      },
    },
  };
});
