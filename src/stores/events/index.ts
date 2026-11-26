import { listen } from "@tauri-apps/api/event";
import { onUnmounted, reactive } from "vue";

import { MofuAppEvent, MofuAppEventTypeLookup, MofuComment, type MofuEvent } from "./typings";
import { Utils } from "../../utils";
import { invoke } from "@tauri-apps/api/core";
import {ConfigStore} from "../config.ts";
export * from "./typings";

export const EventStore = reactive({
    events: <(MofuEvent & { key: string })[]>[
        // {
        //     event: "requiresSignIn",
        //     data: {
        //         platform: "twitch",
        //         code: "AAAAAAAA",
        //         url: "#",
        //         expiresIn: 1800
        //     }
        // }
    ],

    cleanupEvents(keep: number = 0) {
        this.events.splice(0, this.events.length - keep);
    }
});

export class EventBus<I extends object> extends EventTarget {
    public addEventListener<K extends keyof I>(type: K, callback: (ev: I[K]) => void): void;
    public addEventListener(type: string, callback: (ev: unknown) => void, options?: AddEventListenerOptions | boolean): void
    public addEventListener(type: string, callback: (ev: unknown) => void, options?: AddEventListenerOptions | boolean): void {
        super.addEventListener(`mofu://${type}`, ev => {
            // `ev` should be a CustomEvent since we always use that.
            if (ev instanceof CustomEvent) {
                callback(ev.detail);
            }
        }, options);
    }

    public on<K extends keyof I>(type: K, listener: (ev: I[K]) => void): void;
    public on(type: string, listener: (ev: unknown) => void, options?: boolean | AddEventListenerOptions): void;
    public on(type: string, listener: (ev: unknown) => void, options?: boolean | AddEventListenerOptions): void {
        super.addEventListener(`mofu://${type}`, ev => {
            // `ev` should be a CustomEvent since we always use that.
            if (ev instanceof CustomEvent) {
                listener(ev.detail);
            }
        }, options);
    }

    public dispatch<K extends keyof I>(type: K, payload: I[K]): void;
    public dispatch(type: string, payload: unknown): void;
    public dispatch(type: string, payload: unknown): void {
        super.dispatchEvent(new CustomEvent(`mofu://${type}`, {
            detail: payload
        }));
    }
}

export function useMofuAppEvents() {
    const eventBus = new EventBus<MofuAppEventTypeLookup>();
    const promise = listen<MofuAppEvent>("mofu://app/event", event => {
        eventBus.dispatch(event.payload.event, event.payload.data);
    });

    onUnmounted(async () => {
        const unlisten = await promise;
        unlisten();
    });

    return { eventBus };
}

// const requireSignInPlatforms = new Set<string>();

let voices = speechSynthesis.getVoices();

speechSynthesis.addEventListener("voiceschanged", () => {
    voices = speechSynthesis.getVoices();
})

function speechComment(comment: MofuComment) {
    const config = ConfigStore.data?.config.speech;
    if (!config) return;

    const service = ConfigStore.data?.services.find(s => s.id === comment.id);
    if (!service) return;
    if (!service.speech) return;

    const utterance = new SpeechSynthesisUtterance(comment.data.comment);

    utterance.voice = voices.find(c => c.name === config.voice) ?? null;
    utterance.rate = config.rate;
    utterance.pitch = config.pitch;
    utterance.volume = config.volume;

    speechSynthesis.speak(utterance);
}

export function useMofuServiceEvents() {
    const promise = listen<MofuEvent>("mofu://services/event", event => {
        const payload = event.payload;

        if (payload.event === "requiresSignIn") {
            const platform = payload.data.platform;
            const code = payload.data.code;

            if (EventStore.events.find(c => c.event === "requiresSignIn" && c.data.platform === platform && c.data.code === code)) return;

            // requireSignInPlatforms.add(platform);
        }

        if (payload.event === "commentCreated") {
            speechComment(payload.data);
        }

        EventStore.events.push({
            ...payload,
            key: Utils.createUuid()
        });

        const threshold = 1000;
        if (EventStore.events.length > threshold) {
            EventStore.cleanupEvents(threshold);
        }
    });

    onUnmounted(async () => {
        const unlisten = await promise;
        unlisten();
    });
}

