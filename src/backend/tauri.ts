import { invoke, isTauri } from "@tauri-apps/api/core";
import { listen, UnlistenFn } from "@tauri-apps/api/event";
import { app, path } from "@tauri-apps/api";
import { platform, version } from "@tauri-apps/plugin-os";
import { getCurrentWindow } from "@tauri-apps/api/window";
import { openPath, openUrl } from "@tauri-apps/plugin-opener";
import { open as openFileDialog } from "@tauri-apps/plugin-dialog";
import { check, Update } from "@tauri-apps/plugin-updater";
import { relaunch as relaunchApp } from "@tauri-apps/plugin-process";
import * as logging from "@tauri-apps/plugin-log";
import { readFile } from "@tauri-apps/plugin-fs";

import { BackendType, CommentQueryResponse, IBackend, IBackendImpl, ICommands, ILogger, IPath, IPlatformInformation, IWindow } from "./common";
import { Preferences, Service } from "@/stores/config";
import { MofuComment } from "@/stores/events";
import { Unsafe } from "@/unsafe";
import { LogEntry, LogLevel } from "@/plugins/logging";
import { Log } from "@/logging/frontend";

const Commands: ICommands = {
    createService() {
        return invoke<void>("create_service");    
    },

    clearComments() {
        return invoke<void>("clear_comments");
    },

    deleteComment(id: string) {
        return invoke<void>("delete_comment", { id });
    },

    openSettingsWindow() {
        return invoke<void>("open_settings_window");
    },

    openChangelogsWindow() {
        return invoke<void>("open_changelogs_window");
    },

    openLogsWindow() {
        return invoke<void>("open_logs_window");
    },

    openCommentsLogSearchWindow() {
        return invoke<void>("open_comments_log_search_window");
    },

    clearCommentsLog() {
        return invoke<void>("clear_comments_log");
    },

    queryComments(query) {
        return invoke<CommentQueryResponse[]>("query_comments", {
            query
        });
    },

    async readLogs(): Promise<LogEntry[]> {
        const logFile = await invoke<string>("read_logs");
        const matches = logFile.match(/(?:^|\n)\[(.*?)\]\[(.*?)\]\[(.*?)\]\[(?:.*?)\]\s(.*)/g);
        if (!matches) return [];

        const remoteEntries = matches.map(m => parseEntry(m)).filter(m => typeof m !== "undefined");
        return remoteEntries;
    },

    checkSupportsUrl(service: Service) {
        return invoke<boolean>("check_supports_url", { service });
    },

    toggleChannel(serviceId: string) {
        return invoke<void>("toggle_channel", { serviceId });
    },

    fetchCommentsFromMemory() {
        return invoke<MofuComment[]>("fetch_comments_from_memory");
    },

    getPreferences() {
        return invoke<Preferences>("get_prefs");
    },

    setPreferences(value: Preferences) {
        return invoke<void>("set_prefs", { value });
    },

    getOneCommePort() {
        return invoke<number | undefined>("get_onecomme_port");
    },

    getVersion() {
        return invoke<string>("get_version");
    },

    overwriteFromOneComme() {
        return invoke<Preferences>("overwrite_from_onecomme");
    },

    shutdown() {
        return invoke<never>("shutdown");
    },

    copyTemplates(): Promise<void> {
        return invoke<void>("copy_templates");
    },
    copyCommentsDatabase(): Promise<void> {
        return invoke<void>("copy_comments_database");
    },

    selfWindowAppear() {
        return invoke<void>("self_window_appear");
    }
};

const eventHandlers = new Map<string, { callback: Function, unlisten: Promise<UnlistenFn> }[]>();
const logger = Log.createLogger("Adapter/Tauri");

interface TauriLogPayload {
    level: LogLevel,
    message: string,
}

function parseEntry(line: string): LogEntry | undefined {
    const matches = line.match(/\[(\d{4}-\d{2}-\d{2})\]\[(.*?)\]\[(.*?)\]\[(.*?)\]\s(.*)/);
    if (!matches) return undefined;

    const date = matches[1];
    const time = matches[2];
    const target = matches[3];
    const levelTag = matches[4];
    const message = matches[5];

    const levels = ["-", "TRACE", "DEBUG", "INFO", "WARN", "ERROR"];
    const level = levels.indexOf(levelTag) ?? LogLevel.Trace;

    const entry: LogEntry = {
        timestamp: new Date(`${date}T${time}Z`),
        target,
        level,
        message
    };

    return entry;
}

let logHandler: ((entry: LogEntry) => void) | undefined;

function onLog(payload: TauriLogPayload) { 
    const entry = parseEntry(payload.message);
    if (!entry) return;
    logHandler && logHandler(entry);
}

export const TauriBackend: IBackendImpl = {
    get supported(): boolean {
        return isTauri();
    },

    get name() {
        return "Tauri";
    },

    get type(): BackendType {
        return "tauri";
    },

    get os(): IPlatformInformation {
        return {
            // We only officially ship to Windows or macOS. Running on other platforms is an UB.
            platform: Unsafe.inverseCovariance(platform()),
            version: version(),
        };
    },

    get path(): IPath {
        return path;
    },

    get window(): IWindow {
        return getCurrentWindow();
    },

    get commands() {
        return Commands;
    },

    get logger(): ILogger {
        return {
            trace(target, message) {
                invoke("plugin:log|log", {
                    level: 1,
                    message,
                    location: target
                });
            },
            debug(target, message) {
                invoke("plugin:log|log", {
                    level: 2,
                    message,
                    location: target
                });
            },
            info(target, message) {
                invoke("plugin:log|log", {
                    level: 3,
                    message,
                    location: target
                });
            },
            warn(target, message) {
                invoke("plugin:log|log", {
                    level: 4,
                    message,
                    location: target
                });
            },
            error(target, message) {
                invoke("plugin:log|log", {
                    level: 5,
                    message,
                    location: target
                });
            },
        };
    },

    async openUrl(url: string): Promise<void> {
        await openUrl(url);
    },

    async openPath(path: string): Promise<void> {
        await openPath(path);
    },

    appVersion() {
        return app.getVersion();
    },

    checkUpdate() {
        return check();
    },

    downloadUpdate(update: Update, callback) {
        console.log(update);
        return update.download(event => {
            const ev = event.event.toLowerCase();
            callback({
                // @ts-ignore
                event: ev,
                // @ts-ignore
                data: event.data
            })
        })
    },

    installUpdate(update: Update) {
        return update.install({
            restartAfterInstall: true
        });
    },

    async relaunch() {
        return (await relaunchApp()) as never;
    },

    addEventListener(type: string, callback: (ev: any) => void) {
        const unlistenPromise = listen(type, event => {
            callback(event.payload);
        });
        
        return async () => (await unlistenPromise)();
    },

    addLogListener(callback) {
        logHandler = callback;
        return this.addEventListener("log://log", onLog);
    },

    openFileDialog(options) {
        return openFileDialog(options);
    },

    async readFile(path) { 
        const buffer = await readFile(path);
        return buffer.buffer;
    }
};