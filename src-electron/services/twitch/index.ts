import { ApiClient, HelixChatBadgeSet, UserIdResolvable } from "@twurple/api";
import { AccessToken, AccessTokenMaybeWithUserId, AccessTokenWithUserId, AuthProvider, exchangeDeviceCode, refreshUserToken, startDeviceCodeFlow } from "@twurple/auth";
import { EventSubWsListener } from "@twurple/eventsub-ws";
import { IServiceAdapter } from "..";
import { Option } from "@frontend/fp";
import fs from "node:fs";
import path from "node:path";
import { promisify } from "node:util";

import { EventSubChannelChatMessageEvent, EventSubChannelCustomPowerUpAddEvent, EventSubChannelRedemptionAddEvent } from "@twurple/eventsub-base";

import type { Service } from "@frontend/stores/config";
import { AsyncMutex, AsyncSemaphore } from "@/mutex";
import { safeStorage } from "electron/main";
import { AppContext } from "@/main";
import { Utils } from "@frontend/utils";
import { MofuBadge, MofuComment, MofuCommentRenderer, MofuTwitchMessageEffects, Twitch } from "@frontend/stores/events";
import { rawDataSymbol } from "@twurple/common";

const CLIENT_ID = import.meta.env.VITE_TWITCH_CLIENT_ID;

class PublicUserAuthProvider implements AuthProvider {
    clientId: string;
    #token: AccessTokenWithUserId;
    #onRefresh: ((user: UserIdResolvable, token: AccessTokenWithUserId) => void) | undefined;

    constructor(option: { clientId: string, accessToken: AccessTokenWithUserId }) {
        this.clientId = option.clientId;
        this.#token = option.accessToken;
    }

    getCurrentScopesForUser(user: UserIdResolvable): string[] {
        return this.#token.scope;
    }

    onRefresh(fn: (user: UserIdResolvable, token: AccessTokenWithUserId) => void): void {
        this.#onRefresh = fn;
    }

