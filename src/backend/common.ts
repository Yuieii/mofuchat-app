import { LogEntry } from "@/plugins/logging";
import { Preferences, Service } from "@/stores/config";
import { MofuComment } from "@/stores/events";

export type BackendType = "tauri" | "electron" | "dummy";

export type OSPlatform = "windows" | "macos";

export interface IPlatformInformation {
    platform: OSPlatform;
    version: string;
}

export interface CommentQueryResponse { 
    id: string;
    serviceId: string;
    userId: string;
    comment: string;
    createdAt: string;
}

export interface CommentQuery {
    idPattern: string;
    userIdPattern: string;
    displayNamePattern: string;
    commentPattern: string;
    startTimestamp: string;
    endTimestamp: string;
    order: "ASC" | "DESC";
}

export interface ICommands {
    createService(): Promise<void>;
    clearComments(): Promise<void>;
    deleteComment(id: string): Promise<void>;
    openSettingsWindow(): Promise<void>;
    openLogsWindow(): Promise<void>;
    openChangelogsWindow(): Promise<void>;
    openCommentsLogSearchWindow(): Promise<void>;
    clearCommentsLog(): Promise<void>;
    queryComments(query: CommentQuery): Promise<CommentQueryResponse[]>;
    readLogs(): Promise<LogEntry[]>;
    checkSupportsUrl(service: Service): Promise<boolean>;
    toggleChannel(serviceId: string): Promise<void>;
    fetchCommentsFromMemory(): Promise<MofuComment[]>;
    getPreferences(): Promise<Preferences>;
    setPreferences(value: Preferences): Promise<void>;
    getOneCommePort(): Promise<number | undefined>;
    getVersion(): Promise<string>;
    overwriteFromOneComme(): Promise<Preferences>;
    shutdown(): Promise<never>;

    copyTemplates(): Promise<void>;
    copyCommentsDatabase(): Promise<void>;

    selfWindowAppear(): Promise<void>;
}

export interface IWindow {
    label: string;

    setTitle(title: string): Promise<void>;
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

export interface ILogger { 
    trace(target: string, message: string): void;
    debug(target: string, message: string): void;
    info(target: string, message: string): void;
    warn(target: string, message: string): void;
    error(target: string, message: string): void;
}

export interface EventHandlerTypes { 
    // "log://log": LogEntry,
}

export interface IBackendImpl extends IBackend { 
    supported: boolean;
}

export type UnlistenTicket = () => void;

export interface UpdaterStartedEvent {
    event: "started";
    data: {
        contentLength: number;
    }
};

export interface UpdaterProgressEvent {
    event: "progress";
    data: {
        chunkLength: number;
    }
}

export interface UpdaterFinishedEvent {
    event: "finished";
    data: undefined
};

export type UpdaterEvent =
    | UpdaterStartedEvent
    | UpdaterProgressEvent
    | UpdaterFinishedEvent;

export interface UpdateCheckResult {
    version: string;
    body?: string;
}

export interface FileFilter {
    name: string;

    /** Example: `["mp3", "ogg"]` */
    extensions: string[];
}

export interface OpenFileDialogOptions {
    title?: string;
    pickerMode?: "document" | "media" | "image" | "video";
    filters?: FileFilter[];
}

export interface IBackend {
    type: BackendType;
    name: string;
    
    os: IPlatformInformation;
    commands: ICommands;
    window: IWindow;
    path: IPath;
    logger: ILogger;

    appVersion(): Promise<string>;

    openUrl(url: string): Promise<void>;
    openPath(path: string): Promise<void>;

    checkUpdate(): Promise<UpdateCheckResult | null>;

    downloadUpdate(update: UpdateCheckResult, callback: (event: UpdaterEvent) => void): Promise<void>;
    installUpdate(update: UpdateCheckResult): Promise<void>;
    relaunch(): Promise<never>;

    addEventListener<K extends keyof EventHandlerTypes>(type: K, callback: (ev: EventHandlerTypes[K]) => void): UnlistenTicket;
    addEventListener<T>(type: string, callback: (ev: T) => void): UnlistenTicket;

    openFileDialog(options: OpenFileDialogOptions): Promise<string | null>;

    addLogListener(callback: (entry: LogEntry) => void): UnlistenTicket;

    readFile(path: string): Promise<ArrayBuffer>;
}