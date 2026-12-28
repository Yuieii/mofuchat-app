import { onMounted, onUnmounted, reactive, watch } from "vue";
import { Log } from "@/logging";
import { useI18n } from "vue-i18n";
import { fromBackendToJs } from "@/i18n";
import { Backend, Commands } from "@/backend";
import { Utils } from "@/utils";
import { useToasts } from "@/toast";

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
    write: boolean;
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
    speechFormat: string;
    excludeUser: string;

    commentLengthLimit: boolean;
    commentLength: number;
    nameLengthLimit: boolean;
    nameLength: number;
}

export interface AppConfig { 
    lang: string;
    logs: boolean;
    developerMode: boolean;
    testComments: string;
}

export type MofuWindowStyles = "normal" | "mica" | "acrylic" | "vibrancy" | "glass";

export interface TwitchConfig {
    getChannelPointMessage: boolean;
    exportChannelPointMessage: boolean;
    sharedChatGetForeignComment: boolean;
    sharedChatExportForeignComment: boolean;
    sharedChatMarkForeignComment: boolean;
    sharedChatSpeechForeignComment: boolean;
}

export interface YouTubeConfig {
    cutHandleAt: boolean;
}

export interface PlatformConfig {
    twitch: TwitchConfig;
    youtube: YouTubeConfig;
}

export interface AccentProfile {
    hue: number;
    saturation: number;
}

export interface IToggleable { 
    enabled: boolean;
}

export type Toggleable<T> = IToggleable & T;

export interface UIConfig { 
    darkMode: boolean;
    theme: string;
    windowStyle: MofuWindowStyles;
    accentProfile: AccentProfile;
    secondaryAccentProfile: Toggleable<AccentProfile>;
    shownLanding: boolean;
}

export interface NotificationSoundVariantConfig {
    enabled: boolean;
    file: string;
    volume: number;
}

export interface NotificationSoundConfig {
    mainSound: NotificationSoundVariantConfig;
    excludeUser: string;
}

export interface NotificationNotifyConfig {
    enabled: boolean;
    sound: boolean;
    excludeUser: string;
}

export interface NotificationConfig {
    sound: NotificationSoundConfig;
    notify: NotificationNotifyConfig;
}

export interface CommentConfig {
    excludeUser: string;
}

export interface Config { 
    speech: SpeechConfig;
    app: AppConfig;
    platform: PlatformConfig;
    notification: NotificationConfig;
    ui: UIConfig;
    comment: CommentConfig;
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

export async function startImportFromOneComme() {
    let services = ConfigStore.config(c => c.services);
    if (!services) return;

    // To safely overwrite settings we need to first disable all services
    // But first we have to send new config
    for (const service of services) {
        service.enabled = false;
    }

    await ConfigStore.saveConfig();

    // And then we make sure we turn off all of them here
    for (const service of services) {
        try {
            await Commands.toggleChannel(service.id);
        } catch {
            // ...
        }
    }

    // Then we read config from OneComme.
    await Commands.overwriteFromOneComme();
    await ConfigStore.loadConfig();

    // And then we turn on those enabled service here
    services = ConfigStore.config(c => c.services);
    if (!services) return;

    for (const service of services) {
        try {
            await Commands.toggleChannel(service.id);
        } catch {
            // ...
        }
    }
}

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
        this.isLoading = true;

        try {
            const config = await Promise.race([
                Commands.getPreferences(),
                (async () => {
                    await Utils.delay(5000);
                    throw new Error("Preference getting timed out");
                })()
            ]);
            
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
        await Commands.setPreferences(this.data);
    },
});

export function useConfig() {
    function handleInvalidated(commandLabel: string) { 
        const currentLabel = Backend.window.label;

        if (commandLabel != currentLabel) {
            console.log("Config invalidated, loading...");
            ConfigStore.loadConfig();
        }
    }

    const unlisten = Backend.addEventListener("mofu://settings/invalidated", handleInvalidated);

    const i18n = useI18n();

    watch(() => ConfigStore.data, () => {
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
        // Backend.removeEventListener("mofu://settings/invalidated", handleInvalidated);
        unlisten();
    });
    
    return { loaded };
}