import { Log } from "@/logging/frontend";
import { BackendType, IBackendImpl, ICommands, IPlatformInformation, IWindow } from "./common";
import buildInfo from "@/build.json";
import { Utils } from "@/utils";

const logger = Log.createLogger("Adapter/Dummy");

const Commands: Partial<ICommands> = {
    // @ts-ignore
    getPreferences() {
        return Promise.resolve({
            config: {
                config: {
                    app: {
                        lang: "zh-Hant"
                    },
                    ui: {
                        windowStyle: "normal",
                        accentProfile: {
                            hue: 350,
                            saturation: 30,
                        },
                        shownLanding: false,
                    },
                },
                services: [
                    {
                        id: crypto.randomUUID(),
                        name: "#",
                        color: {
                            r: 0, g: 0, b: 0
                        },
                        url: "",
                        write: true,
                        enabled: false,
                    }
                ]
            },
            speechDict: {
                dictionary: []
            }
        });
    },

    getOneCommePort() {
        return Promise.resolve(11180);
    },

    async overwriteFromOneComme() {
        await Utils.delay(2000);
        return await this.getPreferences!();
    },

    checkSupportsUrl(service) {
        return Promise.resolve(false);
    },

    setPreferences(value) {
        return Promise.resolve();
    },

    getVersion() {
        return Promise.resolve("?");
    },

    fetchCommentsFromMemory() {
        return Promise.resolve([]);
    },
};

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

    get os(): IPlatformInformation {
        return {
            platform: "windows",
            version: "0",
        }
    },

    // @ts-ignore
    get commands() {
        return Commands;
    },

    get window(): IWindow { 
        // @ts-ignore
        return {
            isMaximizable: () => Promise.resolve(false),
            isMaximized: () => Promise.resolve(false),
            isMinimizable: () => Promise.resolve(false),
            close: () => Promise.resolve(),
        }
    },

    appVersion() {
        return Promise.resolve(buildInfo.version);
    },

    addEventListener() {
        return () => { };
    },

    removeEventListener() { 

    },

    addLogListener(callback) {
        return () => { };
    },
}