import { listen } from "@tauri-apps/api/event";
import { definePlugin } from "./common";
import { inject, InjectionKey } from "vue";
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

enum LogLevel {
    Unknown,
    Trace,
    Debug,
    Info,
    Warn,
    Error,
}

interface LogEntry {
    timestamp: Date,
    target: string,
    level: LogLevel,
    message: string,
}

interface TauriLogPayload {
    level: LogLevel,
    message: string,
}

const loggingContext: InjectionKey<{ entries: LogEntry[] }> = Symbol("mofu.splitter.orientation");

export function useLogging() { 
    return inject(loggingContext) ?? (() => {
        throw new Error("Logging context is not provided");
    })();
}

export function createLogging() {
    return definePlugin({
        async install(app, ...options) {
            const logEntries: LogEntry[] = [];

            const unlisten = await listen<TauriLogPayload>("log://log", event => {
                const { payload } = event;
                const matches = payload.message.match(/\[(.*?)\]\[(.*?)\]\[(.*?)\]\[(?:.*?)\]\s(.*)/);
                if (!matches) return;

                const date = matches[1];
                const time = matches[2];
                const target = matches[3];
                const message = matches[4];

                const entry: LogEntry = {
                    timestamp: new Date(`${date} ${time} UTC`),
                    target,
                    level: payload.level,
                    message
                };

                logEntries.push(entry);

                const logger = Log.createLogger(`Backend/${target}`);
                logger.log(message);
            });

            app.provide(loggingContext, {
                entries: logEntries
            });

            app.onUnmount(() => {
                unlisten();
            });
        },
    });
}