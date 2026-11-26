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

export interface SpeechConfig {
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

const logger = Log.createLogger("ConfigStore");

export const ConfigStore = reactive({
    data: <ConfigModel | null>null,
    isLoading: false,

    async loadConfig() {
        logger.log("Loading config...");
        this.isLoading = true;

        try {
            const config = await invoke<ConfigModel>("get_prefs");
            
            if (this.data == null) {
                this.data = reactive(config);
            } else {
                this.data.config = config.config;
                this.data.services = config.services;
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
        const lang = newValue?.config.app.lang;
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