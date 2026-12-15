import { app, BrowserWindow, net, protocol } from "electron";
import { ipcMain } from "electron/main";

import path from "node:path";
import process from "node:process";
import os, { platform } from "node:os";

import type { Preferences, Service } from "@frontend/stores/config";
import type { MofuAppEvent, MofuComment, MofuEvent } from "@frontend/stores/events";
import { Result } from "@frontend/fp";

import { fileURLToPath, pathToFileURL } from "node:url";
import { AdapterRegistry } from "@/services";
import { channel, Sender } from "@/broadcast";
import { createBrowserWindow, Prefs } from "@/prefs";

import * as serviceCommands from "@/services/commands.ts";
import { exists, existsSync, statSync } from "node:fs";

// const __dirname = path.dirname(fileURLToPath(import.meta.url));

export class PathResolver {
    dataDir() {
        return process.platform === "win32" ?
            process.env.APPDATA ?? path.resolve(os.homedir(), "AppData", "Roaming") :
            process.platform === "darwin" ?
                path.resolve(os.homedir(), "Library", "Application Support") :
                process.env.XDG_DATA_HOME ?? path.resolve(os.homedir(), ".local", "share");
    }

    appDataDir() {
        return path.resolve(this.dataDir(), "com.yuieii.mofuchat");
    }
}

export class AppContext { 
    #comments: MofuComment[] = [];
    #registry: AdapterRegistry;
    #path = new PathResolver();
    #preferences: Prefs;
    #eventTx: Sender<MofuAppEvent>;
    #serviceTx: Sender<MofuEvent>;
    #windows: BrowserWindow[] = [];

    constructor() {
        const [ eventTx, _a ] = channel<MofuAppEvent>(512);
        const [ serviceTx, _b ] = channel<MofuEvent>(512);

        const preferences = Result.run(() => Prefs.tryFromLocal(this))
            .orElseTry(() => Prefs.tryFromOneComme(this))
            .toSuccess()
            .orElseGet(() => Prefs.default());
        
        this.#eventTx = eventTx;
        this.#serviceTx = serviceTx;
        this.#preferences = preferences;
        this.#registry = new AdapterRegistry(this);
    }

    get eventTx() {
        return this.#eventTx;
    }

    get serviceTx() {
        return this.#serviceTx;
    }

    get comments() {
        return this.#comments;
    }

    get registry() {
        return this.#registry;
    }

    get path() {
        return this.#path;
    }

    get prefs() {
        return this.#preferences;
    }

    get preferences() {
        return this.#preferences.get();
    }

    get windows() {
        return this.#windows;
    }

    async deleteComment(id: string) {
        console.log("Deleteing comment", id);
        this.#comments = this.#comments.filter(c => c.data.id != id);
        this.#eventTx.send({
            event: "commentDeleted",
            data: { id }
        });
    }

    pushComment(comment: MofuComment) { 
        this.serviceTx.send({
            event: "commentCreated",
            data: comment
        });

        this.comments.push(comment);
    }
}

function loadURL(win: BrowserWindow, pathname: string) {
    const url = new URL("app://" + pathname);
    if (process.env.VITE_DEV_SERVER_URL) {
        console.log("Loading from vite: " + pathname);
        win.loadURL(process.env.VITE_DEV_SERVER_URL + url.pathname.substring(1));
    } else {
        console.log("Loading from app protocol: " + pathname);
        win.loadURL(url.toString());
    }
}

console.log("Test");
const context = new AppContext();

protocol.registerSchemesAsPrivileged([
    {
        scheme: "app",
        privileges: {
            standard: true,
            secure: true,
            supportFetchAPI: true,
            corsEnabled: true,
        }
    }
]);

