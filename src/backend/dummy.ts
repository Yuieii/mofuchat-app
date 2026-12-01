import { Log } from "@/log";
import { BackendType, IBackendImpl } from "./common";

const logger = Log.createLogger("Adapter/Dummy");

export const DummyBackend: IBackendImpl = { 
    get supported() {
        return true;
    },

    get name() {
        return "Dummy";
    },

    get type(): BackendType {
        return "dummy";
    },

    // @ts-ignore
    get commands() {
        return {};
    },

    // @ts-ignore
    get window() { 

    },

    addEventListener() {
        return () => { };
    },

    removeEventListener() { 

    },
}