    async getAccessTokenForUser(user: UserIdResolvable, ...scopeSets: Array<string[] | undefined>): Promise<AccessTokenWithUserId | null> {
        const userId = this.#token.userId;
        if (user != userId) return null;

        if (!this.#token.expiresIn) {
            return this.#token;
        }

        const expireTimestamp = this.#token.obtainmentTimestamp + this.#token.expiresIn * 1000;
        if (expireTimestamp + 10000 < Date.now()) {
            const newTokenPart = await refreshUserToken(this.clientId, undefined, this.#token.refreshToken!);
            const newToken = { ...newTokenPart, userId };
            this.#onRefresh && this.#onRefresh(userId, newToken);
            this.#token = newToken;
        }

        return this.#token;
    }

    async getAnyAccessToken(): Promise<AccessTokenMaybeWithUserId> {
        const token = await this.getAccessTokenForUser(this.#token.userId);
        return token!;
    }

    async getAppAccessToken(forceNew?: boolean): Promise<AccessToken> {
        return this.getAnyAccessToken();
    }
}

export class TwitchServiceHandler { 
    #context: AppContext;
    #serviceId: string;
    #adapter: TwitchServiceAdapter;
    #subscriptions = new AsyncMutex<string[]>([])
    #listener: EventSubWsListener | undefined;
    #lastRewardComment: MofuComment | undefined;
    userId = "";

    constructor(context: AppContext, serviceId: string, adapter: TwitchServiceAdapter) { 
        this.#context = context;
        this.#serviceId = serviceId;
        this.#adapter = adapter;
    }

    get service() {
        const prefs = this.#context.preferences;
        return prefs.config.services.find(s => s.id === this.#serviceId)!;
    }

    get serviceId() {
        return this.#serviceId;
    }

    async processComment(event: EventSubChannelChatMessageEvent) {
        const client = await this.#adapter.authenticate();
        const user = await event.getChatter();

        const globalBadges = await this.#adapter.getGlobalBadges();

        const channelBadges = await client.chat.getChannelBadges(this.userId);

        const badges = Object.keys(event.badges)
            .map(key => ({ setId: key, id: event.badges[key] }))
            .map(badge => channelBadges
                .filter(b => b.id === badge.setId)
                .concat(globalBadges.filter(b => b.id === badge.setId))
                .map(b => b.versions.find(v => v.id === badge.id))
                .filter(b => typeof b !== "undefined")
                .map<MofuBadge>(b => ({ label: b.title, url: b.getImageUrl(4) }))
                .find(() => true) ?? {
                    label: "Unknown",
                    url: ""
                }
            );

        const renderers: MofuCommentRenderer[] = event.messageParts.map(p => {
            const r = (r: MofuCommentRenderer) => r;
            switch (p.type) {
                case "text":
                    return r({ type: "text", content: p.text });
                case "emote":
                    return r({ type: "emote", name: p.text, url: `https://static-cdn.jtvnw.net/emoticons/v2/${p.emote.id}/${p.emote.format}/light/3.0` });
                case "mention":
                    return r({ type: "mention", content: p.text.substring(1) });
                default:
                    return r({ type: "text", content: "?" });
            }
        });

        const effect = (() => {
            if (event.messageType === "power_ups_gigantified_emote") {
                return "gigantified";
            }

            return (event[rawDataSymbol] as unknown as Record<string, MofuTwitchMessageEffects | undefined>)["channel_points_animation_id"];
        })();

        this.#context.pushComment({
            id: this.serviceId,
            service: "twitch",
            url: this.service.url,
            color: this.service.color,
            data: {
                id: `tw-${event.messageId}`,
                displayName: event.chatterDisplayName,
                name: event.chatterName,
                comment: "",
                hasGift: event.isCheer,
                origin: "",
                badges,
                nickname: "",
                effect,
                bits: event.bits,
                timestamp: new Date(Date.now()).toISOString(),
                userId: `tw-${event.chatterId}`,
                profileImage: user.profilePictureUrl,
                partialRewardId: event.rewardId,
                renderers
            }
        } as MofuComment<"twitch">);
    }

    #getBadgesFromRecentComments(userId: string): MofuBadge[] {
        const comment = this.#context.comments
            .findLast(c => c.id === this.#serviceId && c.data.userId === userId);
        return comment?.data.badges ?? [];
    }

    async waitForRenderersFromLastRedemption(userId: string, rewardId: string): Promise<MofuCommentRenderer[]> {
        let doWait = false;
        while (true) {
            if (doWait) await Utils.delay(100);
            doWait = true;

            const rewardComment = this.#lastRewardComment;
            
            if (!rewardComment) continue;
            if (rewardComment.data.userId !== userId) continue;
            if ((rewardComment.data as unknown as Record<string, string | undefined>)["partialRewardId"] !== rewardId) continue;

            return rewardComment.data.renderers;
        }
    }

    async processRedemption(event: EventSubChannelRedemptionAddEvent) { 
        
    }

    async processPowerUp(event: EventSubChannelCustomPowerUpAddEvent) { 
        const chatter = await event.getUser();
        const badges = this.#getBadgesFromRecentComments(chatter.id);
        const renderers = await this.waitForRenderersFromLastRedemption(chatter.id, event.powerUpId);
        const reward = await event.getPowerUp();

        this.#context.pushComment({
            id: this.serviceId,
            url: this.service.url,
            color: this.service.color,
            service: "twitch",
            data: {
                id: `tw-${event.id}`,
                userId: `tw-${event.userId}`,
                timestamp: event.redemptionDate.toISOString(),
                name: event.userName,
                displayName: event.userDisplayName,
                hasGift: true,
                profileImage: chatter.profilePictureUrl,
                badges,
                renderers,
                bits: reward.cost,
                reward: reward[rawDataSymbol] as unknown as Twitch.CustomPowerUp,
                redemption: event[rawDataSymbol] as unknown as Twitch.PowerUpRedemption,
                origin: "",
                comment: "",
                nickname: "",
            }
        });
    }

    async subscribe() {
        if (this.#listener) return;

        console.log("Try authenticate in handler");
        const client = await this.#adapter.authenticate();

        console.log("Creating WSListener");
        const listener = this.#listener = new EventSubWsListener({ apiClient: client });

        listener.onChannelChatMessage(this.userId, this.userId, async event => { 
            try {
                await this.processComment(event);
            } catch (ex) {
                console.error("Error while handling comment:", ex);
            }
        });

        listener.onStreamOnline(this.userId, async event => {
            await this.#adapter.updateStreamInfo();
        });

        listener.onStreamOffline(this.userId, async event => {
            this.#context.eventTx.send({
                event: "streamInfoInvalidate",
                data: { service: this.#serviceId }
            });
        });

        listener.onChannelUpdate(this.userId, async event => { 
            await this.#adapter.updateStreamInfo();
        });

        try {
            listener.onChannelRedemptionAdd(this.userId, async event => {
                this.processRedemption(event);
            });

            listener.onChannelPowerUpRedemptionAdd(this.userId, async event => {
                this.processPowerUp(event);
            });
        } catch (ex) {
            console.error("Error while subscribing redemption", ex);
        }

        this.#context.serviceTx.send({
            event: "serviceConnected",
            data: { id: this.serviceId }
        });

        console.log("Starting");
        listener.start();

        this.#adapter.updateStreamInfo();
    }

    async unsubscribe() {
        const listener = this.#listener;
        if (!listener) return;
        listener.stop();

        this.#context.serviceTx.send({
            event: "serviceDeactivated",
            data: { id: this.serviceId }
        });
    }
}

