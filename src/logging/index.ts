import util from "util";
import { Backend } from "@/backend";

interface LoggerInterface {
    log(...data: unknown[]): void;
    warn(...data: unknown[]): void;
    error(...data: unknown[]): void;
}

export const Log = {
    createDummy(): LoggerInterface {
        return new Proxy(console, {
            get(target, p, receiver) {
                return () => { };
            },
        });
    },

    createLogger(name: string): LoggerInterface {
        return {
            log: (format, ...args) => Backend.logger.info(name, util.format(format, ...args)),
            warn: (format, ...args) => Backend.logger.warn(name, util.format(format, ...args)),
            error: (format, ...args) => Backend.logger.error(name, util.format(format, ...args)),
        };
    },
}