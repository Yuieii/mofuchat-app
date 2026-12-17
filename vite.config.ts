import { defineConfig, Plugin } from "vite";
import vue from "@vitejs/plugin-vue";
import svgLoader from "vite-svg-loader";
import electron, { ElectronSimpleOptions } from "vite-plugin-electron/simple";
import process from "node:process";
import path from "node:path";
import { execSync } from "node:child_process";
const host = process.env.TAURI_DEV_HOST;

function defineVitePlugin(p: Plugin) {
  return p;
}

const svgTypesPlugin = () => defineVitePlugin({
  name: "generate-svg-types",
  buildStart() {
    try {
      execSync("deno --allow-read --allow-write build/generate-svg-types.ts", { stdio: "inherit" });
    } catch (ex) { 
      console.error(ex);
    }
  },
  configureServer(server) { 
    server.watcher.on("all", (event, filePath) => {
      if (filePath.endsWith("generate-svg-types.ts") || (filePath.endsWith(".svg") && (event === "add" || event === "unlink"))) {
        try {
          execSync("deno --allow-read --allow-write build/generate-svg-types.ts", { stdio: "inherit" });
        } catch (ex) {
          console.error(ex);
        }
      }
    });
  }
});

const calver = () => defineVitePlugin({
  name: "calver",
   buildStart() {
     try {
      console.log("Running build-time.ts");
      execSync("deno --allow-read --allow-write build/build-time.ts", { stdio: "inherit" });
    } catch (ex) { 
      console.error(ex);
    }
  },
  configureServer(server) { 
    server.watcher.on("all", (event, filePath) => {
      if (filePath.endsWith(".ts") || filePath.endsWith(".vue")) {
        try {
          execSync("deno --allow-read --allow-write build/build-time.ts", { stdio: "inherit" });
        } catch (ex) {
          console.error(ex);
        }
      }
    });
  }
});

const electronOptions: ElectronSimpleOptions = {
  main: {
    entry: "src-electron/main.ts",
    vite: {
      base: "./",
      plugins: [],
      resolve: {
        alias: {
          "@": path.resolve(__dirname, "src-electron"),
          "@frontend": path.resolve(__dirname, "src"),
        }
      },
    }
  },
  preload: {
    input: "src-electron/preload.ts",
    vite: {
      base: "./",
      plugins: [],
      resolve: {
        alias: {
          "@": path.resolve(__dirname, "src-electron"),
          "@frontend": path.resolve(__dirname, "src"),
        }
      },
    }
  },
  renderer: {}
};

// https://vite.dev/config/
export default defineConfig(() => ({
  plugins: [
    vue(), svgLoader(), svgTypesPlugin(), calver(),
    // electron(electronOptions)
  ],

  input: {
    main: "/index.html",
    splash: "/splash.html",
  },

  define: {
    "process.env": {},
  },

  resolve: {
    alias: {
      "@": path.resolve(__dirname, "src"),
    }
  },

  // Vite options tailored for Tauri development and only applied in `tauri dev` or `tauri build`
  //
  // 1. prevent Vite from obscuring rust errors
  clearScreen: false,
  // 2. tauri expects a fixed port, fail if that port is not available
  server: {
    port: 1420,
    strictPort: true,
    host: host || false,
    hmr: host
      ? {
          protocol: "ws",
          host,
          port: 1421,
        }
      : undefined,
    watch: {
      // 3. tell Vite to ignore watching `src-tauri`
      ignored: ["**/src-tauri/**"],
    },
  },
}));
