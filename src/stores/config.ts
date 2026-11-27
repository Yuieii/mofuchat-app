import { invoke } from "@tauri-apps/api/core";
import { onMounted, onUnmounted, reactive, watch } from "vue";
import { Log } from "../log";
import { listen } from "@tauri-apps/api/event";
import { getCurrentWebviewWindow } from "@tauri-apps/api/webviewWindow";
import { useI18n } from "vue-i18n";
import { fromBackendToJs } from "../i18n";
import { EventBus } from "./events";

export interface RGBColor {
    /** The red component ranged from 0 to 255. */
    r: number;
    /** The green component ranged from 0 to 255. */
    g: number;
    /** The blue component ranged from 0 to 255. */
    b: number;
}

export interface Service { 
    id: string;
    name: string;
    url: string;
    color: RGBColor;
    enabled: boolean;
    speech: boolean;
}

export interface VersionMigrations { 
    version: string;
}

export interface InternalConfigModel { 
    migrations: VersionMigrations;
}

export interface SpeechConfig extends SpeechDictionary {
    voice: string;
    volume: number;
    rate: number;
    pitch: number;
}

export interface AppConfig { 
    darkMode: boolean;
    lang: string;
}

export type MofuWindowStyles = "normal" | "mica" | "acrylic" | "vibrancy" | "glass";

export interface MofuConfig { 
    windowStyle: MofuWindowStyles;
    accentProfile: { hue: number, saturation: number };
}

export interface Config { 
    speech: SpeechConfig;
    app: AppConfig;
    mofu: MofuConfig;
}

export interface ConfigModel { 
    config: Config;
    __internal__: InternalConfigModel;
    services: Service[];
}

export interface SpeechDictionary {
    dictionary: ([from: string, to: string])[];
}

export interface Preferences {
    config: ConfigModel;
    speechDict: SpeechDictionary;
}

const logger = Log.createLogger("ConfigStore");

export const ConfigStore = reactive({
    data: <Preferences | null>null,
    isLoading: false,

    generic<T, C>(container: () => C | undefined, visitor: (container: C) => T) {
        const config = container();
        if (!config) return;

        return visitor(config);
    },

    config<T>(visitor: (config: ConfigModel) => T) {
        return ConfigStore.generic(() => ConfigStore.data?.config, visitor);
    },

    dict<T>(visitor: (config: SpeechDictionary) => T) {
        return ConfigStore.generic(() => ConfigStore.data?.speechDict, visitor);
    },

    proxyGeneric<T, C>(container: () => C | undefined, visitor: (config: C) => T): { value: T | undefined } {
        const cx = container();
        const path: (string | symbol)[] = [];
        const proxy = new Proxy(cx!, {
            get(target, key) {
                path.push(key);
                return proxy;
            }
        });
        visitor(proxy);

        // @ts-ignore
        return new Proxy({}, {
            get(target, key) {
                if (key === "value") {
                    let obj: any = container();
                    for (const node of path) {
                        if (typeof obj !== "undefined") {
                            obj = obj[node];
                        }
                    }
                    
                    return obj;
                }
            },

            set(target, key: string | symbol, newValue): boolean {
                if (key === "value") {
                    let obj: any = container();
                    const lastNode = path.pop()!;
                    for (const node of path) {
                        if (typeof obj !== "undefined") {
                            obj = obj[node];
                        }
                    }

                    if (obj) {
                        obj[lastNode] = newValue;
                    }
                    return true;
                }

                return false;
            }
        });
    },

    proxy<T>(visitor: (config: ConfigModel) => T): { value: T | undefined } {
        return ConfigStore.proxyGeneric(() => ConfigStore.data?.config, visitor);
    },

    async loadConfig() {
        logger.log("Loading config...");
        this.isLoading = true;

        try {
            const config = await invoke<Preferences>("get_prefs");
            
            if (this.data == null) {
                this.data = reactive(config);
            } else {
                this.data.config = config.config;
                this.data.speechDict = config.speechDict;
            }
        } catch (ex) { 
            logger.error(ex);
        } finally {
            this.isLoading = false;
        }
    },

    async saveConfig() {
        if (this.data === null) return;
        logger.warn("Saving config...");
        logger.log(this.data);
        await invoke("set_prefs", { value: this.data });
    },
});

export function useConfig() {
    const promise = listen("mofu://settings/invalidated", event => {
        const commandLabel = event.payload;
        const currentLabel = getCurrentWebviewWindow().label;
        
        if (commandLabel != currentLabel) {
            console.log("Config invalidated, loading...");
            ConfigStore.loadConfig();
        }
    });

    const i18n = useI18n();

    watch(() => ConfigStore.data, (newValue, oldValue) => {
        const lang = ConfigStore.config(c => c.config.app.lang);
        const oldLang = i18n.locale.value;
        if (lang && oldLang != lang) {
            console.log("Set lang:", lang);
            const value = fromBackendToJs(lang);
            document.body.lang = value;
            i18n.locale.value = value;
        }
    }, {
        deep: true,
    })

    let resolver: (() => void) | null = null;
    const loaded = new Promise<void>(resolve => {
        resolver = resolve;
    });

    onMounted(async () => { 
        await ConfigStore.loadConfig();
        if (resolver) resolver();
    });

    onUnmounted(async () => { 
        const unlisten = await promise;
        unlisten();
    });
    
    return { loaded };
}