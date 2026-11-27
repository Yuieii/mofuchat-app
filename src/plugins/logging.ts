import { listen } from "@tauri-apps/api/event";
import { definePlugin } from "./common";
import { inject, InjectionKey, Ref, ref } from "vue";
import { Log } from "../log";


/*

    /// A level lower than all log levels.
    Off,
    /// Corresponds to the `Error` log level.
    Error,
    /// Corresponds to the `Warn` log level.
    Warn,
    /// Corresponds to the `Info` log level.
    Info,
    /// Corresponds to the `Debug` log level.
    Debug,
    /// Corresponds to the `Trace` log level.
    Trace,

*/

export enum LogLevel {
    Trace = 1,
    Debug,
    Info,
    Warn,
    Error,
}

export interface LogEntry {
    timestamp: Date,
    target: string,
    level: LogLevel,
    message: string,
}

interface TauriLogPayload {
    level: LogLevel,
    message: string,
}

const loggingContext: InjectionKey<{ entries: Ref<LogEntry[]> }> = Symbol("mofu.logging");

export function useLogging() {
    return inject(loggingContext) ?? (() => {
        throw new Error("Logging context is not provided");
    })();
}

export function parseEntry(line: string): LogEntry | undefined {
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

export function createLogging() {
    return definePlugin({
        async install(app, ...options) {
            const logEntries = ref<LogEntry[]>([]);

            app.provide(loggingContext, {
                entries: logEntries
            });

            const unlisten = listen<TauriLogPayload>("log://log", event => {
                const { payload } = event;

                const entry = parseEntry(payload.message);
                if (!entry) return;

                logEntries.value.push(entry);

                const threshold = 1000;
                if (logEntries.value.length > threshold) {
                    logEntries.value.splice(0, logEntries.value.length - threshold);
                }

                const logger = Log.createLogger(`Backend/${entry.target}`);
                logger.log(entry.message);
            });

            app.onUnmount(async () => {
                (await unlisten)();
            });
        },
    });
}