import { ModuleNamespace } from "vite/types/hot.js";
import { EventBus } from "../stores/events";

import en from "./messages/en.json";
import ja from "./messages/ja.json";
import zh_Hant from "./messages/zh-Hant.json";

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
            return "zh-Hans";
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
        "./messages/en.json",
        "./messages/ja.json",
        "./messages/zh-Hant.json",
    ], ([en, ja, zh_Hant]) => {
        dispatchIfUpdated("en-US", en);
        dispatchIfUpdated("ja-JP", ja);
        dispatchIfUpdated("zh-Hant", zh_Hant);
    });
}