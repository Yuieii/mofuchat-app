import { invoke } from "@tauri-apps/api/core";
import { listen, UnlistenFn } from "@tauri-apps/api/event";
import { path } from "@tauri-apps/api";
import { platform, version } from "@tauri-apps/plugin-os";
import { getCurrentWindow } from "@tauri-apps/api/window";
import { openPath, openUrl } from "@tauri-apps/plugin-opener";

import { BackendType, IBackend, ICommands, IPath, IPlatformInformation, IWindow } from "./common";
import { Preferences, Service } from "@/stores/config";
import { MofuComment } from "@/stores/events";
import { Unsafe } from "@/unsafe";
import { LogEntry, LogLevel } from "@/plugins/logging";
import { Log } from "@/log";

const Commands: ICommands = {
    clearComments() {
        return invoke<void>("clear_comments");
    },

    deleteComment(id: string) {
        return invoke<void>("delete_comment", { id });
    },

    openSettingsWindow() {
        return invoke<void>("open_settings_window");
    },

    openLogsWindow() {
        return invoke<void>("open_logs_window");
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
};

const eventHandlers = new Map<string, { callback: Function, unlisten: Promise<UnlistenFn> }[]>();
const logger = Log.createLogger("Adapter/Tauri");

interface TauriLogPayload {
    level: LogLevel,
    message: string,
}

function parseEntry(line: string): LogEntry | undefined {
    const matches = line.match(/\[(.*?)\]\[(.*?)\]\[(.*?)\]\[(.*?)\]\s(.*)/);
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

export const TauriBackend: IBackend = {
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

    async openUrl(url: string): Promise<void> {
        await openUrl(url);
    },

    async openPath(path: string): Promise<void> {
        await openPath(path);
    },

    addEventListener(type: string, callback: (ev: any) => void): void {
        const handlers = (() => {
            if (!eventHandlers.has(type)) {
                eventHandlers.set(type, []);
            }
            return eventHandlers.get(type)!;
        })();

        const unlistenPromise = listen(type, event => { 
            callback(event.payload);
        });

        handlers.push({
            callback,
            unlisten: unlistenPromise
        });
    },

    removeEventListener(type: string, callback: (...ev: any) => void): void {
        const handlers = (() => {
            if (!eventHandlers.has(type)) {
                eventHandlers.set(type, []);
            }
            return eventHandlers.get(type)!;
        })();

        const index = handlers.findIndex(c => c.callback === callback);
        if (index < 0) return;

        const [{ unlisten }] = handlers.splice(index, 1);

        (async () => { 
            (await unlisten)();
        })();
    },

    addLogListener(callback) {
        if (typeof logHandler !== "undefined") {
            this.removeEventListener("log://log", onLog);
        }
        
        logHandler = callback;
        this.addEventListener("log://log", onLog);
    },

    removeLogListener(callback) {
        this.removeEventListener("log://log", onLog);
    },
}