function extractLogin(url: string): string | undefined {
    const option = Option.infer(url.trim()
        .replace(/\/$/, "")
        .split("twitch.tv/")[1])
        .flatMap(s => Option.infer(s.split(/(\/|\?)/)[0]))
        .filter(s => !!s && s.trim().length > 0)
        .map(s => s.toLowerCase());
    
    if (option.isSome()) { 
        return option.unwrap();
    }
}

export class TwitchServiceAdapter implements IServiceAdapter {
    #context: AppContext;
    #client: ApiClient | undefined;
    #token: AccessTokenWithUserId | undefined;
    #authenticationLock = new AsyncSemaphore();
    #handlers: TwitchServiceHandler[] = [];
    #interval: NodeJS.Timeout;
    #globalBadges = new AsyncMutex<{ badges: HelixChatBadgeSet[], date: Date } | undefined>(undefined);

    public constructor(context: AppContext) {
        this.#context = context;
        this.#interval = setInterval(() => this.updateStreamInfo(), 10000);
    }

    public async subscribeEventSub(service: Service) {
        const handler = await this.ensureHandler(service);
        handler.subscribe();
    }

    public async unsubscribeEventSub(service: Service) {
        const handler = this.getHandler(service);
        if (!handler) return;

        handler.unsubscribe();

        this.#handlers = this.#handlers.filter(h => h.service.id != service.id);
    }

