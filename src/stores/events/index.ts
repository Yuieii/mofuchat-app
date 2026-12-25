import { onUnmounted, reactive, watch } from "vue";

import { MofuAppEvent, MofuAppEventTypeLookup, MofuComment, MofuCommentRenderer, MofuNotificationRenderer, type MofuEvent } from "@/stores/events/typings.ts";
import { Utils } from "@/utils";
import { ConfigStore } from "@/stores/config.ts";
import { Backend } from "@/backend";
export * from "@/stores/events/typings.ts";

import { resolveResource } from "@tauri-apps/api/path";
import { sendNotification } from "@tauri-apps/plugin-notification";
import { audioContext, startAudioKeepAlive } from "@/audio";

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

const playingNodes: AudioBufferSourceNode[] = [];
let mainAudioBuffer: AudioBuffer | null = null;
let mainAudioData: ArrayBuffer | undefined = undefined;

const masterGain = audioContext.createGain();
masterGain.connect(audioContext.destination);

const compressor = audioContext.createDynamicsCompressor();
compressor.threshold.value = -1;
compressor.knee.value = 0;
compressor.ratio.value = 20;
compressor.attack.value = 0.001;
compressor.release.value = 0.05;
compressor.connect(masterGain);

const mainGain = audioContext.createGain();
mainGain.connect(compressor);

(async () => {
    await Utils.delay(1000);
    if (Backend.os.platform === "macos") {
        startAudioKeepAlive();
    }
})();

function playOneShot(buffer: AudioBuffer | null, gain: GainNode, onStart: () => void) {
    if (!buffer) return;

    playingNodes
        .filter(n => n.buffer === buffer)
        .forEach(n => n.stop());

    const node = audioContext.createBufferSource();
    node.buffer = buffer;
    node.connect(gain);
    node.addEventListener("ended", e => { 
        const index = playingNodes.indexOf(node);
        playingNodes.splice(index, 1);
    });
    node.start();
    onStart();

    playingNodes.push(node);
}

async function getNotifySound(path: string) {
    const buffer = await (async () => {
        if (!path || path.trim().length === 0) {
            const response = await fetch("/assets/sounds/beep.wav");
            return await response.arrayBuffer();
        } else {
            return await Backend.readFile(path);
        }
    })();

    return await audioContext.decodeAudioData(buffer);
}

(async () => {
    function data() {
        try {
            return ConfigStore.data;
        } catch {
            return null;
        }
    }

    while (data() === null) {
        console.log("wait");
        await Utils.delay(100);
    }

    watch(() => ConfigStore.data, c => { 
        if (!c) return;
        mainGain.gain.value = c.config.config.notification.sound.mainSound.volume;
    }, {
        immediate: true
    });
})();

async function notifyComment(comment: MofuComment) {
    // Sound
    const config = ConfigStore.config(c => c.config.notification);
    if (!config) return;

    (async () => {
        if (!config.sound.mainSound.enabled) return;

        const volume = config.sound.mainSound.volume;
        mainGain.gain.value = Math.pow(volume, 2);

        for (const excludedUser of config.sound.excludeUser.split("\n")) {
            const id = excludedUser.replace(/^:(.+):$/, "$1");
            if (comment.data.userId === id) {
                return;
            }
        }
        
        const buffer = await getNotifySound(config.sound.mainSound.file);
        playOneShot(buffer, mainGain, () => { });
    })();

    (async () => { 
        if (!config.notify.enabled) return;

        for (const excludedUser of config.sound.excludeUser.split("\n")) {
            const id = excludedUser.replace(/^:(.+):$/, "$1");
            if (comment.data.userId === id) {
                return;
            }
        }

        const additionalPlainText = comment.data.notificationRenderers.map(r => { 
            switch (r.type) {
                case "redeemable":
                    return `兌換了：${r.title}\n`;
                case "watchStreak":
                    return `達成 ${r.amount} 次連續觀看！\n`;
                case "paidSubscription":
                    return typeof r.tier === "string" ? `${r.tier} 訂閱！\n` : `層級 ${r.tier} 訂閱！\n`;
                case "communitySubGift":
                    return `送出了 ${r.amount} 份贈訂！\n`;
                default:
                    return "";
            }
        });

        const plainText = Utils.commentToPlainText(comment);
        const iconPath = await resolveResource("icons/monochrome.png");
        
        console.log(iconPath);
        await sendNotification({
            title: comment.data.displayName,
            body: (additionalPlainText + plainText).trim(),
            icon: iconPath
        });
    })();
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
                notifyComment(payload.data);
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

    async function handleInvalidated(label: string) {
        const currentLabel = Backend.window.label;
        if (currentLabel === label) return;
        await Utils.delay(100);
        const volume = ConfigStore.config(c => c.config.notification.sound.mainSound.volume) ?? 0.5;
        mainGain.gain.value = Math.pow(volume, 2);
        console.log("Gain: ", mainGain.gain.value);
    }
    
    const unlistenInvalidate = Backend.addEventListener("mofu://settings/invalidated", handleInvalidated);
    const unlisten = Backend.addEventListener("mofu://services/event", handleServiceEvent);

    onUnmounted(() => {
        unlisten();
        unlistenInvalidate();
    });

    function testComment(comment: MofuComment) {
        handleServiceEvent({
            event: "commentCreated",
            data: comment
        });
    }
    
    return { testComment };
}

