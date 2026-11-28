import { LogEntry } from "@/plugins/logging";
import { Preferences, Service } from "@/stores/config";
import { MofuComment } from "@/stores/events";

export type BackendType = "tauri" | "electron";

export type OSPlatform = "windows" | "macos";

export interface IPlatformInformation {
    platform: OSPlatform;
    version: string;
}

export interface ICommands {
    clearComments(): Promise<void>;
    deleteComment(id: string): Promise<void>;
    openSettingsWindow(): Promise<void>;
    openLogsWindow(): Promise<void>;
    readLogs(): Promise<LogEntry[]>;
    checkSupportsUrl(service: Service): Promise<boolean>;
    toggleChannel(serviceId: string): Promise<void>;
    fetchCommentsFromMemory(): Promise<MofuComment[]>;
    getPreferences(): Promise<Preferences>;
    setPreferences(value: Preferences): Promise<void>;
}

export interface IWindow {
    label: string;

    isMinimizable(): Promise<boolean>;
    minimize(): Promise<void>;
    isMaximizable(): Promise<boolean>;
    toggleMaximize(): Promise<void>;
    isMaximized(): Promise<boolean>;
    close(): Promise<void>;
}

export interface IPath { 
    appDataDir(): Promise<string>;
}

export interface EventHandlerTypes { 
    // "log://log": LogEntry,
}

export interface IBackend {
    type: BackendType;
    os: IPlatformInformation;
    commands: ICommands;
    window: IWindow;
    path: IPath;

    openUrl(url: string): Promise<void>;
    openPath(path: string): Promise<void>;

    addEventListener<K extends keyof EventHandlerTypes>(type: K, callback: (ev: EventHandlerTypes[K]) => void): void;
    addEventListener<T>(type: string, callback: (ev: T) => void): void;

    removeEventListener<K extends keyof EventHandlerTypes>(type: K, callback: (ev: EventHandlerTypes[K]) => void): void;
    removeEventListener<T>(type: string, callback: (ev: T) => void): void;

    addLogListener(callback: (entry: LogEntry) => void): void;
    removeLogListener(callback: (entry: LogEntry) => void): void;
}