    public async getGlobalBadges() {
        return await this.#globalBadges.runExclusive(async (get, set) => { 
            const existing = get();
            if (typeof existing !== "undefined") {
                const current = Date.now();
                if (current - existing.date.valueOf() <= 30 * 60 * 1000) {
                    return existing.badges;
                }
            }

            const client = await this.authenticate();
            const badges = await client.chat.getGlobalBadges();
            set({ badges, date: new Date(Date.now()) })
            return badges;
        });
    }

    public async authenticate(): Promise<ApiClient> {
        if (this.#client) return this.#client;

        return await this.#authenticationLock.runExclusive(async () => { 
            if (this.#client) return this.#client;

            const scopes = [
                "channel:read:redemptions",
                "moderator:manage:announcements",
                "user:read:chat",
                "bits:read"
            ];

            const keyFileName = "key.bin";
            const keyFilePath = path.resolve(this.#context.path.appDataDir(), keyFileName);

            let tokenData = {} as AccessTokenWithUserId;
            if (fs.existsSync(keyFilePath)) {
                try {
                    const buffer = await promisify(fs.readFile)(keyFilePath);
                    const tokenJson = await safeStorage.decryptStringAsync(buffer);
                    tokenData = JSON.parse(tokenJson.result);
                } catch (ex) {
                    console.error("Error reading token file:", ex);
                }
            }

            if (!tokenData || !tokenData.accessToken || !tokenData.refreshToken) {
                const deviceCodeFlow = async () => {
                    const deviceInfo = await startDeviceCodeFlow(CLIENT_ID, scopes);

                    this.#context.serviceTx.send({
                        event: "requiresSignIn",
                        data: {
                            platform: "twitch",
                            code: deviceInfo.userCode,
                            url: deviceInfo.verificationUri,
                            expiresIn: deviceInfo.expiresIn,
                        }
                    });

                    while (true) {
                        try {
                            const result = await exchangeDeviceCode(CLIENT_ID, deviceInfo.deviceCode, scopes);
                            return result;
                        } catch (err) {
                            await Utils.delay(deviceInfo.interval * 1000);
                        }
                    }
                };

                tokenData = (await deviceCodeFlow()) as AccessTokenWithUserId;

                const response = await fetch("https://api.twitch.tv/helix/users", {
                    headers: {
                        "Client-Id": CLIENT_ID,
                        "Authorization": `Bearer ${tokenData.accessToken}`
                    }
                });

                const data = await response.json();
                tokenData.userId = data.data[0].id;
                console.log(tokenData);

                const buffer = await safeStorage.encryptStringAsync(JSON.stringify(tokenData, null, 4));
                await promisify(fs.writeFile)(keyFilePath, buffer);
            }

            const authProvider = new PublicUserAuthProvider({
                clientId: CLIENT_ID,
                accessToken: tokenData
            });

            authProvider.onRefresh(async (userId, newTokenData) => {
                console.log("Refreshed token for user ID", userId);
                const buffer = await safeStorage.encryptStringAsync(JSON.stringify(newTokenData, null, 4));
                await promisify(fs.writeFile)(keyFilePath, buffer);
            });

            this.#token = tokenData as AccessTokenWithUserId;

            console.log("Creating Helix Client");
            this.#client = new ApiClient({
                authProvider,
            });

            return this.#client;
        });
    }

    public getHandler(service: Service): TwitchServiceHandler | undefined {
        return this.#handlers.find(h => h.service.id === service.id);
    }

    public async ensureHandler(service: Service): Promise<TwitchServiceHandler> { 
        const existing = this.getHandler(service);
        if (existing) {
            return existing;
        }

        const handlers = this.#handlers;
        const handler = new TwitchServiceHandler(this.#context, service.id, this);
        handlers.push(handler);

        console.log("Try getting the client");
        const client = await this.authenticate();

        if (!service.enabled) {
            throw new Error("Service is not enabled");
        }

        const login = extractLogin(service.url)!;

        console.log("Try getting the user name");
        const user = await client.asUser(this.#token!.userId, ctx => ctx.users.getUserByName(login));
        handler.userId = user!.id;
        return handler;
    }

    public async updateStreamInfo() {
        // We cannot update stream info if we don't have token or the client.
        if (!this.#token || !this.#client) return;

        const keys = this.#handlers.map(h => h.userId);
        const client = await this.authenticate();

        const streams = await client.streams.getStreamsByUserIds(keys);
        const channels = await client.channels.getChannelInfoByIds(keys);

        const user = (await client.users.getUserById(this.#token!.userId))!;

        for (const channel of channels) {
            const stream = streams.find(s => s.userId === channel.id);
            const serviceId = this.#handlers.find(h => h.userId === channel.id)!.serviceId;
            const followers = await client.channels.getChannelFollowerCount(channel.id);

            this.#context.eventTx.send({
                event: "streamInfoUpdate",
                data: {
                    service: serviceId,
                    title: channel.title,
                    loggedInAs: user.displayName,
                    liveSince: stream?.startDate.toISOString(),
                    viewerCount: stream?.viewers,
                    followers,
                    onAir: typeof stream !== "undefined"
                }
            });
        }
    }

    public async canHandle(service: Service): Promise<boolean> {
        return !!extractLogin(service.url);
    }

    public async canActivate(service: Service): Promise<boolean> {
        if (this.getHandler(service)) {
            return true;
        }

        const login = extractLogin(service.url);
        if (!login) return false;

        try {
            const response = await fetch("https://gql.twitch.tv/gql", {
                method: "POST",
                headers: {
                    "Client-Id": "kimne78kx3ncx6brgo4mv6wki5h1ko",
                    "Content-Type": "application/json"
                },
                body: JSON.stringify({
                    query: `
                    query GetUser($login: String!) {
                        user(login: $login) {
                            id
                        }
                    }
                `,
                    variables: { login }
                }),
            });

            const json = await response.json();
            return typeof json.data?.user?.id !== "undefined";
        } catch (ex) {
            return true;
        }
    }

    async run(service: Service): Promise<void> {
        await this.subscribeEventSub(service);
    }

    async dispose(service: Service): Promise<void> {
        await this.unsubscribeEventSub(service);
    }

    async terminate(): Promise<void> {
        const handlers = this.#handlers.splice(0, this.#handlers.length);
        for (const handler of handlers) {
            handler.unsubscribe();
        }

        clearInterval(this.#interval);
    }
}