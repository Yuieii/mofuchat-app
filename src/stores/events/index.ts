import { onUnmounted, reactive } from "vue";

import { MofuAppEvent, MofuAppEventTypeLookup, MofuComment, MofuCommentRenderer, MofuNotificationRenderer, type MofuEvent } from "@/stores/events/typings.ts";
import { Utils } from "@/utils";
import { ConfigStore } from "@/stores/config.ts";
import { Backend } from "@/backend";
export * from "@/stores/events/typings.ts";

type MofuKeyedEvent = MofuEvent & { key: string };

export const EventStore = reactive({
    events: <MofuKeyedEvent[]>[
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

    function handleAppEvent(event: MofuAppEvent) {
        eventBus.dispatch(event.event, event.data);
    }

    const unlisten = Backend.addEventListener<MofuAppEvent>("mofu://app/event", handleAppEvent);

    onUnmounted(() => {
        unlisten();
    });

    return { eventBus };
}

// const requireSignInPlatforms = new Set<string>();

let voices = speechSynthesis.getVoices();
speechSynthesis.addEventListener("voiceschanged", () => {
    voices = speechSynthesis.getVoices();
});

function transformSpeechContent(content: string): string { 
    const dict = ConfigStore.dict(d => d.dictionary) ?? [];
    for (const rule of dict) {
        const target = rule[0].startsWith("/") && rule[0].lastIndexOf("/") != 0 ? (() => {
                try {
                    return new RegExp(rule[0].substring(1, rule[0].lastIndexOf("/")), rule[0].substring(rule[0].lastIndexOf("/") + 1));
                } catch {
                    return rule[0];
                }
            })() :
            rule[0];
        
        if (typeof target === "string") {
            content = content.replaceAll(target, rule[1]);
        } else {
            content = content.replace(target, rule[1]);
        }
    }

    return content;
}

function transformNotificationRendererToSpeech(r: MofuNotificationRenderer) {
    if (r.type === "redeemable") {
        return r.title;
    }

    return "";
}

function transformRendererToSpeech(r: MofuCommentRenderer) {
    if (r.type === "emote")
        return r.name;

    if (r.type === "url")
        return "URL";

    if (r.type === "mention")
        return r.content;

    if (r.type === "twitchCheermote")
        return "";

    if (r.type === "text")
        return r.content;

    return "";
}

function speechComment(comment: MofuComment) {
    const config = ConfigStore.config(c => c.config.speech);
    const platform = ConfigStore.config(c => c.config.platform);
    if (!config || !platform) return;

    const service = ConfigStore.config(c => c.services.find(s => s.id === comment.id));
    if (!service) return;
    if (!service.speech) return;

    for (const excludedUser of config.excludeUser.split("\n")) {
        const id = excludedUser.replaceAll(":", "");
        if (comment.data.userId === id) {
            return;
        }
    }

    if (comment.service === "twitch") {
        const sourceRoom = comment.data.sourceRoom;
        if (sourceRoom && !sourceRoom.isOwn && !platform.twitch.sharedChatSpeechForeignComment) {
            return;
        }
    }

    let content = [
        comment.data.notificationRenderers
            .map(transformNotificationRendererToSpeech)
            .join(" "),
        comment.data.renderers
            .map(transformRendererToSpeech)
            .join(" ")
    ].join(" ").trim();
    
    content = transformSpeechContent(content);

    if (config.commentLengthLimit) {
        content = content.substring(0, Math.min(content.length, config.commentLength));
    }

    let speechName = transformSpeechContent(comment.data.displayName);
    if (config.nameLengthLimit) {
        speechName = speechName.substring(0, Math.min(speechName.length, config.nameLength));
    }
    
    content = config.speechFormat
        .replaceAll("{comment}", content)
        .replaceAll("{nickname}", speechName);

    const utterance = new SpeechSynthesisUtterance(content);

    utterance.voice = voices.find(c => c.name === config.voice) ?? null;
    utterance.rate = config.rate;
    utterance.pitch = config.pitch;
    utterance.volume = config.volume;
    
    speechSynthesis.speak(utterance);
}

export function useMofuServiceEvents() {
    function handleServiceEvent(payload: MofuEvent) {
        try {
            if (payload.event === "commentExported") {
                // This is not a thing we want to log to the event view
                return;
            }

            if (payload.event === "requiresSignIn") {
                const platform = payload.data.platform;
                const code = payload.data.code;
                if (EventStore.events.find(c => c.event === "requiresSignIn" && c.data.platform === platform && c.data.code === code)) return;

                // requireSignInPlatforms.add(platform);
            }

            if (payload.event === "serviceConnected") {
                const service = ConfigStore.config(c => c.services)!.find(s => s.id === payload.data.id)!;
                const url = service.url;
                service.url = url + "?";
                service.url = url;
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

            EventStore.events.sort((a, b) => {
                if (a.event !== "commentCreated" || b.event !== "commentCreated") return 0;

                const timeA = new Date(a.data.data.timestamp).valueOf();
                const timeB = new Date(b.data.data.timestamp).valueOf();
                return timeA - timeB;
            });
        } catch (ex) {
            console.error(ex);
        }
    }

    const unlisten = Backend.addEventListener("mofu://services/event", handleServiceEvent);

    onUnmounted(() => {
        unlisten();
    });
}