(async () => {
    await app.whenReady();

    protocol.handle("app", request => { 
        const { pathname } = new URL(request.url);
        const decoded = decodeURIComponent(pathname);
        const distDir = path.resolve(__dirname, "../dist");;
        const candidate = path.resolve(distDir, `.${decoded}`);

        const isInsideDist = candidate === distDir || candidate.startsWith(`${distDir}${path.sep}`);
        const isExistingFile = isInsideDist && existsSync(candidate) && statSync(candidate).isFile();

        const targetFile = isExistingFile ? candidate : path.resolve(__dirname, "../index.html");
        return net.fetch(pathToFileURL(targetFile).toString());
    });

    const win = createBrowserWindow(context, "main", {
        width: 1280,
        height: 720,
        minWidth: 640,
        minHeight: 640,
    });

    if (platform() === "darwin") {
        win.setWindowButtonVisibility(true);
        win.setWindowButtonPosition({ x: 17, y: 17 });
    }

    context.windows.push(win);

    ipcMain.handle("mofu://commands/get-prefs", async event => {
        return JSON.parse(JSON.stringify(context.preferences));
    });

    ipcMain.handle("mofu://commands/set-prefs", async (event, prefs: Preferences, label: string) => { 
        context.prefs.set(context, prefs);
        Prefs.invalidateFrontend(context, label);
    });
    
    ipcMain.handle("mofu://commands/fetch-comments-from-memory", async (event) => { 
        return await serviceCommands.fetchCommentsFromMemory(context);
    });

    ipcMain.handle("mofu://commands/toggle-channel", async (event, serviceId: string) => { 
        return await serviceCommands.toggleChannel(context, serviceId);
    });

    ipcMain.handle("mofu://commands/check-supports-url", async (event, service: Service) => {
        return await serviceCommands.checkSupportsUrl(context, service);
    });

    ipcMain.handle("mofu://commands/open-logs-window", async (event) => { 
        const win = createBrowserWindow(context, "logs", {
            width: 400,
            height: 600,
            minWidth: 400,
            minHeight: 600,
        });

        context.windows.push(win);

        try {
            if (process.env.VITE_DEV_SERVER_URL) {
                console.log("Loading from vite");
                win.loadURL(process.env.VITE_DEV_SERVER_URL + "logs");
            } else {
                console.log("Loading from file");
                win.loadFile(path.resolve(__dirname, "../logs"));
            }
            win.webContents.on("did-finish-load", onLoad);
            win.on("closed", () => { 
                const index = context.windows.findIndex(w => w.id === win.id);
                if (index >= 0) {
                    context.windows.splice(index, 1);
                }
            });
        } catch (ex) {
            console.error("Error while loading web page", ex);
        }
    });

    ipcMain.handle("mofu://commands/open-settings-window", async (event) => { 
        const win = createBrowserWindow(context,"settings", {
            width: 900,
            height: 600,
            minWidth: 900,
            minHeight: 600,
        });

        context.windows.push(win);

        try {
            loadURL(win, "/settings");
            win.webContents.on("did-finish-load", onLoad);
            win.on("closed", () => {
                const index = context.windows.findIndex(w => w.id === win.id);
                if (index >= 0) {
                    context.windows.splice(index, 1);
                }
            });
        } catch (ex) {
            console.error("Error while loading web page", ex);
        }
        
    });

    process.on("unhandledRejection", reason => { 
        console.error("Unhandled rejection:", reason);
    });

    (async () => {
        const prefs = context.preferences;
        const ids = prefs.config.services.map(s => s.id);

        for (const id of ids) {
            await serviceCommands.toggleChannel(context, id);
        }
    })();

    let loaded = false;
    async function onLoad() {
        if (loaded) return;
        loaded = true;

        console.log("Starting event message loop");
        
        (async () => {
            const rx = context.serviceTx.subscribe();
            while (true) {
                console.log("service event recv wait next...")
                const event = await rx.recv();
                console.log("emit service event:", event);

                for (const win of context.windows) {
                    try {
                        win.webContents.send("mofu://services/event", event);
                    } catch (ex) {
                        console.error("Error while sending service event:", ex);
                    }
                }
            }
        })();

        (async () => {
            const rx = context.eventTx.subscribe();
            while (true) {
                console.log("app event recv wait next...")
                const event = await rx.recv();
                console.log("emit app event:", event);

                for (const win of context.windows) {
                    try {
                        win.webContents.send("mofu://app/event", event);
                    } catch (ex) {
                        console.error("Error while sending app event:", ex);
                    }
                }
            }
        })();
    }

    try {
        loadURL(win, "/");

        let isQuitting = false;
        app.on("before-quit", () => {
            isQuitting = true;
        });

        win.on("close", event => { 
            if (isQuitting) return;
            event.preventDefault();
            win.hide();
        });

        app.on("activate", event => { 
            win.show();
        });

        win.webContents.on("did-finish-load", onLoad);
    } catch (ex) {
        console.error("Error while loading web page", ex);
    }
})();