import { ModuleNamespace } from "vite/types/hot.js";
import { EventBus } from "@/stores/events";

import en from "@/i18n/messages/en.json";
import ja from "@/i18n/messages/ja.json";
import zh_Hant from "@/i18n/messages/zh-Hant.json";
import { createI18n } from "vue-i18n";
import { ConfigStore } from "@/stores/config.ts";
import { makeConfigRef } from "@/composables/config";

export const messages =  {
    "en-US": en,
    "ja-JP": ja,
    "zh-Hant": zh_Hant,
};

export function fromBackendToJs(lang: string) {
    switch (lang) {
        case "zh_TW":
            return "zh-Hant";
        case "zh_CN":
            return "zh-Hant"; // For now we just fallback to this
        case "ja":
            return "ja-JP";
        default:
            return lang.replace(/_/g, "-");
    }
}

export function fromJsToBackend(lang: string) { 
    switch (lang) {
        case "zh-Hant":
            return "zh_TW";
        case "zh-Hans":
            return "zh_CN";
        default:
            return lang.replace(/-/g, "_");
    }
}

export type EventTypes = {
    langMessageUpdated: { lang: string, messages: object };
};

export const eventBus = new EventBus<EventTypes>();

const appLang = makeConfigRef({
    getFromConfig(c) {
        return c.config.app.lang;
    },
    defaultValue() {
        return "en";
    },
})

export function useAppI18n() {
    const i18n = createI18n({
        legacy: false,
        locale: fromBackendToJs(appLang.value),
        fallbackLocale: "zh-Hant",
        messages,
        numberFormats: {
            "zh-Hant": {
                decimal: { }
            },
        }
    });
    
    eventBus.on("langMessageUpdated", ev => { 
        console.log(ev);
        i18n.global.setLocaleMessage(ev.lang, ev.messages as any);
    });

    return i18n;
}

if (import.meta.hot) {
    function dispatchIfUpdated(name: string, module: ModuleNamespace | undefined) {
        if (module) {
            eventBus.dispatch("langMessageUpdated", {
                lang: name,
                messages: module.default
            });
        }
    }

    import.meta.hot.accept([
        "@/i18n/messages/en.json",
        "@/i18n/messages/ja.json",
        "@/i18n/messages/zh-Hant.json",
    ], ([en, ja, zh_Hant]) => {
        dispatchIfUpdated("en-US", en);
        dispatchIfUpdated("ja-JP", ja);
        dispatchIfUpdated("zh-Hant", zh_Hant);
    });
}