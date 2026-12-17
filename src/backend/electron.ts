import { ipcRenderer, shell } from "electron";
import { BackendType, IBackendImpl, ICommands, ILogger, IPath, IPlatformInformation, IWindow } from "./common";
import { Service, Preferences } from "@/stores/config";
import { platform } from "node:os";
import { Log } from "@/logging/frontend";

const Commands: ICommands = {
    createService() {
        return ipcRenderer.invoke("mofu://commands/create-service");
    },
    getPreferences() {
        return ipcRenderer.invoke("mofu://commands/get-prefs");
    },
    setPreferences(prefs: Preferences) {
        return ipcRenderer.invoke("mofu://commands/set-prefs", JSON.parse(JSON.stringify(prefs)));
    },
    checkSupportsUrl(service: Service) {
        return ipcRenderer.invoke("mofu://commands/check-supports-url", JSON.parse(JSON.stringify(service)));
    },
    fetchCommentsFromMemory() {
        return ipcRenderer.invoke("mofu://commands/fetch-comments-from-memory");
    },
    toggleChannel(serviceId) {
        return ipcRenderer.invoke("mofu://commands/toggle-channel", serviceId);
    },
    deleteComment(id) {
        return ipcRenderer.invoke("mofu://commands/delete-comment", id);
    },
    openSettingsWindow() {
        return ipcRenderer.invoke("mofu://commands/open-settings-window");
    },
    openChangelogsWindow() {
        return ipcRenderer.invoke("mofu://commands/open-changelogs-window");
    },
    openLogsWindow() {
        return ipcRenderer.invoke("mofu://commands/open-logs-window");
    },
    openCommentsLogSearchWindow() {
        return Promise.reject();
    },
    getOneCommePort() {
        return ipcRenderer.invoke("mofu://commands/get-onecomme-port");
    },
    clearComments() {
        return Promise.resolve();
    },
    queryComments(query) {
        return Promise.reject();
    },
    clearCommentsLog() {
        return Promise.reject();
    },
    readLogs() {
        return Promise.resolve([]);
    },
    getVersion() {
        return Promise.resolve("");
    },
    overwriteFromOneComme() {
        return Promise.reject();
    },
    shutdown() {
        return Promise.reject();
    },

    copyTemplates(): Promise<void> {
        return Promise.reject();
    },
    copyCommentsDatabase(): Promise<void> {
        return Promise.reject();
    },

    selfWindowAppear() {
        return Promise.resolve();
    },
};

const eventHandlerMap = new Map<Function, (event: Electron.IpcRendererEvent, payload: any) => void>();

export const ElectronBackend: IBackendImpl = {
    get supported() {
        return typeof ipcRenderer !== "undefined";
    },

    get name() { 
        return "Electron";
    },

    get type(): BackendType {
        return "electron";
    },

    get os(): IPlatformInformation { 
        const currentPlatform = platform();
        switch (currentPlatform) {
            case "darwin":
                return { platform: "macos", version: "26" };
            default:
                return { platform: "windows", version: "10" };
        }
    },

    get commands() {
        return Commands;
    },

    get window(): IWindow {
        return {
            label: process.argv.map(c => c.split("--mofu-window-label=")[1]).find(c => c)!,

            isMaximizable() {
                return Promise.resolve(true);
            },
            isMinimizable() {
                return Promise.resolve(true);
            },
            toggleMaximize() {
                return Promise.resolve();
            },
            isMaximized() {
                return Promise.resolve(false);
            },
            minimize() {
                return Promise.resolve();
            },
            close() {
                return Promise.resolve();
            },
            setTitle(title) {
                return Promise.resolve();
            },
        };
    },

    addEventListener(type: string, callback: (ev: any) => void) { 
        const fn = (event: Electron.IpcRendererEvent, payload: any) => {
            callback(payload);
        };

        ipcRenderer.on(type, fn);
        return () => ipcRenderer.off(type, fn);
    },

    get path(): IPath {
        return {
            async appDataDir(): Promise<string> {
                return "";
            }
        };
    },

    get logger(): ILogger {
        return {
            trace(target, message) {  
                const logger = Log.createLogger(target);
                logger.log(message);
            },
            debug(target, message) {  
                const logger = Log.createLogger(target);
                logger.log(message);
            },
            info(target, message) {  
                const logger = Log.createLogger(target);
                logger.log(message);
            },
            warn(target, message) {  
                const logger = Log.createLogger(target);
                logger.warn(message);
            },
            error(target, message) {  
                const logger = Log.createLogger(target);
                logger.error(message);
            },
        }
    },

    appVersion() {
        return Promise.reject();
    },

    async openUrl(url) {
        shell.openExternal(url);
    },

    async openPath(path) {
        
    },

    checkUpdate() {
        return Promise.reject();
    },

    downloadUpdate(update, callback) {
        return Promise.reject();
    },

    installUpdate(update) {
        return Promise.reject();
    },

    relaunch() {
        return Promise.reject();
    },

    addLogListener(callback) {
        return () => { }
    },

    openFileDialog(options) {
        return Promise.reject();
    },

    readFile(path) {
        return Promise.reject();
    },
};