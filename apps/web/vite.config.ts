import { defineConfig } from "vite";

// In development the page and the API share an origin through this proxy, so
// no CORS setup is needed. The target is the server's default address.
const server = "http://127.0.0.1:8080";
const proxy = {
  "/api": { target: server },
  "/health": { target: server },
  "/ws": { target: server, ws: true },
};

export default defineConfig({
  server: { port: 5173, strictPort: true, proxy },
  preview: { port: 5173, strictPort: true, proxy },
  build: { target: "es2022" },
});
