import { IBackend } from "./common";
import { DummyBackend } from "./dummy";
import { Log } from "@/logging/frontend";
import { TauriBackend } from "./tauri";

const backend: IBackend = await (async () => {
    // @ts-ignore
    const { ElectronBackend } = window.electronAPI ? await import("./electron") : { ElectronBackend: null };

    const logger = Log.createLogger("Adapter");
    const result = [TauriBackend, ElectronBackend, DummyBackend].find(b => b && b.supported)!;
    logger.log("Using backend: " + result.name);
    return result;
})();

function proxy<T extends object>(fn: () => T): T {
    return new Proxy<T>(fn(), {
        get(target, p, receiver) { 
            // @ts-ignore
            return fn()[p];
        },
        set(target, p, newValue, receiver) {
            // @ts-ignore
            fn()[p] = newValue;
            return true;
        },
        construct(target, argArray, newTarget) {
            // @ts-ignore
            return new fn(...argArray);
        },
        apply(target, thisArg, argArray) {
            // @ts-ignore
            return Function.apply.apply(fn, ...argArray);
        },
        has(target, p) {
            return Object.hasOwn(fn(), p);
        },
        getPrototypeOf(target) {
            return Object.getPrototypeOf(fn());
        },
        setPrototypeOf(target, v) { 
            Object.setPrototypeOf(fn(), v);
            return true;
        },
    });
}

export const Backend = proxy(() => backend);
export const Commands = proxy(() => backend.commands);